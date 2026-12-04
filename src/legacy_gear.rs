//! Rules for the restored equipment that are shared across an upgrade or role.
use mod_api_stable::LaneV1;

pub(crate) const SOUL_LINE: &str = "soul_steal";

pub(crate) fn is_soul_item(key: &str) -> bool {
    matches!(crate::build_config::base_slug(key), "spirit_wheel" | "soul_scroll")
}

pub(crate) fn convert_souls(
    earned: usize,
    waiting: usize,
    gained: usize,
    threshold: usize,
    bonus: usize,
    cap: usize,
) -> (usize, usize) {
    if earned >= cap || bonus == 0 {
        return (earned, 0);
    }
    let threshold = threshold.max(1);
    let total = waiting.saturating_add(gained);
    let next = earned.saturating_add((total / threshold).saturating_mul(bonus)).min(cap);
    (next, if next < cap { total % threshold } else { 0 })
}

pub(crate) fn assist_gold(
    keys: &[String],
    lane: Option<LaneV1>,
    role_income: bool,
    assists: usize,
    paid: usize,
) -> (usize, Option<&'static str>) {
    const CAP: usize = 48;
    if role_income || assists == 0 || paid >= CAP {
        return (0, None);
    }
    let wizard = keys.iter().any(|key| key == "wizard_boots")
        .then(|| ("wizard_boots", crate::passive_tuning::value("wizard_boots", "assist_gold", 6.) as usize));
    let mask = (lane == Some(LaneV1::Support))
        .then(|| crate::mlbb::rules::selected(keys, "legacy_roam"))
        .flatten()
        .map(|key| {
            let name = if key == "iron_mask" { "iron_mask" } else { "courage_bulwark" };
            (name, crate::passive_tuning::value(name, "assist_gold", 4.) as usize)
        });
    wizard.into_iter().chain(mask)
        .max_by_key(|(_, rate)| *rate)
        .map_or((0, None), |(key, rate)| (rate.saturating_mul(assists).min(CAP - paid), Some(key)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soul_progress_converts_uses_remainder_and_stops_at_the_cap() {
        assert_eq!(convert_souls(0, 13, 5, 15, 6, 18), (6, 3));
        assert_eq!(convert_souls(6, 3, 42, 15, 6, 18), (18, 0));
        assert_eq!(convert_souls(18, 0, 5, 15, 6, 12), (18, 0));
    }

    #[test]
    fn assist_gold_uses_one_rate_and_one_budget_across_the_equipment() {
        let both = ["wizard_boots".to_owned(), "iron_mask".to_owned(), "courage_bulwark".to_owned()];
        assert_eq!(assist_gold(&both, Some(LaneV1::Support), false, 2, 4), (12, Some("wizard_boots")));
        assert_eq!(assist_gold(&both, Some(LaneV1::Support), true, 2, 4), (0, None));
        assert_eq!(assist_gold(&both[1..], Some(LaneV1::Support), false, 2, 45), (3, Some("courage_bulwark")));
        assert_eq!(assist_gold(&both[1..], Some(LaneV1::Mid), false, 2, 4), (0, None));
    }
}
