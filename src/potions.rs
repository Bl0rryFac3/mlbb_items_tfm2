//! Temporary consumables. Paid by the simulation after ordinary equipment purchases.
//! No item indices or build slots are allocated for these purchases.
use crate::champion_traits::{ChampionTraits, Class, Scaling};
use crate::purchase_timeline::{self, Purchase};
use mod_api_stable::{BuffV1, StableSim};
use std::sync::Mutex;

pub const PRICE: usize = 480;
const DURATION: usize = 120 * 60;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Power,
    Magic,
    Rock,
}
impl Kind {
    fn key(self) -> &'static str {
        match self {
            Self::Power => "power_potion",
            Self::Magic => "magic_potion",
            Self::Rock => "rock_potion",
        }
    }
    fn choose(t: ChampionTraits, magic: bool) -> Self {
        if t.tank || matches!(t.class, Some(Class::Tank | Class::Util)) {
            Self::Rock
        } else if t.scaling == Some(Scaling::Ap)
            || t.class == Some(Class::Magician)
            || (t.scaling != Some(Scaling::Ad) && magic)
        {
            Self::Magic
        } else {
            Self::Power
        }
    }
    // The looping animation is bound directly to the paid stat buff.
    fn visuals(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Power => ("mlbb_power_potion", "mlbb_power_start", "mlbb_power_end"),
            Self::Magic => ("mlbb_magic_potion", "mlbb_magic_start", "mlbb_magic_end"),
            Self::Rock => ("mlbb_rock_potion", "mlbb_rock_start", "mlbb_rock_end"),
        }
    }
    fn effect(self, ticks: usize) -> BuffV1 {
        let mut b = BuffV1::timed(self.visuals().0, ticks);
        match self {
            // Lifesteal is recovered only on direct basic attacks by mlbb_rules.
            Self::Power => b.attack = 14,
            Self::Magic => {
                b.magic_power = 17;
                b.skill_cooldown_mult = 10;
                b.ult_cooldown_mult = 10;
            }
            Self::Rock => {
                b.hp = 250;
                b.damaged_reduce = 5;
            }
        }
        b
    }
}
pub(crate) const CATALOG: [(&str, &str); 3] = [
    ("power_potion", "Power Potion"),
    ("magic_potion", "Magic Potion"),
    ("rock_potion", "Rock Potion"),
];
pub(crate) fn name(key: &str) -> Option<&'static str> {
    CATALOG.iter().find(|r| r.0 == key).map(|r| r.1)
}

#[derive(Clone, Copy)]
struct Use {
    kind: Kind,
    start: usize,
    end: usize,
    seat: usize,
    seed: u64,
    player: usize,
}
static HISTORY: Mutex<Vec<Use>> = Mutex::new(Vec::new());
pub fn reset(seed: u64) {
    if let Ok(mut h) = HISTORY.lock() {
        h.retain(|u| u.seed != seed);
    }
}
pub fn shown(seed: u64, seat: usize, tick: usize) -> Option<(&'static str, usize)> {
    HISTORY
        .lock()
        .ok()?
        .iter()
        .rev()
        .find(|u| u.seed == seed && u.seat == seat && u.start <= tick && tick < u.end)
        .map(|u| (u.kind.key(), (u.end - tick).div_ceil(60)))
}

#[derive(Default)]
pub(crate) struct Wallet {
    // Only the normal shop path establishes a fountain receipt.
    visit: Option<(usize, bool, u64)>,
    active: Option<Use>,
    owner: Option<usize>,
    pending: Option<Purchase>,
    wait_since: Option<usize>,
    pub bought: Vec<String>,
}
impl Wallet {
    pub fn visit(&mut self, tick: usize, field: bool, athlete: u64) {
        self.visit = Some((tick, field, athlete));
    }
    pub fn pending_player(&self) -> Option<(usize, usize)> {
        self.pending.as_ref()?;
        self.active.map(|u| (u.seat, u.player))
    }
    // Run between shop passes. Only look up a champion for a paid, active potion.
    // No purchase, additional receipt or animation burst on a replacement.
    pub fn check_owner(&mut self, sim: &mut StableSim<'_>) {
        let Some(u) = self.active else { return };
        if self.pending.is_some() || sim.tick() >= u.end {
            return;
        }
        let Some(e) = sim.get_player(u.player).and_then(|p| p.champion()) else {
            self.owner = None;
            return;
        };
        if self.owner != Some(e.id()) {
            self.tick(sim, u.seed, u.seat, u.player, true);
        }
    }
    pub fn power(&self, now: usize) -> bool {
        self.active
            .is_some_and(|u| now < u.end && u.kind == Kind::Power && self.pending.is_none())
    }
    fn ready(
        &mut self,
        now: usize,
        gold: usize,
        complete: bool,
        trade: bool,
        anywhere: bool,
    ) -> bool {
        if !complete || trade || gold < PRICE || self.active.is_some() {
            self.wait_since = None;
            return false;
        }
        // Allow two regular AI evaluations to spend the gold on equipment first.
        let since = *self.wait_since.get_or_insert(now);
        now.saturating_sub(since) >= 120
            && (anywhere
                || self
                    .visit
                    .is_some_and(|(t, field, _)| !field && now.abs_diff(t) <= 2))
    }
    pub fn tick(
        &mut self,
        sim: &mut StableSim<'_>,
        seed: u64,
        seat: usize,
        player: usize,
        trade: bool,
    ) {
        let now = sim.tick();
        let Some(p) = sim.get_player(player) else {
            return;
        };
        // A dead athlete can have no champion handle until a new entity spawns.
        // Never wait for the old entity to become alive again.
        let Some(e) = p.champion() else {
            self.owner = None;
            self.wait_since = None;
            if self.pending.is_some() && sim.player_add_gold(player, PRICE as i64) {
                self.active = None;
                self.pending = None;
                purchase_timeline::trace(|| {
                    format!("potion rollback seed={seed} seat={seat} tick={now} missing owner")
                });
            } else if self.pending.is_none() && self.active.is_some_and(|u| now >= u.end) {
                self.active = None;
            }
            return;
        };
        let id = e.id();
        let live = p.is_alive() && e.is_alive();
        if let Some(u) = self.active {
            let (effect, burst, fade) = u.kind.visuals();
            if now >= u.end {
                self.owner = None;
                if live {
                    crate::mlbb_vfx::play(sim, fade, id, id);
                }
                self.active = None;
                sim.entity_remove_buff(id, effect);
                return;
            }
            if !live {
                self.owner = None;
                if self.pending.is_none() {
                    return;
                }
            }
            let present = (0..e.buff_count())
                .filter_map(|i| e.buff_at(i))
                .any(|b| b.name() == effect);
            if let Some(receipt) = self.pending.take() {
                if !present {
                    // Buff insertion is deferred. Roll back a rejected grant without
                    // recording a purchase or permitting a second charge.
                    if sim.player_add_gold(player, PRICE as i64) {
                        sim.entity_remove_buff(id, effect);
                        self.active = None;
                        purchase_timeline::trace(|| {
                            format!("potion rollback seed={seed} seat={seat} tick={now}")
                        });
                    } else {
                        self.pending = Some(receipt);
                    }
                    return;
                }
                purchase_timeline::trace(|| {
                    format!(
                        "potion seed={seed} seat={seat} tick={} {} paid={} field={} until={}",
                        u.start,
                        u.kind.key(),
                        PRICE,
                        receipt.field,
                        u.end
                    )
                });
                if live {
                    crate::mlbb_vfx::play(sim, burst, id, id);
                }
                self.bought.push(u.kind.key().to_owned());
                purchase_timeline::record(seed, receipt);
                if let Ok(mut h) = HISTORY.lock() {
                    if h.len() >= 2048 {
                        h.drain(..512);
                    }
                    h.push(u);
                }
            }
            if !live {
                return;
            }
            self.owner = Some(id);
            // The paid receipt belongs to the seat. Restore only its remaining
            // duration on a replacement champion, never a new or stacked charge.
            if !present {
                purchase_timeline::trace(|| {
                    format!(
                        "potion restored seed={seed} seat={seat} tick={now} entity={id} until={}",
                        u.end
                    )
                });
                sim.add_buff(id, &u.kind.effect(u.end - now));
            }
            return;
        }
        if !live
            || !e.is_targetable()
            || p.item_count() != 6
            || crate::mlbb::rules::immortal_recovery_pending(sim, id)
        {
            self.wait_since = None;
            return;
        }
        let anywhere = crate::shop_mode::allow(seed);
        let gold = p.gold();
        if !self.ready(
            now,
            gold,
            crate::swaps::complete(&p.item_keys()),
            trade,
            anywhere,
        ) {
            return;
        }
        let Some(champ) = e.name() else { return };
        let t = crate::champion_traits::traits(&champ).unwrap_or_default();
        let kind = Kind::choose(t, e.stat().magic_power > e.stat().attack);
        let (at, field, athlete) = self.visit.unwrap_or((0, true, player as u64));
        let field = field || now.abs_diff(at) > 2;
        if field && !anywhere {
            return;
        }
        if !sim.player_add_gold(player, -(PRICE as i64)) {
            return;
        }
        let after = sim.get_player(player).map(|p| p.gold());
        if after != Some(gold - PRICE) {
            if let Some(v) = after.filter(|v| *v < gold) {
                sim.player_add_gold(player, (gold - v) as i64);
            }
            return;
        }
        sim.add_buff(id, &kind.effect(DURATION));
        self.active = Some(Use {
            kind,
            start: now,
            end: now + DURATION,
            seat,
            seed,
            player,
        });
        self.wait_since = None;
        self.pending = Some(Purchase {
            tick: now as u32,
            athlete,
            side: (seat / 5) as u8,
            lane: (seat % 5) as u8,
            champion: champ,
            item: kind.key().to_owned(),
            gold: PRICE as u32,
            upgrade: false,
            field,
            sale: None,
        });
    }
}

#[test]
fn spending_waits_for_permanent_gear_and_a_valid_shop() {
    let mut w = Wallet::default();
    assert!(!w.ready(0, PRICE, true, false, false));
    assert!(!w.ready(120, PRICE, true, false, false));
    w.visit(120, true, 10);
    assert!(!w.ready(120, PRICE, true, false, false));
    w.visit(120, false, 10);
    assert!(w.ready(120, PRICE, true, false, false));
    assert!(!w.ready(180, PRICE, true, true, true));
    assert!(!w.ready(240, PRICE - 1, true, false, true));
    assert!(!w.ready(300, PRICE, false, false, true));
    assert!(!w.ready(360, PRICE, true, false, true));
    assert!(w.ready(480, PRICE, true, false, true));
    w.active = Some(Use {
        kind: Kind::Power,
        start: 480,
        end: 480 + DURATION,
        seat: 1,
        seed: 3,
        player: 1,
    });
    assert!(!w.ready(720, PRICE, true, false, true));
    assert!(w.power(720));
    assert!(!w.power(480 + DURATION));
    let mut t = ChampionTraits::default();
    assert_eq!(Kind::choose(t, false), Kind::Power);
    t.scaling = Some(Scaling::Ap);
    assert_eq!(Kind::choose(t, false), Kind::Magic);
    t.tank = true;
    assert_eq!(Kind::choose(t, true), Kind::Rock);
}
