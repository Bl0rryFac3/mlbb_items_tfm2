//! One regular exchange and one optional boots exchange per seat. The stable simulation proposes a
//! trade. Only the native shop can accept it or change inventory and gold.
use crate::shop_mode::Swaps;
use crate::loadout::Boots;
use crate::champion_traits::{ChampionTraits, Class, Scaling};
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
    wallet: crate::potions::Wallet,
    // Only the shop's committed debits can establish a resale price.
    paid: [Option<u32>; SLOTS],
    sold: Vec<(usize, String)>,
    boot_slot: Option<usize>,
    regular_used: bool,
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
            if crate::role_gear::is_completed_boot(base(&sale.sold)) {
                self.boot_slot = Some(slot);
            } else {
                self.regular_used = true;
            }
            self.sold.push((slot, sale.sold.clone()));
        } else if upgrade {
            *amount = amount.and_then(|paid| paid.checked_add(gold));
        } else {
            *amount = Some(gold);
        }
    }
}

#[derive(Default)]
struct Match {
    potions: bool,
    policy: Swaps,
    boots: Boots,
    seats: [Seat; SEATS],
    tick: usize,
}

thread_local! {
    static MATCHES: RefCell<HashMap<u64,Match>> = RefCell::new(HashMap::new());
    static TRADING: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
}

pub(crate) fn begin(seed: u64, policy: Swaps, boots: Boots, potions: bool) {
    if potions { crate::potions::reset(seed); }
    crate::tactics::shop::start_set();
    TRADING.with(|s| s.set(false));
    crate::purchase_timeline::trace(|| format!("swap mode seed={seed} policy={policy:?} boots={boots:?}"));
    if (policy != Swaps::Off || potions) && crate::tactics::shop::swaps_available() {
        ACTIVE.store(true, Ordering::Release);
        MATCHES.with(|m| {
            let mut all = m.borrow_mut();
            if all.len() >= 24 && !all.contains_key(&seed) {
                return;
            }
            all.insert(
                seed,
                Match {
                    policy, boots, potions,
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

// Components (Deadly Blade) cannot satisfy a finished build. Include legacy
// owners regardless of tier, including items sold in the other exchange.
fn has_antiheal(has: &impl Fn(&str) -> bool) -> bool {
    ["sea_halberd", "glowing_wand", "dominance_ice", "necklace_of_durance", "evil_hunter"]
        .iter().any(|key| has(key))
}

fn needs_roar(has: &impl Fn(&str) -> bool, threat: &Threats) -> bool {
    // Gun already covers Armor Buster. Only pay for Breaker on its own
    // against three or more opponents above the armor threshold.
    !has("malefic_roar") && threat.armor >= if has("malefic_gun") { 3 } else { 2 }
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
    if !complete(keys) { return None; }
    ordinary_target(keys, threat, revive_spent, struggling, protected)
}

pub(crate) fn complete(keys: &[String]) -> bool {
    // The set of finished keys is static. Avoid rescanning every catalog row
    // for each of six items on every full inventory once a second.
    static FINISHED: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    let finished = FINISHED.get_or_init(|| crate::mlbb::catalog_rows()
        .filter_map(|(k, _, tier, _, _)| (tier == 4).then_some(k)).collect());
    keys.len() == SLOTS && keys.iter().all(|k| finished.contains(base(k)))
}

type Pick = (usize, &'static str, &'static str);

fn eligible(scope: Boots, t: ChampionTraits) -> bool {
    match scope {
        Boots::Off => false,
        Boots::Marksmen => t.class == Some(Class::Range),
        Boots::Damage => !t.tank && matches!(t.class,
            Some(Class::Range | Class::Melee | Class::Assassin | Class::Magician)),
        Boots::Everyone => true,
    }
}

// A champion gives up mobility only for an unmet need. Prefer a source of
// movement on carries before adding raw damage. Avoid rebuying sold gear.
fn boot_target(keys: &[String], unavailable: u8, t: ChampionTraits,
    threat: &Threats, struggling: bool, sold: &[(usize, String)]) -> Option<Pick>
{
    if !complete(keys) { return None; }
    let slot = keys.iter().enumerate().find_map(|(i,k)| {
        (unavailable & (1 << i) == 0 && crate::role_gear::is_completed_boot(base(k))).then_some(i)
    })?;
    let has = |key: &str| keys.iter().any(|k| base(k) == key)
        || sold.iter().any(|(_,k)| base(k) == key);
    let carry = t.class == Some(Class::Range);
    let mage = t.scaling == Some(Scaling::Ap) || t.class == Some(Class::Magician);
    let defensive = t.tank || matches!(t.class, Some(Class::Tank | Class::Util));
    let (key, reason) = if struggling && !has("immortality") && !has("winter_crown") {
        ("immortality", "Boots: survival")
    } else if threat.sustain >= 2 && !has_antiheal(&has) {
        (if defensive { "dominance_ice" } else if mage { "glowing_wand" } else { "sea_halberd" }, "Boots: anti-heal")
    } else if defensive && threat.magic >= 3 && !has("radiant_armor") {
        ("radiant_armor", "Boots: magic resist")
    } else if defensive && threat.physical >= 3 && !has("antique_cuirass") {
        ("antique_cuirass", "Boots: armor")
    } else if defensive {
        return None;
    } else if mage && threat.resistance >= 2 && !has("divine_glaive") {
        ("divine_glaive", "Boots: magic PEN")
    } else if !mage && needs_roar(&has, threat) {
        ("malefic_roar", "Boots: armor PEN")
    } else if carry && !mage && !has("windtalker") && !has("golden_staff") {
        ("windtalker", "Boots: crit + speed")
    } else if mage && !has("holy_crystal") {
        ("holy_crystal", "Boots: magic power")
    } else if !mage && (carry || t.scaling.is_some()) && !has("blade_of_despair") {
        ("blade_of_despair", "Boots: attack")
    } else {
        return None;
    };
    Some((slot, key, reason))
}

fn ordinary_target(keys: &[String], threat: &Threats, revive_spent: bool,
    struggling: bool, protected: u8) -> Option<Pick> {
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
    if threat.sustain >= 2 && !has_antiheal(&has) {
        if let Some(i) = ad {
            return Some((i, "sea_halberd", "Anti-heal"));
        }
        if let Some(i) = ap {
            return Some((i, "glowing_wand", "Anti-heal"));
        }
    }
    if needs_roar(&has, threat) {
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
pub(crate) fn sold(seed: u64, team: usize, lane: usize) -> Vec<(usize, String)> {
    if team >= 2 || lane >= 5 { return vec![]; }
    MATCHES.with(|all| all.borrow().get(&seed).map(|m|
        m.seats[team * 5 + lane].sold.clone()).unwrap_or_default())
}

// Resolve the previous frame's deferred buffs before end-of-match statistics.
pub(crate) fn settle(sim: &mut StableSim<'_>) {
    if !active() || (sim.tick()%CHECK_PERIOD!=1 && !sim.is_end()) {return;}
    let seed=crate::role_gear::simulation_seed(sim);
    MATCHES.with(|all| {
        let mut all=all.borrow_mut();
        let Some(m)=all.get_mut(&seed).filter(|m|m.potions) else {return};
        for s in &mut m.seats {
            if let Some((seat,id))=s.wallet.pending_player() {
                s.wallet.tick(sim,seed,seat,id,true);
            }
        }
    })
}

pub(crate) fn tick(sim: &mut StableSim<'_>) {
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
            if m.potions {
                for seat in &mut m.seats {
                    seat.wallet.check_owner(sim);
                }
            }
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
            if m.policy == Swaps::Off {continue;}
            let Some(entity) = p.champion() else { continue };
            let id = entity.id();
            let ready = crate::mlbb::rules::item_ready(sim, id, "immortality");
            seat.immortal_until = seat.immortal_until.max(ready);
            if seat.immortal_until > now && seat.immortal_until > ready {
                crate::mlbb::rules::keep_item_ready(sim, id, "immortality", seat.immortal_until);
            }
            if (seat.regular_used && (m.boots == Boots::Off || seat.boot_slot.is_some()))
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
            let owner = if m.boots != Boots::Off && seat.boot_slot.is_none() {
                crate::role_gear::boot_owner(seed, side, &champ, role)
            } else { None };
            let mut locked = protected(&keys, &pins_for(seat.accepts_pins, &champ, role));
            if let Some(key) = &owner {
                locked |= protected(&keys, &pins_for(seat.accepts_pins, key, role));
            }
            // A second sale cannot immediately discard the boots replacement.
            if let Some(slot) = seat.boot_slot { locked |= 1 << slot; }
            let threats = enemy[side].get_or_insert_with(|| threats(sim, side));
            let regular = if seat.regular_used { None } else {
                choose(&keys, threats, seat.immortal_until > now, p.deaths() >= 3, locked)
            };
            let boots = owner.as_deref().and_then(|key| {
                let traits = crate::champion_traits::traits(key).unwrap_or_default();
                if !eligible(m.boots, traits) { return None; }
                boot_target(&keys, locked, traits, threats, p.deaths() >= 3, &seat.sold)
            });
            let choices = if regular.is_some_and(|(_,key,_)| key == "winter_crown") {
                [regular, boots]
            } else { [boots, regular] };
            for (slot, target, reason) in choices.into_iter().flatten() {
            let sold = keys[slot].clone();
            let target = if sold.starts_with("mythical_") ||
                (crate::role_gear::is_completed_boot(base(&sold)) &&
                 matches!(crate::item_tiers::rule(), crate::item_tiers::Rule::FirstItemRadiant) && slot == 0) {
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
                items: keys.clone(),
                target,
                sale,
            });
            break;
            }
        }
        if m.potions && !crate::multiplayer::active() {
            for i in 0..sim.player_count() {
                let Some(p)=sim.player_at(i) else {continue};
                let (side,id)=(p.team(),p.id());
                let Some(lane)=p.lane().map(|l|l.code() as usize)else{continue};
                if side>=2 || lane>=5 {continue;}
                let idx=side*5+lane;
                let s=&mut m.seats[idx];
                s.wallet.tick(sim,seed,idx,id,s.offer.is_some());
            }
        }
    });
}

pub(crate) fn shop_visit(seed:u64, idx:usize, now:usize,field:bool,athlete:u64) {
    MATCHES.with(|all| {
        let Ok(mut all)=all.try_borrow_mut()else{return};
        if let Some(m)=all.get_mut(&seed).filter(|m|m.potions){
            if let Some(s)=m.seats.get_mut(idx){s.wallet.visit(now,field,athlete);}
        }
    })
}
pub(crate) fn potion_buys(seed:u64, team:usize,lane:usize)->Vec<String>{
    if team>=2 || lane>=5 {return vec![]}
    MATCHES.with(|a|a.borrow().get(&seed).map(|m|m.seats[team*5+lane].wallet.bought.clone()).unwrap_or_default())
}
pub(crate) fn power_potion(seed:u64, side:usize, lane:usize, now:usize)->bool{
    side<2 && lane<5 && MATCHES.with(|a|a.try_borrow().ok().is_some_and(|a|a.get(&seed).is_some_and(|m|m.potions && m.seats[side*5+lane].wallet.power(now))))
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
        assert!(seat.sold.is_empty());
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
        assert!(seat.regular_used);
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

#[cfg(test)]
mod boot_tests {
    use super::*;
    fn carry() -> ChampionTraits {
        ChampionTraits { class: Some(Class::Range), scaling: Some(Scaling::Ad), ..Default::default() }
    }
    fn items() -> Vec<String> {
        ["swift_boots","berserkers_fury","demon_hunter_sword","haas_claws",
         "hunter_strike","great_dragon_spear"].map(str::to_owned).to_vec()
    }
    #[test]
    fn scopes_use_class_and_never_assume_every_ranged_hero_is_a_marksman() {
        let mage = ChampionTraits { class: Some(Class::Magician), ranged: Some(true), ..Default::default() };
        let tank = ChampionTraits { class: Some(Class::Melee), tank:true, ..Default::default() };
        assert!(!eligible(Boots::Off,carry()));
        assert!(eligible(Boots::Marksmen,carry()));
        assert!(!eligible(Boots::Marksmen,mage));
        assert!(eligible(Boots::Damage,mage));
        assert!(!eligible(Boots::Damage,tank));
        assert!(eligible(Boots::Everyone,tank));
        assert!(!eligible(Boots::Damage,ChampionTraits::default()));
    }
    #[test]
    fn boots_cover_all_five_needs_with_no_duplicate_or_pinned_sales() {
        let mut k = items();
        let pick = |k:&[String], t:&Threats, deaths, mask|
            boot_target(k,mask,carry(),t,deaths,&[]).map(|p| p.1);
        let mut t = Threats::default();
        assert_eq!(pick(&k,&t,false,0),Some("windtalker"));
        assert_eq!(pick(&k,&t,true,0),Some("immortality"));
        assert_eq!(pick(&k,&t,false,1), None);
        assert_eq!(pick(&k[..5],&t,false,0),None);
        k[3] = "mlbb_dagger".into();
        assert_eq!(pick(&k,&t,false,0),None);
        k[3] = "mythical_windtalker".into();
        assert_eq!(pick(&k,&t,false,0),Some("blade_of_despair"));
        t.armor = 3;
        assert_eq!(pick(&k,&t,false,0),Some("malefic_roar"));
        t.sustain = 2;
        assert_eq!(pick(&k,&t,false,0),Some("sea_halberd"));
        k[0] = "boots".into();
        assert_eq!(pick(&k,&t,false,0),None);
    }
    #[test]
    fn each_allowance_is_spent_only_on_its_own_committed_trade() {
        for first_boot in [true,false] {
            let mut s = Seat::default();
            for boot in [first_boot,!first_boot] {
                let sale = Sale { sold: if boot {"swift_boots"} else {"blade_of_despair"}.into(),
                    refund: 300, cost: 800, reason: String::new() };
                s.record(if boot {0} else {1},false,500,Some(&sale));
                if s.sold.len()==1 {
                    assert_eq!(s.regular_used,!first_boot);
                    assert_eq!(s.boot_slot.is_some(),first_boot);
                }
            }
            assert_eq!(s.sold.len(),2);
            assert_eq!(s.boot_slot,Some(0));
            assert!(s.regular_used);
            assert_eq!(s.paid[..2],[Some(800);2]);
        }
    }
}

#[cfg(test)]
mod overlap_tests {
    use super::*;
    #[test]
    fn rc6_late_swaps_respect_old_and_new_lifebane_items_and_pins() {
        let t = Threats {
            sustain: 3,
            ..Default::default()
        };
        let carry = ChampionTraits {
            class: Some(Class::Range),
            scaling: Some(Scaling::Ad),
            ..Default::default()
        };
        for hold in [
            "necklace_of_durance",
            "evil_hunter",
            "sea_halberd",
            "glowing_wand",
            "dominance_ice",
        ] {
            let mut keys = [
                "swift_boots",
                "hunter_strike",
                "haas_claws",
                "corrosion_scythe",
                "demon_hunter_sword",
                "oracle",
            ]
            .map(str::to_owned);
            keys[5] = format!("mythical_{hold}");
            assert_eq!(ordinary_target(&keys, &t, false, false, 0), None);
            assert_ne!(
                boot_target(&keys, 0, carry, &t, false, &[]).map(|x| x.1),
                Some("sea_halberd")
            );
            keys[5] = "oracle".into();
            assert_eq!(
                ordinary_target(&keys, &t, false, false, 0).unwrap().1,
                "sea_halberd"
            );
            assert_eq!(ordinary_target(&keys, &t, false, false, 2), None);
        }
        assert!(!has_antiheal(&|k| k == "deadly_blade"));
    }

    #[test]
    fn rc6_gun_and_roar_need_a_high_armor_team() {
        let mut t = Threats {
            armor: 2,
            ..Default::default()
        };
        let mut keys = [
            "swift_boots",
            "hunter_strike",
            "haas_claws",
            "corrosion_scythe",
            "mythical_malefic_gun",
            "oracle",
        ]
        .map(str::to_owned);
        assert_eq!(ordinary_target(&keys, &t, false, false, 0), None);
        t.armor = 3;
        assert_eq!(
            ordinary_target(&keys, &t, false, false, 0),
            Some((1, "malefic_roar", "High armor"))
        );
        keys[5] = "mythical_malefic_roar".into();
        assert_eq!(ordinary_target(&keys, &t, false, false, 0), None);
    }
}
