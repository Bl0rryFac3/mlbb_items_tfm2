//! AI casts driven by combat events. Stats here use TFM2 units.
use mod_api_stable::{AttackTypeV1, BuffV1, DamageTypeV1, EntityKindV1, StableSim};

use crate::role_gear::Retribution;

pub(crate) const UNLOCK: usize = 5;
pub(crate) const MASTERY: usize = 15;
const CAST_RANGE: u64 = 32 * crate::DISTANCE_UNITS_PER_RANGE as u64;
const COOLDOWN: f64 = 35.0;
const DURATION: f64 = 3.0;
const HERO_DAMAGE: usize = 15;

pub(crate) fn trace(message: impl FnOnce() -> String) {
    use std::{fs::File, io::Write, sync::{Mutex, OnceLock}};
    static TRACE: OnceLock<Option<Mutex<File>>> = OnceLock::new();
    let file = TRACE.get_or_init(|| {
        std::env::var_os("MLBB_RETRIBUTION_TRACE")?;
        File::create(crate::config::mod_dir().join("retribution-playtest.log")).ok().map(Mutex::new)
    });
    if let Some(file) = file {
        if let Ok(mut file) = file.lock() {
            let _ = writeln!(file, "{}", message());
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct State {
    pub modern: bool,
    pub blessing: Retribution,
    pub equipped: bool,
    pub completed: bool,
    pub credits: usize,
    pub ready: usize,
    pub drain: Option<Drain>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Status {
    modern: bool,
    blessing: Retribution,
    equipped: bool,
    completed: bool,
    credits: usize,
    ready: usize,
}

impl From<State> for Status {
    fn from(state: State) -> Self {
        Self {
            modern: state.modern,
            blessing: state.blessing,
            equipped: state.equipped,
            completed: state.completed,
            credits: state.credits,
            ready: state.ready,
        }
    }
}

impl Status {
    pub(crate) fn blessing(self) -> Retribution {
        self.blessing
    }

    pub(crate) fn display(self, now: usize) -> (String, &'static str) {
        let name = self.blessing.label();
        if self.blessing == Retribution::None {
            return ("Retribution
Off".into(), "#aeb4c3ff");
        }
        if self.blessing == Retribution::Auto {
            return ("Retribution
Waiting for role".into(), "#aeb4c3ff");
        }
        let (state, colour) = if !self.equipped {
            ("Needs boots".into(), "#d6be7aff")
        } else if now < self.ready {
            let seconds = ((self.ready - now) as f64 / crate::TICKS_PER_SECOND).ceil() as usize;
            (format!("Cooldown {seconds}s"), "#84b9ffff")
        } else if self.credits >= UNLOCK && (self.completed || self.modern) {
            ("Ready · Hero or camp".into(), "#92dc7bff")
        } else {
            ("Ready · Neutral only".into(), "#d6be7aff")
        };
        if self.modern {
            let progress = if self.credits < UNLOCK { format!("{}/5",self.credits) }
                else if self.credits < MASTERY { format!("{}/15",self.credits) }
                else { "15/15".into() };
            let extra = if self.credits >= MASTERY && self.equipped { " · +5 ATK, +5 AP, +50 HP" } else { "" };
            return (format!("{name} · {progress}\n{state}{extra}"),colour);
        }
        (format!("{name} · {}/{}
{state}", self.credits, UNLOCK), colour)
    }
}

impl State {
    pub(crate) fn update(&mut self, keys: &[String], hero_credits: usize) {
        self.completed = keys.iter().any(|key| crate::role_gear::is_completed_boot(key));
        self.equipped = self.completed || keys.iter().any(|key| key == "boots");
        self.credit(hero_credits);
    }

    pub(crate) fn credit(&mut self, n: usize) {
        if self.equipped && !matches!(self.blessing, Retribution::None | Retribution::Auto) {
            self.credits = self.credits.saturating_add(n).min(if self.modern { MASTERY } else { UNLOCK });
        }
    }

    fn ready(self, now: usize) -> bool {
        self.equipped
            && now >= self.ready
            && !matches!(self.blessing, Retribution::None | Retribution::Auto)
    }
}

pub(crate) fn neutral(kind: Option<EntityKindV1>) -> bool {
    matches!(kind, Some(EntityKindV1::Jungle | EntityKindV1::Epic | EntityKindV1::Serpen))
}

fn objective(kind: EntityKindV1) -> bool {
    matches!(kind, EntityKindV1::Epic | EntityKindV1::Serpen)
}

fn secure_damage(level: usize, max_hp: usize, kind: EntityKindV1) -> usize {
    let cap = if objective(kind) { 12 } else { 24 };
    (45 + 8 * level.min(20)).min(max_hp.saturating_mul(cap).div_ceil(100))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum Priority {
    Objective,
    Camp,
    Hero,
}

#[derive(Clone, Copy)]
pub(crate) struct Cast {
    pub caster: usize,
    pub target: usize,
    pub priority: Priority,
    damage: usize,
}

pub(crate) fn candidate(sim: &StableSim<'_>, state: State, caster: usize, target: usize) -> Option<Cast> {
    if caster == target || !state.ready(sim.tick()) || sim.distance_sq(caster, target) > CAST_RANGE.pow(2) {
        return None;
    }
    let attacker = sim.get_entity(caster).filter(|e| e.is_alive())?;
    let enemy = sim.get_entity(target).filter(|e| e.is_alive() && e.is_targetable())?;
    let kind = enemy.kind()?;
    let (hp, max_hp) = enemy.hp();
    let (priority, damage) = if neutral(Some(kind)) {
        let damage = secure_damage(attacker.level(), max_hp, kind);
        if hp.saturating_add(enemy.shield()) > damage || damage == 0 {
            return None;
        }
        (if objective(kind) { Priority::Objective } else { Priority::Camp }, damage)
    } else if kind == EntityKindV1::Champion
        && enemy.team() != attacker.team()
        && (state.completed || state.modern)
        && state.credits >= UNLOCK
        && hero_opportunity(&attacker, hp, max_hp, state.blessing)
    {
        (Priority::Hero, HERO_DAMAGE)
    } else {
        return None;
    };
    Some(Cast { caster, target, priority, damage })
}

fn hero_opportunity(
    attacker: &mod_api_stable::StableEntity<'_, '_>,
    target_hp: usize,
    target_max: usize,
    blessing: Retribution,
) -> bool {
    let (hp, max) = attacker.hp();
    match blessing {
        Retribution::Ice => target_hp.saturating_mul(100) <= target_max.saturating_mul(85),
        Retribution::Flame => target_hp.saturating_mul(100) >= target_max.saturating_mul(35),
        Retribution::Bloody => hp.saturating_mul(100) <= max.saturating_mul(85),
        _ => false,
    }
}

pub(crate) fn cooldown(now: usize) -> usize {
    now.saturating_add(crate::ticks(COOLDOWN))
}

// Capture the impact point while the target still exists. The animation
// outlives a lethal hit and never follows a replacement entity.
fn show_impact(sim: &mut StableSim<'_>, caster: usize, target: usize, blessing: Retribution) {
    use mod_api_stable::{InputTargetV1, SimOriginKindV1};
    let Some(origin) = sim.sim_origin() else { return };
    if !matches!(SimOriginKindV1::from_code(origin.kind),
        Some(SimOriginKindV1::ClientMatchView | SimOriginKindV1::ClientSpectate)) {
        return;
    }
    let name = match blessing {
        Retribution::Ice => "mlbb_retribution_ice",
        Retribution::Flame => "mlbb_retribution_flame",
        Retribution::Bloody => "mlbb_retribution_bloody",
        Retribution::Auto | Retribution::None => return,
    };
    let Some((x, y)) = sim.get_entity(target).map(|e| e.pos()) else { return };
    let accepted = sim.play_view_effect(name, caster, &InputTargetV1::pos(x, y), 0, 0, 0);
    trace(|| format!("impact seed={} tick={} origin={} name={name} caster={caster} target={target} x={x} y={y} accepted={accepted}",
        sim.seed(), sim.tick(), origin.kind));
}

pub(crate) fn cast(sim: &mut StableSim<'_>, selected: Cast, blessing: Retribution) -> Option<Drain> {
    let Cast { caster, target, priority, damage } = selected;
    show_impact(sim, caster, target, blessing);
    sim.deal_damage_typed(caster, target, damage, DamageTypeV1::Fixed, AttackTypeV1::Item);
    if priority != Priority::Hero || !sim.get_entity(target).is_some_and(|e| e.is_alive()) {
        return None;
    }
    let duration = crate::ticks(DURATION);
    let modern = crate::shop_mode::rules(crate::role_gear::simulation_seed(sim)).modern_boots;
    let level = sim.get_entity(caster)?.level().min(15) as i32;
    match blessing {
        Retribution::Ice => {
            let mut effect = BuffV1::timed("mlbb_retribution_ice_down", duration);
            let speed = if modern { 13 + level / 2 } else { 18 };
            effect.move_speed_mult = -speed;
            crate::refresh_buff(sim, target, "mlbb_retribution_ice_down", &effect);
            let mut effect = BuffV1::timed("mlbb_retribution_ice_up", duration);
            effect.move_speed_mult = speed;
            crate::refresh_buff(sim, caster, "mlbb_retribution_ice_up", &effect);
        }
        Retribution::Flame => {
            let stat = sim.get_entity(target)?.stat();
            let attack = if modern { (8+level).min(stat.attack as i32) } else { (stat.attack / 8).min(14) as i32 };
            let power = if modern { (8+level).min(stat.magic_power as i32) } else { (stat.magic_power / 8).min(18) as i32 };
            let mut down = BuffV1::timed("mlbb_retribution_flame_down", duration);
            down.attack = -attack;
            down.magic_power = -power;
            crate::refresh_buff(sim, target, "mlbb_retribution_flame_down", &down);
            let mut up = BuffV1::timed("mlbb_retribution_flame_up", duration);
            up.attack = attack;
            up.magic_power = power;
            crate::refresh_buff(sim, caster, "mlbb_retribution_flame_up", &up);
        }
        Retribution::Bloody => {
            let max_hp = sim.get_entity(caster)?.hp().1;
            return Some(Drain {
                target,
                next: sim.tick().saturating_add(crate::ticks(1.0)),
                amount: if modern { 10 + crate::mlbb::MlbbItem::bonus_equipment_hp(sim,caster) / 50 } else { 6 + max_hp / 100 },
                left: 3,
            });
        }
        _ => {}
    }
    None
}

#[derive(Clone, Copy)]
pub(crate) struct Drain {
    pub target: usize,
    pub next: usize,
    amount: usize,
    left: u8,
}

impl Drain {
    pub(crate) fn tick(mut self, sim: &mut StableSim<'_>, caster: usize, equipped: bool) -> Option<Self> {
        if !equipped || !sim.get_entity(caster).is_some_and(|e| e.is_alive()) {
            return None;
        }
        let target = self.target;
        let hp = sim.get_entity(target).filter(|e| e.is_alive() && e.is_targetable())?.hp().0;
        sim.deal_damage_typed(caster, target, self.amount, DamageTypeV1::Ap, AttackTypeV1::Item);
        let after = sim.get_entity(target).map_or(0, |e| e.hp().0);
        let restored = hp.saturating_sub(after).min(self.amount);
        if restored > 0 {
            crate::heal_shield_power::unraised(|| sim.heal(caster, caster, restored));
        }
        self.left -= 1;
        self.next = self.next.saturating_add(crate::ticks(1.0));
        (self.left > 0).then_some(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_requires_equipped_boots_and_survives_an_upgrade_or_sale() {
        let mut state = State { blessing: Retribution::Ice, ..State::default() };
        state.update(&[], 3);
        assert_eq!(state.credits, 0);
        state.update(&["boots".into()], 4);
        assert!(state.ready(0));
        assert!(!state.completed);
        state.update(&["warrior_boots".into()], 2);
        assert!(state.completed);
        assert_eq!(state.credits, UNLOCK);
        state.update(&[], 1);
        assert!(!state.ready(0));
        assert_eq!(state.credits, UNLOCK);
        state.update(&["swift_boots".into()], 0);
        assert!(state.ready(0));
        state.ready = cooldown(20);
        assert!(!state.ready(state.ready - 1));
        assert!(state.ready(state.ready));
    }

    #[test]
    fn only_creeps_and_named_objectives_are_neutral() {
        for kind in [EntityKindV1::Jungle, EntityKindV1::Epic, EntityKindV1::Serpen] {
            assert!(neutral(Some(kind)));
        }
        for kind in [EntityKindV1::Champion, EntityKindV1::Minion, EntityKindV1::Tower, EntityKindV1::Summon, EntityKindV1::Nexus] {
            assert!(!neutral(Some(kind)));
        }
        assert!(!neutral(None));
        assert_eq!(secure_damage(7, 300, EntityKindV1::Jungle), 72);
        assert_eq!(secure_damage(7, 500, EntityKindV1::Epic), 60);
    }
}

#[test]
fn modern_boot_progress_is_per_holder_and_stops_at_mastery() {
    for blessing in [Retribution::Flame,Retribution::Ice,Retribution::Bloody] {
        let mut s=State {blessing,modern:true,..Default::default()};
        s.update(&[],7);assert_eq!(s.credits,0);
        s.update(&["boots".into()],4);
        assert!(Status::from(s).display(0).0.contains("Neutral only"));
        s.credit(1);assert!(Status::from(s).display(0).0.contains("Hero or camp"));
        s.update(&["rapid_boots".into()],9);assert_eq!(s.credits,14);
        s.ready=500;
        s.update(&[],4);assert_eq!(s.credits,14);
        s.update(&["boots".into()],4);assert_eq!(s.credits,15);
        assert!(!s.ready(499));assert!(s.ready(500));
    }
}
