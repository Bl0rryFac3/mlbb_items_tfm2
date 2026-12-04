//! Effective equipment slots in Boots + Retribution. Keep the source slot
//! so the planner can explain a move without changing a player's saved pins.
use crate::{build_config::Role, jungle_mode::Mode, role_gear::{Choice, Retribution}};

#[derive(Clone, Default)]
pub(crate) struct Slot {
    pub key: Option<String>,
    pub original: Option<usize>,
}

pub(crate) struct Plan {
    pub slots: Vec<Slot>,
    pub unavailable: Vec<usize>,
    pub duplicate_boots: Vec<usize>,
    pub skipped: Option<usize>,
}

pub(crate) fn wants_boots(role: Role, choice: Choice) -> bool {
    crate::jungle_mode::current().applies(role) && choice.retribution != Retribution::None
}

pub(crate) fn finished_boots(champion: &str, role: Role) -> String {
    crate::build_config::rule_boots(champion)
        .unwrap_or_else(|| crate::smart_builds::boots_for(champion, role, &[]).into())
}

pub(crate) fn plan(
    role: Role,
    choice: Choice,
    raw: &[Option<String>],
    auto_boot: impl FnOnce() -> String,
) -> Plan {
    let mut plan = Plan {
        slots: vec![Slot::default(); crate::build_config::picker_slots()],
        unavailable: Vec::new(),
        duplicate_boots: Vec::new(),
        skipped: None,
    };
    let mut boot_slot = None;
    for (index, key) in raw.iter().enumerate().take(plan.slots.len()) {
        let Some(key) = key else { continue };
        if !Mode::Retribution.allows(key) {
            plan.unavailable.push(index);
            continue;
        }
        if role == Role::Jungle && crate::smart_builds::is_boots(key) {
            if boot_slot.is_some() {
                plan.duplicate_boots.push(index);
                continue;
            }
            boot_slot = Some(index);
        }
        plan.slots[index] = Slot { key: Some(key.clone()), original: Some(index) };
    }
    if role != Role::Jungle || choice.retribution == Retribution::None || plan.slots.is_empty() {
        return plan;
    }
    if let Some(index) = boot_slot {
        if plan.slots[index].key.as_deref() == Some("boots") {
            plan.slots[index].key = Some(auto_boot());
        }
        if choice.jungle_first {
            plan.slots[..=index].rotate_right(1);
        }
        return plan;
    }
    let empty = plan.slots.iter().position(|slot| slot.key.is_none());
    if !choice.jungle_first && empty.is_none() {
        return plan;
    }
    let boot = Slot { key: Some(auto_boot()), original: None };
    if choice.jungle_first {
        let index = empty.unwrap_or(plan.slots.len() - 1);
        plan.skipped = plan.slots.remove(index).original;
        plan.slots.insert(0, boot);
    } else if let Some(index) = empty {
        plan.slots[index] = boot;
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_pins_move_only_in_effective_plan_and_opt_out_preserves_order() {
        let raw: Vec<_> = ["blade_of_despair", "windtalker", "war_axe", "immortality", "wind_of_nature", "sea_halberd"]
            .into_iter().map(|key| Some(key.into())).collect();
        let with_force = Choice { jungle_first: true, ..Choice::default() };
        let plan_with_force = plan(Role::Jungle, with_force, &raw, || "warrior_boots".into());
        assert_eq!(plan_with_force.slots[0].key.as_deref(), Some("warrior_boots"));
        assert_eq!(plan_with_force.slots[1].original, Some(0));
        assert_eq!(plan_with_force.skipped, Some(5));
        let no_force = plan(Role::Jungle, Choice::default(), &raw, || panic!("no available slot"));
        assert!(no_force.skipped.is_none());
        assert_eq!(no_force.slots[0].key, raw[0]);
        let opted_out = Choice { retribution: Retribution::None, ..with_force };
        assert_eq!(plan(Role::Jungle, opted_out, &raw, || panic!("opted out")).slots[0].key, raw[0]);
    }

    #[test]
    fn preserves_pinned_boots_and_excludes_classic_and_duplicate_pairs() {
        let raw = ["mythical_beast_killer", "blade_of_despair", "swift_boots", "magic_shoes"]
            .map(|key| Some(key.to_owned()));
        let choice = Choice { jungle_first: true, ..Choice::default() };
        let result = plan(Role::Jungle, choice, &raw, || panic!("use the pin"));
        assert_eq!(result.slots[0].key.as_deref(), Some("swift_boots"));
        assert_eq!(result.slots[0].original, Some(2));
        assert_eq!(result.slots[2].original, Some(1));
        assert_eq!(result.unavailable, vec![0]);
        assert_eq!(result.duplicate_boots, vec![3]);
        let support = plan(Role::Support, choice, &raw[..2], || panic!("support does not get jungle boots"));
        assert!(support.slots[0].key.is_none());
        assert_eq!(support.slots[1].original, Some(1));
    }

    #[test]
    fn old_build_gear_keeps_its_classic_and_roam_choices() {
        let old: Choice = serde_json::from_str(r#"{"jungle":"star_shard","roam":"favor"}"#).unwrap();
        assert_eq!(old.jungle, crate::role_gear::Jungle::StarShard);
        assert_eq!(old.roam, crate::role_gear::Roam::Favor);
        assert_eq!(old.retribution, Retribution::Auto);
        assert_eq!(serde_json::from_value::<Choice>(serde_json::to_value(old).unwrap()).unwrap(), old);
    }
}
