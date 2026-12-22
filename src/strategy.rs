//! Single-player automatic destinations. Only the shop can commit a route.
//! Snapshots are local to the simulation worker, not shared by seed between passes.
use crate::{
    build_config::Role,
    champion_traits::{self, Class, Scaling},
};
use mod_api_stable::{SimOriginKindV1, StableSim};
use std::cell::RefCell;
#[derive(Default, Clone, Debug)]
pub(crate) struct Draft {
    sides: [Vec<String>; 2],
    gear: [Evidence; 2],
    last: [Option<String>; 10],
}
thread_local! {
    static CURRENT: RefCell<Option<(u64,Draft)>> = const {RefCell::new(None)};
}
pub(crate) fn start(sim: &StableSim<'_>) {
    let seed = crate::role_gear::simulation_seed(sim);
    let kind = sim
        .sim_origin()
        .and_then(|o| SimOriginKindV1::from_code(o.kind));
    CURRENT.with(|all| {
        let mut all = all.borrow_mut();
        *all = None;
        LATE.with(|v| v.borrow_mut().clear());
        crate::match_builds::log("plan.origin", || {
            format!(
                "{seed} {kind:?} {} {:?} players={} wallet={:?}",
                sim.tick(),
                std::thread::current().id(), sim.player_count(), sim.player_at(0).map(|p| p.gold())
            )
        });
        if seed == 0
            || sim.tick() > 1
            || crate::multiplayer::active()
            || !(matches!(
                kind,
                Some(SimOriginKindV1::ServerPresim | SimOriginKindV1::ClientMatchView)
            ) || crate::shop_mode::career_plan_start(sim))
        {
            return;
        }
        let mut draft = Draft::default();
        for i in 0..sim.player_count() {
            let Some(p) = sim.player_at(i) else { continue };
            if let Some(side) = draft.sides.get_mut(p.team()) {
                if let Some(name) = p.champion().and_then(|e| e.name()) {
                    side.push(name);
                }
            }
        }
        crate::match_builds::log("plan.draft", || format!("{seed} {kind:?} {draft:?}"));
        *all = Some((seed, draft));
    });
}
pub(crate) fn draft(seed: u64) -> Option<Draft> {
    CURRENT.with(|all| {
        let mut slot = all.borrow_mut();
        let (_, draft) = slot.as_mut().filter(|(s, _)| *s == seed)?;
        if draft.sides.iter().any(|side| side.len() != 5) {
            draft.sides = crate::route_choice::complete_teams(seed).unwrap_or_default();
        }
        Some(draft.clone())
    })
}

#[path = "strategy_profiles.rs"]
mod profiles;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kit {
    Front,
    Drain,
    Guard,
    Aid,
    Bruiser,
    Vamp,
    Weave,
    Crit,
    Speed,
    Burst,
    Wizard,
    Zone,
    Combo,
    Flex,
}
use Kit::*;

fn profile(hero: &str, role: Role) -> (Kit, &'static str, &'static str) {
    let data = champion_traits::traits(hero).unwrap_or_default();
    let (kit, a, b) = profiles::HEROES
        .iter()
        .find(|v| v.0 == hero)
        .map(|v| (v.1, v.2, v.3))
        .unwrap_or_else(|| {
            if data.tank || data.class == Some(Class::Tank) {
                (Front, "cursed_helmet", "")
            } else if data.flask_aid && (data.class == Some(Class::Util) || role == Role::Support) {
                (Aid, "flask_of_the_oasis", "")
            } else if data.scaling == Some(Scaling::Ap) || data.class == Some(Class::Magician) {
                (Wizard, "genius_wand", "lightning_truncheon")
            } else if data.class == Some(Class::Range) && data.scaling == Some(Scaling::Ad) {
                (Crit, "haas_claws", "berserkers_fury")
            } else if data.class == Some(Class::Assassin) && data.scaling == Some(Scaling::Ad) {
                (Burst, "hunter_strike", "blade_of_despair")
            } else if data.scaling == Some(Scaling::Ad) {
                (Bruiser, "war_axe", "brute_force_breastplate")
            } else {
                (Flex, "", "")
            }
        });
    match (role, kit) {
        (Role::Support, Front | Aid | Guard) => (kit, a, b),
        (Role::Support, Drain) => (Drain, "dominance_ice", "oracle"),
        // A lane assignment is not a class conversion. Chou has a real engage
        // build. Carry and damage kits need a working core even when roaming.
        (Role::Support, _) if hero == "mlbb_chou" || data.tank => (Front, "dominance_ice", "antique_cuirass"),
        (Role::Support, _) if data.flask_aid => (Aid, "flask_of_the_oasis", "fleeting_time"),
        (Role::Support, Zone) => (Zone, "ice_queen_wand", "glowing_wand"),
        (Role::Support, Wizard) if matches!(hero, "mlbb_nana" | "mlbb_vexana" | "mlbb_zhask") =>
            (Zone, "ice_queen_wand", "genius_wand"),
        (Role::Support, Flex) => (Flex, "fleeting_time", "immortality"),
        (Role::Mid, Drain) if hero == "mlbb_alice" => {
            (Drain, "clock_of_destiny", "concentrated_energy")
        }
        (Role::Top, Guard) => (Guard, "oracle", "cursed_helmet"),
        (Role::Jungle, Front) => (Front, "cursed_helmet", a),
        (Role::Jungle, Weave) => (Weave, "corrosion_scythe", "war_axe"),
        (Role::Jungle, Burst) if hero == "mlbb_chou" => (Burst, "hunter_strike", "war_axe"),
        _ => (kit, a, b),
    }
}

#[derive(Default, Copy, Clone, Debug)]
struct Threat {
    ad: u8,
    ap: u8,
    fast: u8,
    burst: u8,
    cc: u8,
    repeated: u8,
    healing: u8,
    tanks: u8,
    armor: u8,
    resist: u8,
    crit: u8,
}
impl Threat {
    fn read(foes: &[String]) -> Self {
        let mut t = Self::default();
        for name in foes {
            let c = champion_traits::traits(name).unwrap_or_default();
            let kit = profile(name, Role::Any).0;
            let magic =
                matches!(kit, Wizard | Zone | Combo | Drain | Aid) || name == "mlbb_johnson";
            t.ap += u8::from(magic || matches!(c.scaling, Some(Scaling::Ap | Scaling::Hybrid)));
            t.ad += u8::from(!magic && matches!(c.scaling, Some(Scaling::Ad | Scaling::Hybrid)));
            t.fast += u8::from(matches!(kit, Crit | Speed | Weave));
            t.crit += u8::from(kit == Crit);
            t.burst += u8::from(matches!(kit, Burst | Wizard | Combo));
            t.cc += u8::from(c.cc);
            t.repeated += u8::from(matches!(kit, Zone | Drain) || name == "mlbb_zhask");
            t.healing += if matches!(kit, Aid | Guard) {
                2
            } else {
                u8::from(matches!(kit, Vamp | Drain) || name == "mlbb_thamuz")
            };
            t.tanks += u8::from(c.tank || matches!(kit, Front | Drain | Guard));
        }
        t
    }
}

fn base(s: &str) -> &str {
    s.strip_prefix("mythical_").unwrap_or(s)
}
fn core_score(k: Kit, key: &str) -> i32 {
    let list: &[&str] = match k {
        Front => &[
            "cursed_helmet",
            "antique_cuirass",
            "dominance_ice",
            "radiant_armor",
            "guardian_helmet",
            "valkyries_shield",
            "brute_force_breastplate",
            "blade_armor",
            "immortality",
            "thunder_belt",
            "oracle",
            "chastise_pauldron",
        ],
        Guard => &[
            "flask_of_the_oasis",
            "oracle",
            "dominance_ice",
            "cursed_helmet",
            "antique_cuirass",
            "radiant_armor",
            "fleeting_time",
            "immortality",
            "valkyries_shield",
        ],
        Drain => &[
            "clock_of_destiny",
            "oracle",
            "cursed_helmet",
            "dominance_ice",
            "concentrated_energy",
            "radiant_armor",
            "antique_cuirass",
            "immortality",
            "brute_force_breastplate",
            "glowing_wand",
        ],
        Aid => &[
            "flask_of_the_oasis",
            "enchanted_talisman",
            "fleeting_time",
            "courage_bulwark",
            "oracle",
            "winter_crown",
            "immortality",
            "brute_force_breastplate",
            "valkyries_shield",
        ],
        Bruiser | Vamp => &[
            "war_axe",
            "bloodlust_axe",
            "brute_force_breastplate",
            "queens_wings",
            "hunter_strike",
            "oracle",
            "immortality",
            "antique_cuirass",
            "valkyries_shield",
            "malefic_roar",
            "sea_halberd",
        ],
        Weave => &[
            "war_axe",
            "corrosion_scythe",
            "demon_hunter_sword",
            "brute_force_breastplate",
            "queens_wings",
            "sea_halberd",
            "rose_gold_meteor",
            "immortality",
            "malefic_roar",
        ],
        Crit => &[
            "haas_claws",
            "berserkers_fury",
            "windtalker",
            "great_dragon_spear",
            "malefic_gun",
            "wind_of_nature",
            "blade_of_despair",
            "rose_gold_meteor",
            "sea_halberd",
            "immortality",
            "malefic_roar",
        ],
        Speed => &[
            "corrosion_scythe",
            "demon_hunter_sword",
            "golden_staff",
            "malefic_gun",
            "sea_halberd",
            "rose_gold_meteor",
            "wind_of_nature",
            "immortality",
            "malefic_roar",
        ],
        Burst => &[
            "hunter_strike",
            "blade_of_the_heptaseas",
            "blade_of_despair",
            "malefic_roar",
            "endless_battle",
            "rose_gold_meteor",
            "sea_halberd",
            "immortality",
            "war_axe",
        ],
        Wizard => &[
            "genius_wand",
            "lightning_truncheon",
            "holy_crystal",
            "divine_glaive",
            "blood_wings",
            "winter_crown",
            "glowing_wand",
            "wishing_lantern",
            "fleeting_time",
        ],
        Zone => &[
            "glowing_wand",
            "ice_queen_wand",
            "wishing_lantern",
            "genius_wand",
            "enchanted_talisman",
            "divine_glaive",
            "winter_crown",
            "fleeting_time",
            "holy_crystal",
        ],
        Combo => &[
            "genius_wand",
            "starlium_scythe",
            "concentrated_energy",
            "holy_crystal",
            "divine_glaive",
            "winter_crown",
            "blood_wings",
            "glowing_wand",
        ],
        Flex => &[
            "brute_force_breastplate",
            "immortality",
            "valkyries_shield",
            "antique_cuirass",
            "guardian_helmet",
            "radiant_armor",
            "fleeting_time",
            "queens_wings",
        ],
    };
    if list.contains(&key) {
        30
    } else if matches!(
        key,
        "guardian_helmet"
            | "brute_force_breastplate"
            | "immortality"
            | "antique_cuirass"
            | "valkyries_shield"
            | "radiant_armor"
            | "queens_wings"
            | "winter_crown"
            | "oracle"
            | "fleeting_time"
    ) {
        10
    } else {
        0
    }
}

#[derive(Debug)]
struct Plan<'a> {
    hero: &'a str,
    role: Role,
    path: Kit,
    first: &'static str,
    second: &'static str,
    threat: Threat,
    hash: u64,
    solo_front: bool,
    covered: bool,
}

impl<'a> Plan<'a> {
    fn new(hero: &'a str, role: Role, side: usize, seed: u64, draft: &Draft) -> Self {
        use crate::hooks::item_build_hook::{fnv, FNV_START};
        let (path, first, second) = profile(hero, role);
        let mut threat = Threat::read(&draft.sides[1 - side]);
        draft.gear[1 - side].apply(&mut threat);
        let solo_front = draft.sides[side].len() == 5
            && !draft.sides[side]
                .iter()
                .any(|n| n != hero && matches!(profile(n, Role::Any).0, Front | Drain | Guard));
        let hash = fnv(
            fnv(fnv(FNV_START, &seed.to_le_bytes()), hero.as_bytes()),
            &[side as u8, role as u8],
        );
        Self {
            hero,
            role,
            path,
            first,
            second,
            threat,
            hash,
            solo_front,
            covered: draft.gear[side].cuts.count_ones() >= 2,
        }
    }
    fn counter(&self, key: &str) -> i32 {
        let t = self.threat;
        match key {
            "blade_armor" if t.fast >= 2 || t.crit >= 1 => 14,
            "antique_cuirass" if t.ad.saturating_sub(t.fast) >= 2 => 12,
            "radiant_armor" if t.repeated >= 1 => 14,
            "valkyries_shield" if t.ap >= 2 && t.burst >= 1 => 13,
            "rose_gold_meteor" if t.ap >= 2 => 11,
            "chastise_pauldron" | "wind_of_nature" if t.fast >= 2 => 12,
            "brute_force_breastplate" if t.cc >= 3 => 10,
            "dominance_ice" if t.healing >= 2 || t.fast >= 2 => 15,
            "glowing_wand" | "sea_halberd" if t.healing >= 2 => 15,
            "winter_crown" | "immortality" if t.burst >= 2 => 10,
            "malefic_roar" if t.armor >= 2 => 15,
            "divine_glaive" if t.resist >= 2 => 15,
            "wishing_lantern" | "demon_hunter_sword" if t.tanks >= 2 => 13,
            _ => 0,
        }
    }
    fn score(&self, key: &str, held: &[&str], slot: usize, cost: usize) -> Option<i32> {
        use crate::hooks::item_build_hook::fnv;
        let key = base(key);
        let has = |k: &str| held.iter().any(|v| base(v) == k);
        let front = matches!(self.path, Front | Drain | Guard);
        if has(key)
            || (has("golden_staff")
                && matches!(
                    key,
                    "berserkers_fury" | "haas_claws" | "great_dragon_spear" | "windtalker"
                ))
            || (key == "golden_staff"
                && (has("berserkers_fury") || has("haas_claws") || has("great_dragon_spear")))
            || (key == "malefic_gun" && has("malefic_roar"))
            || (key == "malefic_roar" && has("malefic_gun") && self.threat.armor < 3)
            || (key == "wind_of_nature" && self.hero == "mlbb_sun")
            || (key == "flask_of_the_oasis" && !matches!(self.path, Aid | Guard))
            || (key == "oracle"
                && self.path == Front
                && self.hero != "mlbb_johnson"
                && !has("guardian_helmet"))
        {
            return None;
        }
        let primary = key == self.first;
        let secondary = key == self.second;
        let payoff = if primary || secondary {
            30
        } else {
            core_score(self.path, key)
        };
        if payoff == 0 {
            return None;
        }
        let count = held
            .iter()
            .filter(|k| {
                !crate::role_gear::is_completed_boot(k) && !crate::role_gear::is_jungle_key(k)
            })
            .count();
        let mut synergy = if primary {
            20
        } else if secondary {
            if has(self.first) {
                19
            } else {
                11
            }
        } else {
            0
        };
        if (key == "berserkers_fury" && has("haas_claws"))
            || (key == "haas_claws" && has("berserkers_fury"))
            || (key == "demon_hunter_sword" && has("corrosion_scythe"))
            || (key == "corrosion_scythe" && has("demon_hunter_sword"))
            || (key == "golden_staff" && has("demon_hunter_sword") && has("corrosion_scythe"))
        {
            synergy = 20;
        }
        if key == "golden_staff" && !has("demon_hunter_sword") {
            return None;
        }
        if key == "berserkers_fury"
            && !has("haas_claws")
            && !has("windtalker")
            && !has("great_dragon_spear")
        {
            return None;
        }
        if key == "oracle" && (has("bloodlust_axe") || has("concentrated_energy")) {
            synergy = synergy.max(9)
        }
        if key == "holy_crystal" && (has("genius_wand") || has("lightning_truncheon")) {
            synergy = synergy.max(11)
        }
        if key == "flask_of_the_oasis" && self.role == Role::Support {
            synergy = 20
        }
        if key == "thunder_belt" && slot >= 2 {
            return None;
        }
        let defensive = matches!(
            key,
            "guardian_helmet"
                | "immortality"
                | "brute_force_breastplate"
                | "winter_crown"
                | "queens_wings"
                | "rose_gold_meteor"
                | "wind_of_nature"
                | "oracle"
                | "antique_cuirass"
                | "radiant_armor"
                | "valkyries_shield"
                | "blade_armor"
        );
        let mut job = if front || self.path == Aid || !defensive {
            12
        } else if count >= 2 {
            8
        } else {
            0
        };
        if self.role == Role::Top && defensive && count >= 1 {
            job = 14
        }
        if self.role == Role::Mid
            && matches!(key, "genius_wand" | "lightning_truncheon" | "hunter_strike")
        {
            job = 15
        }
        if self.role == Role::Bottom
            && matches!(
                key,
                "windtalker" | "malefic_gun" | "demon_hunter_sword" | "haas_claws"
            )
        {
            job = 15
        }
        if self.role == Role::Jungle
            && matches!(
                key,
                "war_axe" | "genius_wand" | "hunter_strike" | "cursed_helmet" | "corrosion_scythe"
            )
        {
            job = 15
        }
        if self.role == Role::Support
            && matches!(
                key,
                "dominance_ice" | "fleeting_time" | "courage_bulwark" | "flask_of_the_oasis"
            )
        {
            job = 15
        }
        if self.hero == "mlbb_johnson"
            && matches!(key, "blade_armor" | "antique_cuirass" | "thunder_belt")
        {
            job = 15
        }
        let counter = if count == 0 && !front && !primary {
            0
        } else {
            self.counter(key)
        };
        let team =
            if self.covered && matches!(key, "dominance_ice" | "sea_halberd" | "glowing_wand") {
                -5
            } else if self.solo_front
                && (front || matches!(self.path, Bruiser | Vamp | Weave))
                && defensive
            {
                5
            } else {
                0
            };
        let mut timing = if count < 2 {
            12 - (cost / 275).min(12) as i32
        } else {
            6 - (cost / 550).min(6) as i32
        };
        if matches!(key, "immortality" | "winter_crown" | "wind_of_nature") && slot < 3 {
            timing -= 16;
        }
        if matches!(key, "divine_glaive" | "malefic_roar") && counter == 0 && slot < 4 {
            timing -= 12;
        }
        if matches!(key, "glowing_wand" | "sea_halberd" | "dominance_ice")
            && counter == 0
            && !primary
            && !secondary
        {
            timing -= 10;
        }
        if matches!(key, "radiant_armor" | "valkyries_shield") && self.threat.ap == 0 {
            timing -= 15;
        }
        if matches!(key, "blade_armor" | "antique_cuirass")
            && self.threat.ad == 0
            && self.hero != "mlbb_johnson"
        {
            timing -= 14;
        }
        let tie = ((fnv(self.hash, key.as_bytes()) >> 32) % 4) as i32;
        Some(payoff + job + synergy + counter + timing + team + tie)
    }
}

// Estimate one complete legal recipe, including the Mythical increment only
// where that slot can actually reach it. Never consume or predict shop gold.
fn estimate(key: &str, slot: usize, tiers: crate::item_tiers::Rule) -> usize {
    use crate::item_tiers::Rule::*;
    let upgraded = tiers == AllRadiants || (tiers == FirstItemRadiant && slot == 0);
    let target = if upgraded { key } else { base(key) };
    crate::mlbb::planning_cost(target).unwrap_or(2200)
}
fn boots_slot(pins: &[Option<String>], first: bool) -> Option<usize> {
    if pins
        .iter()
        .flatten()
        .any(|k| crate::role_gear::is_completed_boot(k))
    {
        return None;
    }
    let preferred = if first { 0 } else { 1 };
    (preferred..pins.len())
        .chain(0..preferred.min(pins.len()))
        .find(|&i| pins[i].is_none())
}
pub(crate) fn plan(
    draft: &Draft,
    seed: u64,
    side: usize,
    hero: &str,
    role: Role,
    mut row: Vec<Option<String>>,
    gear: crate::role_gear::Choice,
    keys: &[String],
    tiers: crate::item_tiers::Rule,
    mut available: impl FnMut(&str) -> bool,
) -> Option<Vec<String>> {
    use crate::{role_gear as gear_rules, smart_builds as smart};
    if side >= 2 || row.is_empty() || row.len() > 6 || role == Role::Any {
        return None;
    }
    let plan = Plan::new(hero, role, side, seed, draft);
    let reservations = row.iter().flatten().count();
    let start = crate::match_builds::trace_builds().then(std::time::Instant::now);
    let gear = crate::first_slot_rules::apply(gear, role);
    let role_keys: Vec<_> = row.iter().flatten().cloned().collect();
    if let Some(key) = gear_rules::extra_jungle_target(hero, role, gear, &role_keys) {
        let up = format!("mythical_{key}");
        let key = if available(&up) { up } else { key.to_string() };
        if let Some(si) = if gear.jungle_first {
            row.iter().position(Option::is_none)
        } else {
            (1..row.len())
                .find(|&i| row[i].is_none())
                .or_else(|| row.iter().position(Option::is_none))
        } {
            if available(&key) {
                row[si] = Some(key);
            }
        }
    }
    let roam = gear_rules::wants_roam_boots(role, gear);
    let retri = crate::jungle_order::wants_boots(role, gear);
    if roam || retri || crate::build_config::smart_boots_enabled() {
        if let Some(si) = boots_slot(
            &row,
            (roam && gear.roam_first) || (retri && gear.jungle_first),
        ) {
            let enemies = draft.sides[1 - side]
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>();
            let boot = smart::boots_for(hero, role, &enemies);
            let best = if matches!(plan.path, Front | Guard | Drain) && plan.threat.cc >= 3 {
                "tough_boots"
            } else {
                boot
            };
            if available(best) {
                row[si] = Some(best.into());
            }
        }
    }
    let mut fit = smart::career_fit(hero, role);
    if role == Role::Support && !matches!(plan.path, Front | Guard | Drain | Aid | Flex) {
        fit = fit.with_roam_kit();
    }
    for i in 0..row.len() {
        if row[i].is_some() {
            continue;
        }
        let held: Vec<&str> = row.iter().flatten().map(String::as_str).collect();
        let budget = smart::Budget::spent(held.iter().copied(), fit);
        let mut best = None;
        let mut score = i32::MIN;
        for key in keys {
            let Some(points) = plan.score(key, &held, i, estimate(key, i, tiers)) else {
                continue;
            };
            if points <= score
                || !fit.fits_slot(key, i)
                || !crate::jungle_mode::current().allows(key)
                || budget.rejects(key).is_some()
                || !budget.suits_champion(key)
                || !available(key)
            {
                continue;
            }
            score = points;
            best = Some(key);
        }
        let Some(key) = best else {
            crate::match_builds::log("plan.exhausted", || {
                format!("{seed} {hero} {role:?} slot={i} {held:?}")
            });
            return None;
        };
        row[i] = Some(key.clone());
    }
    crate::match_builds::log("plan.selected", || {
        format!(
            "{seed} side={side} reserved={reservations} us={} {plan:?} {row:?}",
            start.map(|s| s.elapsed().as_micros()).unwrap_or_default()
        )
    });
    row.into_iter().collect()
}

// Accumulate one bit per opposing seat, even if a base and its Mythical both
// generate receipts. Only committed purchases count. The snapshot is consulted
// once after the fourth slot starts, before any sale, never to change a debit.
#[derive(Clone, Debug, Default)]
struct Evidence {
    armor: u8,
    resist: u8,
    sustain: u8,
    crit: u8,
    cuts: u8,
}
impl Evidence {
    fn add(&mut self, lane: u8, item: &str) {
        let bit = 1 << lane;
        let k = base(item);
        if matches!(
            k,
            "antique_cuirass"
                | "blade_armor"
                | "dominance_ice"
                | "chastise_pauldron"
                | "brute_force_breastplate"
        ) {
            self.armor |= bit;
        }
        if matches!(
            k,
            "radiant_armor" | "valkyries_shield" | "oracle" | "rose_gold_meteor"
        ) {
            self.resist |= bit;
        }
        if matches!(
            k,
            "haas_claws"
                | "oracle"
                | "flask_of_the_oasis"
                | "bloodlust_axe"
                | "concentrated_energy"
                | "guardian_helmet"
        ) {
            self.sustain |= bit;
        }
        if matches!(
            k,
            "berserkers_fury" | "great_dragon_spear" | "scarlet_phantom"
        ) {
            self.crit |= bit;
        }
        if matches!(
            k,
            "glowing_wand"
                | "sea_halberd"
                | "dominance_ice"
                | "necklace_of_durance"
                | "evil_hunter"
        ) {
            self.cuts |= bit;
        }
    }
    fn apply(&self, t: &mut Threat) {
        t.armor = self.armor.count_ones() as u8;
        t.resist = self.resist.count_ones() as u8;
        t.healing = t.healing.max(self.sustain.count_ones() as u8);
        t.crit = t.crit.max(self.crit.count_ones() as u8);
    }
}
thread_local! {
    static LATE:RefCell<Vec<(usize,String)>>=const{RefCell::new(Vec::new())};
}
pub(crate) fn receipt(
    seed: u64,
    athlete: usize,
    side: u8,
    lane: u8,
    key: &str,
    entered_fourth: bool,
) {
    if side > 1 || lane >= 5 {
        return;
    }
    CURRENT.with(|v| {
        let mut c = v.borrow_mut();
        let Some((_, d)) = c.as_mut().filter(|(s, _)| *s == seed) else {
            return;
        };
        d.gear[side as usize].add(lane, key);
        if entered_fourth {
            if let Some(old) = d.last[side as usize * 5 + lane as usize].take() {
                LATE.with(|v| v.borrow_mut().push((athlete, old)));
            }
        }
    });
}
pub(crate) fn remember(side: usize, lane: usize, last: String) {
    if side < 2 && lane < 5 {
        CURRENT.with(|v| {
            if let Some((_, d)) = v.borrow_mut().as_mut() {
                d.last[side * 5 + lane] = Some(last)
            }
        })
    }
}
pub(crate) fn due(athlete: usize) -> Option<String> {
    LATE.with(|v| {
        let mut jobs = v.borrow_mut();
        if jobs.is_empty() {
            return None;
        }
        let pos = jobs.iter().position(|j| j.0 == athlete)?;
        Some(jobs.swap_remove(pos).1)
    })
}
pub(crate) fn flex(
    draft: &Draft,
    seed: u64,
    side: usize,
    hero: &str,
    role: Role,
    keys: &[String],
    tiers: crate::item_tiers::Rule,
    available: impl FnMut(&str) -> bool,
) -> Option<String> {
    if keys.len() != 6 || side > 1 {
        return None;
    }
    let mut row: Vec<_> = keys.iter().cloned().map(Some).collect();
    let old = row[5].take()?;
    if crate::role_gear::is_completed_boot(&old) || crate::role_gear::is_jungle_key(&old) {
        return None;
    }
    let p = Plan::new(hero, role, side, seed, draft);
    if base(&old) == p.first || base(&old) == p.second {
        return None;
    }
    let new = plan(
        draft,
        seed,
        side,
        hero,
        role,
        row,
        crate::role_gear::Choice::disabled(),
        crate::strategy_ui::mod_final_items(),
        tiers,
        available,
    )?
    .pop()?;
    let held: Vec<_> = keys[..5].iter().map(String::as_str).collect();
    let value = |k: &str| p.score(k, &held, 5, estimate(k, 5, tiers));
    if p.counter(base(&new)) > p.counter(base(&old)) && value(&new)? >= value(&old)? + 5 {
        crate::match_builds::log("plan.flex", || {
            format!("{seed} side={side} {hero} {old} -> {new} {:?}", p.threat)
        });
        Some(new)
    } else {
        None
    }
}
#[cfg(test)]
#[test]
fn evidence_counts_distinct_holders_and_new_sets_clear_pending_work() {
    let mut e = Evidence::default();
    e.add(0, "antique_cuirass");
    e.add(0, "mythical_antique_cuirass");
    e.add(2, "blade_armor");
    e.add(3, "oracle");
    let mut t = Threat::default();
    e.apply(&mut t);
    assert_eq!((t.armor, t.resist, t.healing), (2, 1, 1));
    CURRENT.with(|v| *v.borrow_mut() = Some((17, Draft::default())));
    remember(0, 3, "mythical_hunter_strike".into());
    receipt(18, 9, 0, 3, "boots", true);
    assert_eq!(due(9), None);
    receipt(17, 9, 0, 3, "boots", true);
    assert_eq!(due(8), None);
    assert_eq!(due(9).as_deref(), Some("mythical_hunter_strike"));
    receipt(17, 9, 0, 3, "boots", true);
    assert_eq!(due(9), None);
    CURRENT.with(|v| *v.borrow_mut() = None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_tiers::Rule;
    use std::collections::HashSet;
    fn keys() -> Vec<String> {
        crate::mlbb::catalog_rows()
            .filter(|(_, _, tier, retired, _)| *tier == 4 && !retired)
            .map(|(s, _, _, _, up)| {
                if up {
                    format!("mythical_{s}")
                } else {
                    s.to_string()
                }
            })
            .collect()
    }
    fn auto(
        hero: &str,
        role: Role,
        seed: u64,
        foes: &[&str],
        row: Vec<Option<String>>,
        tiers: Rule,
    ) -> Vec<String> {
        let mut d = Draft::default();
        d.sides[1] = foes.iter().map(|v| v.to_string()).collect();
        plan(
            &d,
            seed,
            0,
            hero,
            role,
            row,
            crate::role_gear::Choice::shared_default(),
            &keys(),
            tiers,
            |_| true,
        )
        .unwrap_or_else(|| panic!("empty route {hero} {role:?} {seed}"))
    }
    fn six(h: &str, r: Role, s: u64) -> Vec<String> {
        auto(h, r, s, &[], vec![None; 6], Rule::AllRadiants)
            .iter()
            .map(|v| base(v).into())
            .collect()
    }
    #[test]
    fn all_51_profiles_have_real_anchors_and_six_unique_targets_across_five_lanes() {
        let mut names = HashSet::new();
        let finals = keys();
        for &(hero, _, a, b) in profiles::HEROES {
            assert!(names.insert(hero));
            for k in [a, b] {
                assert!(finals.iter().any(|s| base(s) == k), "{hero} {k}");
            }
            for role in Role::ALL.into_iter().skip(1) {
                let plan = six(hero, role, 311);
                assert_eq!(
                    plan.iter().collect::<HashSet<_>>().len(),
                    6,
                    "{hero} {plan:?}"
                );
                assert!(
                    !(plan.iter().any(|v| v == "golden_staff")
                        && plan.iter().any(|v| v == "berserkers_fury"))
                );
                if !matches!(hero, "mlbb_argus" | "mlbb_layla" | "mlbb_miya")
                {
                    assert!(
                        !plan.iter().any(|v| v == "berserkers_fury"),
                        "{hero} {plan:?}"
                    );
                }
                assert!(
                    plan.iter()
                        .filter(|v| crate::role_gear::is_completed_boot(v))
                        .count()
                        <= 1
                );
                assert_eq!(plan, six(hero, role, 311));
            }
        }
        assert_eq!(names.len(), 51);
    }
    #[test]
    fn roam_respects_kit_without_relaxing_normal_role_rules() {
        for (h, a, b) in [
            ("mlbb_layla", "haas_claws", "berserkers_fury"),
            ("mlbb_karrie", "corrosion_scythe", "demon_hunter_sword"),
            ("mlbb_julian", "genius_wand", "starlium_scythe"),
            ("mlbb_alpha", "war_axe", "bloodlust_axe"),
            ("mlbb_thamuz", "war_axe", "corrosion_scythe"),
            ("mlbb_harley", "genius_wand", "lightning_truncheon"),
            ("mlbb_saber", "hunter_strike", "blade_of_despair"),
            ("boomerang_hunter", "haas_claws", "berserkers_fury"),
            ("magic_knight", "genius_wand", "lightning_truncheon"),
        ] {
            for seed in [1, 37, 811] {
                let row = six(h, Role::Support, seed);
                let core: Vec<_> = row.iter()
                    .filter(|v| !crate::role_gear::is_completed_boot(v))
                    .take(3)
                    .map(String::as_str)
                    .collect();
                assert!(core.contains(&a) && core.contains(&b),"{h} {row:?}");
                assert!(!row.iter().any(|v| v=="flask_of_the_oasis"),"{h} {row:?}");
            }
        }
        for h in ["mlbb_johnson","mlbb_franco","mlbb_chou","mlbb_minotaur","mlbb_angela"] {
            let row=six(h,Role::Support,777);
            assert!(!row.iter().any(|v|matches!(v.as_str(),"haas_claws"|"berserkers_fury"|"hunter_strike"|"corrosion_scythe")),"{h} {row:?}");
        }
        let manual=crate::smart_builds::Budget::empty(crate::smart_builds::fit("boomerang_hunter",Role::Support));
        assert!(manual.rejects("berserkers_fury").is_some());
    }
    #[test]
    fn intended_crit_speed_and_hybrid_paths_have_complements() {
        for (h, key) in [
            ("mlbb_karrie", "golden_staff"),
            ("mlbb_sun", "demon_hunter_sword"),
            ("mlbb_layla", "berserkers_fury"),
            ("mlbb_argus", "berserkers_fury"),
            ("mlbb_alice", "clock_of_destiny"),
            ("mlbb_alice", "oracle"),
            ("mlbb_julian", "starlium_scythe"),
            ("mlbb_roger", "corrosion_scythe"),
        ] {
            let v = six(h, Role::Top, 18);
            assert!(v.iter().any(|s| s == key), "{h} {key} {v:?}");
        }
        assert_eq!(six("mlbb_chou", Role::Top, 18)[0], "hunter_strike");
        assert!(!six("mlbb_chou", Role::Support, 18)
            .iter()
            .any(|s| s == "hunter_strike"));
    }
    #[test]
    fn later_pins_and_complete_rows_are_authoritative() {
        let pin = Some("mythical_berserkers_fury".to_owned());
        let mut row = vec![None; 6];
        row[5] = pin.clone();
        let plan = auto(
            "mlbb_karrie",
            Role::Bottom,
            5,
            &[],
            row,
            Rule::FirstItemRadiant,
        );
        assert_eq!(plan[5], pin.unwrap());
        assert!(!plan.iter().any(|k| base(k) == "golden_staff"));
        let manual = plan.iter().cloned().map(Some).collect();
        assert_eq!(
            plan,
            auto(
                "mlbb_johnson",
                Role::Support,
                7,
                &[],
                manual,
                Rule::NoRadiants
            )
        );
    }
    #[test]
    fn counter_signals_are_conditional_on_enemy_evidence() {
        let mut p = Plan::new("mlbb_franco", Role::Support, 0, 33, &Draft::default());
        for key in [
            "dominance_ice",
            "malefic_roar",
            "divine_glaive",
            "blade_armor",
            "wishing_lantern",
            "radiant_armor",
            "winter_crown",
            "brute_force_breastplate",
        ] {
            assert_eq!(p.counter(key), 0);
        }
        p.threat = Threat {
            armor: 2,
            resist: 2,
            cc: 3,
            ..Threat::default()
        };
        assert!(
            p.counter("divine_glaive") > 0
                && p.counter("malefic_roar") > 0
                && p.counter("brute_force_breastplate") > 0
        );
        p.threat = Threat::read(
            &[
                "mlbb_layla",
                "mlbb_hylos",
                "mlbb_estes",
                "mlbb_franco",
                "mlbb_valir",
            ]
            .map(String::from),
        );
        for key in [
            "dominance_ice",
            "sea_halberd",
            "blade_armor",
            "wishing_lantern",
            "radiant_armor",
        ] {
            assert!(p.counter(key) > 0, "{key}")
        }
        assert_eq!(p.counter("malefic_roar"), 0);
    }
    #[test]
    fn comparable_flex_slots_vary_but_do_not_displace_the_core() {
        let mut observed = HashSet::new();
        for s in 1..40 {
            let v = six("mlbb_layla", Role::Bottom, s);
            assert_eq!(v[0], "haas_claws");
            observed.insert(v);
        }
        assert!(observed.len() > 1);
    }
    #[test]
    fn no_candidate_does_not_resurrect_retired_or_unavailable_items() {
        let r = plan(
            &Draft::default(),
            1,
            0,
            "unknown_pack",
            Role::Top,
            vec![None; 6],
            crate::role_gear::Choice::disabled(),
            &keys(),
            Rule::AllRadiants,
            |_| false,
        );
        assert!(r.is_none());
        let fallback = six("unknown_pack", Role::Top, 41);
        assert!(!fallback.iter().any(|k| k == "berserkers_fury"));
    }
    #[test]
    fn pricing_only_counts_the_mythical_step_if_reachable() {
        for k in keys() {
            if k.starts_with("mythical_") {
                assert!(crate::mlbb::planning_cost(&k).is_some(), "{k}");
                assert!(
                    estimate(&k, 1, Rule::NoRadiants) < estimate(&k, 1, Rule::AllRadiants),
                    "{k}"
                );
                assert_eq!(
                    estimate(&k, 0, Rule::FirstItemRadiant),
                    estimate(&k, 0, Rule::AllRadiants)
                );
                assert_eq!(
                    estimate(&k, 4, Rule::FirstItemRadiant),
                    estimate(&k, 4, Rule::NoRadiants)
                );
            }
        }
    }
}

#[test]
fn native_ally_heals_and_non_healers_have_distinct_roam_plans() {
    for hero in [
        "mlbb_angela",
        "mlbb_estes",
        "mlbb_minotaur",
        "mlbb_johnson",
        "mlbb_franco",
        "mlbb_chou",
    ] {
        let budget = crate::smart_builds::Budget::empty(crate::smart_builds::career_fit(
            hero,
            Role::Support,
        ));
        let aid = matches!(hero, "mlbb_angela" | "mlbb_minotaur" | "mlbb_estes");
        assert_eq!(
            budget.rejects("mythical_flask_of_the_oasis").is_none(),
            aid,
            "{hero}"
        );
        let keys = crate::mlbb::catalog_rows()
            .filter(|(_, _, tier, retired, _)| *tier == 4 && !retired)
            .map(|(s, _, _, _, up)| {
                if up {
                    format!("mythical_{s}")
                } else {
                    s.to_string()
                }
            })
            .collect::<Vec<_>>();
        let row = plan(
            &Draft::default(),
            100,
            0,
            hero,
            Role::Support,
            vec![None; 6],
            crate::role_gear::Choice::shared_default(),
            &keys,
            crate::item_tiers::Rule::AllRadiants,
            |_| true,
        )
        .unwrap();
        assert_eq!(
            row.iter().take(2).any(|s| base(s) == "flask_of_the_oasis"),
            aid,
            "{hero} {row:?}"
        );
    }
}
