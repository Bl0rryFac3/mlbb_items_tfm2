//! One optional late-game exchange per seat. The stable simulation proposes a
//! trade. Only the native shop can accept it or change inventory and gold.
use crate::shop_mode::Swaps;
use mod_api_stable::StableSim;
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    collections::HashMap,
    sync::atomic::{AtomicBool, Ordering},
};

const SLOTS: usize = 6;
const SEATS: usize = 10;
const CHECK_PERIOD: usize = 60;
static ACTIVE: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) struct Sale {
    pub sold: String,
    pub refund: u32,
    pub cost: u32,
    pub reason: String,
}

#[derive(Clone)]
pub(crate) struct Proposal {
    pub slot: usize,
    pub items: Vec<String>,
    pub target: String,
    pub sale: Sale,
}

impl Proposal {
    pub fn charge(&self) -> u32 {
        self.sale.cost - self.sale.refund
    }
}

#[derive(Default)]
struct Seat {
    // Only the shop's committed debits can establish a resale price.
    paid: [Option<u32>; SLOTS],
    sold: Option<(usize, String)>,
    accepts_pins: bool,
    offer: Option<Proposal>,
    immortal_until: usize,
}

impl Seat {
    fn record(&mut self, slot: usize, upgrade: bool, gold: u32, sale: Option<&Sale>) {
        self.offer = None;
        let Some(amount) = self.paid.get_mut(slot) else {
            return;
        };
        if let Some(sale) = sale {
            *amount = Some(sale.cost);
            self.sold = Some((slot, sale.sold.clone()));
        } else if upgrade {
            *amount = amount.and_then(|paid| paid.checked_add(gold));
        } else {
            *amount = Some(gold);
        }
    }
}

#[derive(Default)]
struct Match {
    policy: Swaps,
    seats: [Seat; SEATS],
    tick: usize,
}

thread_local! {
    static MATCHES: RefCell<HashMap<u64,Match>> = RefCell::new(HashMap::new());
    static TRADING: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
}

pub(crate) fn begin(seed: u64, policy: Swaps) {
    crate::tactics::shop::start_set();
    TRADING.with(|s| s.set(false));
    crate::purchase_timeline::trace(|| format!("swap mode seed={seed} policy={policy:?}"));
    if policy != Swaps::Off && crate::tactics::shop::swaps_available() {
        ACTIVE.store(true, Ordering::Release);
        MATCHES.with(|m| {
            let mut all = m.borrow_mut();
            if all.len() >= 24 && !all.contains_key(&seed) {
                return;
            }
            all.insert(
                seed,
                Match {
                    policy,
                    ..Match::default()
                },
            );
        });
    } else if active() {
        MATCHES.with(|m| {
            m.borrow_mut().remove(&seed);
        });
    }
}

pub(crate) fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}
pub(crate) fn active_flag() -> *const u8 {
    ACTIVE.as_ptr().cast_const().cast()
}
pub(crate) fn in_progress() -> bool {
    TRADING.with(|s| s.get())
}
pub(crate) fn trading(value: bool) {
    TRADING.with(|s| s.set(value));
}

pub(crate) fn local_tick(seed: u64) -> Option<u32> {
    if !active() {
        return None;
    }
    MATCHES.with(|all| all.try_borrow().ok()?.get(&seed).map(|m| m.tick as u32))
}

pub(crate) fn paid(seed: u64, seat: usize, slot: usize, upgrade: bool, gold: u32, sale: Option<&Sale>, accepts_pins: bool) {
    if !active() {
        return;
    }
    MATCHES.with(|all| {
        if let Some(player) = all
            .borrow_mut()
            .get_mut(&seed)
            .and_then(|m| m.seats.get_mut(seat))
        {
            player.accepts_pins = accepts_pins;
            player.record(slot, upgrade, gold, sale);
        }
    });
}

pub(crate) fn offer(seed: u64, seat: usize, field: bool) -> Option<Proposal> {
    if !active() || crate::multiplayer::active() {
        return None;
    }
    MATCHES.with(|all| {
        let all = all.try_borrow().ok()?;
        let m = all.get(&seed)?;
        if m.tick % CHECK_PERIOD != 0 || !m.policy.permits(field, field && crate::shop_mode::allow(seed)) {
            return None;
        }
        m.seats.get(seat)?.offer.clone()
    })
}

fn base(key: &str) -> &str {
    key.strip_prefix("mythical_").unwrap_or(key)
}

#[derive(Default)]
struct Threats {
    armor: usize,
    resistance: usize,
    sustain: usize,
    physical: usize,
    magic: usize,
}

fn threats(sim: &StableSim<'_>, team: usize) -> Threats {
    let mut result = Threats::default();
    for enemy in (0..sim.player_count())
        .filter_map(|i| sim.player_at(i))
        .filter(|p| p.team() != team)
    {
        let Some(c) = enemy.champion() else { continue };
        let s = c.stat();
        result.armor += usize::from(s.defence >= 75);
        result.resistance += usize::from(s.magic_resistance >= 75);
        result.physical += usize::from(s.attack > s.magic_power);
        result.magic += usize::from(s.magic_power >= s.attack);
        result.sustain += usize::from(enemy.item_keys().iter().any(|k| {
            matches!(
                base(k),
                "haas_claws"
                    | "concentrated_energy"
                    | "oracle"
                    | "flask_of_the_oasis"
                    | "bloodlust_axe"
                    | "guardian_helmet"
            )
        }));
    }
    result
}

// Deliberately small outgoing list. Never sell stack holders, boots, support
// or jungle gear. Match the existing tier and ignore already covered needs.
fn choose(
    keys: &[String],
    threat: &Threats,
    revive_spent: bool,
    struggling: bool,
    protected: u8,
) -> Option<(usize, &'static str, &'static str)> {
    // The set of finished keys is static. Avoid rescanning every catalog row
    // for each of six items on every full inventory once a second.
    static FINISHED: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    let finished = FINISHED.get_or_init(|| crate::mlbb::catalog_rows()
        .filter_map(|(k, _, tier, _, _)| (tier == 4).then_some(k)).collect());
    if keys.len() != SLOTS || keys.iter().any(|k| !finished.contains(base(k)))
    {
        return None;
    }
    let has = |key: &str| keys.iter().any(|k| base(k) == key);
    let find = |options: &[&str]| {
        keys.iter()
            .enumerate()
            .rev()
            .find_map(|(i, k)| (protected & (1 << i) == 0 && options.contains(&base(k))).then_some(i))
    };
    if revive_spent && !has("winter_crown") {
        if let Some(i) = find(&["immortality"]) {
            return Some((i, "winter_crown", "Revive spent"));
        }
    }
    let ad = find(&[
        "hunter_strike",
        "blade_of_the_heptaseas",
        "great_dragon_spear",
        "windtalker",
        "blade_of_despair",
    ]);
    let ap = find(&[
        "lightning_truncheon",
        "genius_wand",
        "holy_crystal",
        "starlium_scythe",
        "feather_of_heaven",
    ]);
    if threat.sustain >= 2 && !has("sea_halberd") && !has("glowing_wand") && !has("dominance_ice") {
        if let Some(i) = ad {
            return Some((i, "sea_halberd", "Anti-heal"));
        }
        if let Some(i) = ap {
            return Some((i, "glowing_wand", "Anti-heal"));
        }
    }
    if threat.armor >= 2 && !has("malefic_roar") && !has("malefic_gun") {
        if let Some(i) = ad {
            return Some((i, "malefic_roar", "High armor"));
        }
    }
    if threat.resistance >= 2 && !has("divine_glaive") {
        if let Some(i) = ap {
            return Some((i, "divine_glaive", "Magic resist"));
        }
    }
    if struggling {
        if let Some(i) = ad.or(ap) {
            if threat.physical >= 3 && !has("antique_cuirass") {
                return Some((i, "antique_cuirass", "Physical damage"));
            }
            if threat.magic >= 3 && !has("radiant_armor") {
                return Some((i, "radiant_armor", "Magic damage"));
            }
        }
    }
    None
}

fn quote(paid: u32, cost: u32, gold: usize) -> Option<u32> {
    let refund = paid / 2;
    let net = cost.checked_sub(refund)?;
    (paid > 0 && net > 0 && net as usize <= gold).then_some(refund)
}

pub(crate) fn pins_for(allowed: bool, champ: &str, role: crate::build_config::Role) -> Vec<Option<String>> {
    if allowed { crate::build_config::pin_row(champ,role) } else { Vec::new() }
}

pub(crate) fn protected(keys: &[String], pins: &[Option<String>]) -> u8 {
    let mut locked = 0;
    for (slot, key) in keys.iter().enumerate().take(SLOTS) {
        if pins.get(slot).is_some_and(Option::is_some) || pins.iter().flatten().any(|k| base(k) == base(key))
        {
            locked |= 1 << slot;
        }
    }
    locked
}

// Called by final item capture just before the end-of-match tick drops this ledger.
pub(crate) fn sold(seed: u64, team: usize, lane: usize) -> Option<(usize, String)> {
    if team >= 2 || lane >= 5 { return None; }
    MATCHES.with(|all| all.borrow().get(&seed)?.seats[team * 5 + lane].sold.clone())
}

pub(crate) fn tick(sim: &StableSim<'_>) {
    if !active() {
        return;
    }
    crate::tactics::shop::expire_offer();
    let seed = crate::role_gear::simulation_seed(sim);
    let now = sim.tick();
    MATCHES.with(|all| {
        let mut all = all.borrow_mut();
        if sim.is_end() {
            all.remove(&seed);
            return;
        }
        let Some(m) = all.get_mut(&seed) else { return };
        m.tick = now;
        if now == 0 || now % CHECK_PERIOD != 0 {
            return;
        }
        let _scope = crate::jungle_mode::scope(seed);
        let mut enemy = [None, None];
        for p in (0..sim.player_count()).filter_map(|i| sim.player_at(i)) {
            let side = p.team();
            let Some(lane) = p.lane().map(|v| v.code() as usize) else {
                continue;
            };
            if side >= 2 || lane >= 5 {
                continue;
            }
            let seat = &mut m.seats[side * 5 + lane];
            seat.offer = None;
            let Some(entity) = p.champion() else { continue };
            let id = entity.id();
            let ready = crate::mlbb::rules::item_ready(sim, id, "immortality");
            seat.immortal_until = seat.immortal_until.max(ready);
            if seat.immortal_until > now && seat.immortal_until > ready {
                crate::mlbb::rules::keep_item_ready(sim, id, "immortality", seat.immortal_until);
            }
            if seat.sold.is_some()
                || p.item_count() != SLOTS
                || !p.is_alive()
                || !entity.is_alive()
                || !entity.is_targetable()
                || p.gold() == 0
                || crate::mlbb::rules::immortal_recovery_pending(sim, id)
            {
                continue;
            }
            let keys = p.item_keys();
            if now % 900 == 0 {
                crate::purchase_timeline::trace(|| {
                    format!(
                        "swap scan seed={seed} tick={now} seat={side}.{lane} gold={} keys={keys:?} spent={:?}",
                        p.gold(),
                        seat.paid
                    )
                });
            }
            let Some(champ) = entity.name() else { continue };
            let role = crate::build_config::Role::from_lane_code(lane);
            let locked = protected(&keys, &pins_for(seat.accepts_pins, &champ, role));
            let threats = enemy[side].get_or_insert_with(|| threats(sim, side));
            let Some((slot, target, reason)) =
                choose(&keys, threats, seat.immortal_until > now, p.deaths() >= 3, locked)
            else {
                continue;
            };
            let sold = keys[slot].clone();
            let target = if sold.starts_with("mythical_") {
                format!("mythical_{target}")
            } else {
                target.to_owned()
            };
            // Under Retribution, a forced pair of boots does not use
            // the first equipment allowance. Mirror the native buy path.
            let offset = usize::from(crate::jungle_mode::current().applies(role)
                && keys.first().is_some_and(|k| crate::role_gear::is_completed_boot(k)));
            if crate::item_tiers::for_slot(&target, slot.saturating_sub(offset)).is_some() {
                continue;
            }
            let Some(paid) = seat.paid[slot] else { continue };
            let Some(cost) = crate::item_spend::replacement_cost(&target).and_then(|v| u32::try_from(v).ok())
            else {
                continue;
            };
            let Some(refund) = quote(paid, cost, p.gold()) else {
                continue;
            };
            let sale = Sale {
                sold,
                refund,
                cost,
                reason: reason.to_owned(),
            };
            if now % 300 == 0 {
                crate::purchase_timeline::trace(|| {
                    format!("swap offer seed={seed} tick={now} seat={side}.{lane} {sale:?} to {target}")
                });
            }
            seat.offer = Some(Proposal {
                slot,
                items: keys,
                target,
                sale,
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn items() -> Vec<String> {
        [
            "mythical_immortality",
            "mythical_raptor_machete",
            "tough_boots",
            "mythical_war_axe",
            "mythical_sky_piercer",
            "mythical_hunter_strike",
        ]
        .map(str::to_owned)
        .to_vec()
    }
    #[test]
    fn only_adaptive_with_buy_anywhere_allows_field_swaps() {
        for policy in [Swaps::Off, Swaps::Conservative, Swaps::Adaptive] {
            for anywhere in [true, false] {
                assert_eq!(policy.permits(false, anywhere), policy != Swaps::Off);
                assert_eq!(
                    policy.permits(true, anywhere),
                    policy == Swaps::Adaptive && anywhere
                );
            }
        }
    }
    #[test]
    fn quote_is_net_of_whole_route_and_rejects_unaffordable_trades() {
        let mut seat = Seat::default();
        seat.record(0, false, 75, None);
        seat.record(1, false, 100, None);
        seat.record(0, true, 530, None);
        seat.record(0, true, 980, None);
        assert_eq!(seat.paid[0], Some(1585));
        assert_eq!(quote(1585, 1700, 908), Some(792));
        assert_eq!(quote(1585, 1700, 907), None);
        assert_eq!(quote(3600, 1700, 1000), None);
        assert_eq!(quote(2755, 1930, 552), None);
        for gold in [553, 944, 945] {
            assert_eq!(quote(2755, 1930, gold), Some(1377));
        }
        assert_eq!(quote(3860, 1930, 500), None);
        assert_eq!(quote(0, 1930, 5000), None);
        assert!(seat.sold.is_none());
        seat.record(
            0,
            true,
            908,
            Some(&Sale {
                sold: "immortality".into(),
                refund: 792,
                cost: 1700,
                reason: String::new(),
            }),
        );
        assert!(seat.sold.is_some());
        assert_eq!(seat.paid[0], Some(1700));
        assert_eq!(seat.paid[1], Some(100));
    }
    #[test]
    fn missing_receipts_disable_resale() {
        let mut seat = Seat::default();
        seat.record(0, true, 200, None);
        assert_eq!(seat.paid[0], None);
        seat.record(1, false, u32::MAX, None);
        seat.record(1, true, 1, None);
        assert_eq!(seat.paid[1], None);
    }
    #[test]
    fn no_partials_no_duplicate_crowns_and_no_moved_pins() {
        let mut keys = items();
        let threat = Threats::default();
        assert!(choose(&keys, &threat, false, false, 0).is_none());
        assert_eq!(choose(&keys, &threat, true, false, 0).unwrap().1, "winter_crown");
        let mask = protected(&keys, &[None, Some("immortality".into())]);
        assert_eq!(mask, 3);
        assert!(choose(&keys, &threat, true, false, mask).is_none());
        assert!(choose(&keys[..5], &threat, true, false, 0).is_none());
        keys[5] = "winter_crown".into();
        assert!(choose(&keys, &threat, true, false, 0).is_none());
        keys[5] = "dagger".into();
        assert!(choose(&keys, &threat, true, false, 0).is_none());
    }
    #[test]
    fn genuine_defence_and_healing_needs_only() {
        let mut threat = Threats {
            armor: 2,
            ..Default::default()
        };
        let keys = items();
        assert_eq!(
            choose(&keys, &threat, false, false, 0),
            Some((5, "malefic_roar", "High armor"))
        );
        assert!(choose(&keys, &threat, false, false, 32).is_none());
        threat.sustain = 2;
        assert_eq!(choose(&keys, &threat, false, false, 0).unwrap().1, "sea_halberd");
        assert_eq!(choose(&keys, &threat, true, false, 0).unwrap().0, 0);
    }
    #[test]
    fn pre_swap_timeline_can_still_load() {
        let raw = r#"{"tick":60,"athlete":4,"side":0,"lane":1,"champion":"archer","item":"boots","gold":90,"upgrade":false,"field":false}"#;
        let p: crate::purchase_timeline::Purchase = serde_json::from_str(raw).unwrap();
        assert!(p.sale.is_none());
        assert_eq!(serde_json::to_string(&p).unwrap(), raw);
    }
}
