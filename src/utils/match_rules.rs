//! Match opening rules. An unmodified 0.8.0 career can create its
//! server snapshot before the settings callback. Keep that snapshot and
//! the viewer on the same base rule and apply our budget on match start.
//! Older saves initialized at 250 gold already have the correct budget.

use std::sync::atomic::{AtomicBool, Ordering};

use mod_api_stable::{SettingTargetV1, SimOriginKindV1, StableServerCtx, StableSim};
use serde_json::Value;

// The game settings the mod changes, and its number for each: starting gold
// 250, where the base game gives 500.
pub(crate) const START_GOLD: usize = 250;
const RULES: &[(&str, i64)] = &[("start_gold", START_GOLD as i64)];

fn replay_roster(
    wallets: impl Iterator<Item = Option<(usize, usize, bool)>>,
) -> Option<Vec<usize>> {
    // Validate the whole opening state before changing a wallet. Leave custom
    // starts, missing players, already-corrected and resumed games alone.
    let ids = wallets.map(|entry| {
        let (id, gold, empty) = entry?;
        (gold == 500 && empty).then_some(id)
    }).collect::<Option<Vec<_>>>()?;
    let unique = ids.iter().enumerate().all(|(i, id)| !ids[..i].contains(id));
    (ids.len() == 10 && unique).then_some(ids)
}

/// On 0.8.0 the replay client creates its own wallets from the unmodified
/// settings. Restore the recorded career rule before the first shop visit.
pub(crate) fn replay_start(sim: &mut StableSim<'_>) {
    if sim.tick() != 0 || crate::multiplayer::active() {
        return;
    }
    let Some(origin) = sim.sim_origin() else { return };
    if SimOriginKindV1::from_code(origin.kind) != Some(SimOriginKindV1::ClientReplay)
        || !crate::shop_mode::correct_replay_wallet(
            crate::role_gear::simulation_seed(sim), origin.replay_id,
        )
    {
        return;
    }
    let Some(ids) = replay_roster((0..sim.player_count()).map(|i| {
        let p = sim.player_at(i)?;
        Some((p.id(), p.gold(), p.item_keys().is_empty()))
    })) else { return };
    for (i, &id) in ids.iter().enumerate() {
        if !sim.player_set_gold(id, START_GOLD) {
            for &previous in &ids[..i] {
                sim.player_set_gold(previous, 500);
            }
            crate::purchase_timeline::trace(|| format!("replay wallet reset rejected for player {id}"));
            return;
        }
    }
}

// Whether the server of the save now loaded has been given the rules.
static SYNCED: AtomicBool = AtomicBool::new(false);

// A new server: its settings have not been looked at.
pub(crate) fn server_started() {
    SYNCED.store(false, Ordering::Relaxed);
}

// Do not change the stock setting between snapshot creation and the
// viewer joining the set. The existing ten-wallet transaction below
// checks both original match origins. Multiplayer keeps the old path.
fn use_career_budget(name: &str, held: &Value, multiplayer: bool) -> bool {
    !multiplayer && name == "start_gold" && held.as_f64() == Some(500.)
}
pub(crate) fn sync_server(ctx: &mut StableServerCtx<'_>) {
    if SYNCED.load(Ordering::Relaxed) {
        return;
    }
    let mut read = 0;
    let mut report: Vec<String> = Vec::new();
    for &(name, wanted) in RULES {
        let held = ctx
            .setting_get_json(SettingTargetV1::GameSetting, name)
            .and_then(|json| serde_json::from_str::<Value>(&json).ok());
        // No such setting, or none to show yet.
        let Some(held) = held else {
            continue;
        };
        read += 1;
        if use_career_budget(name, &held, crate::multiplayer::active()) {
            report.push(format!("{name} kept at {held} until career match start"));
            continue;
        }
        let wanted = Value::from(wanted);
        if crate::item_stats::same_setting(&wanted, &held) {
            report.push(format!("{name} is {held} already"));
            continue;
        }
        let written = ctx.setting_set_json(SettingTargetV1::GameSetting, name, &wanted.to_string());
        report.push(format!("{name} {held} -> {wanted}, written={written}"));
    }
    // Nothing read: the server has no settings to show yet. The next tick
    // asks again.
    if read == 0 {
        return;
    }
    SYNCED.store(true, Ordering::Relaxed);
    crate::match_builds::log("server rules", || {
        format!("{read} of {} read; {}", RULES.len(), report.join("; "))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_career_keeps_both_simulations_on_one_baseline() {
        assert!(use_career_budget("start_gold", &Value::from(500), false));
        assert!(use_career_budget("start_gold", &Value::from(500.0), false));
        assert!(!use_career_budget("start_gold", &Value::from(250), false));
        assert!(!use_career_budget("start_gold", &Value::from(500), true));
        assert!(!use_career_budget("other", &Value::from(500), false));
    }

    #[test]
    fn pristine_replay_uses_the_same_opening_rule_as_the_server() {
        let ids = replay_roster((0..10).map(|i| Some((i, 500, true)))).unwrap();
        assert_eq!(ids, (0..10).collect::<Vec<_>>());
        assert_eq!(RULES[0], ("start_gold", START_GOLD as i64));
        assert_eq!(START_GOLD, 250);
    }

    #[test]
    fn custom_missing_and_already_started_rosters_are_untouched() {
        assert!(replay_roster((0..9).map(|i| Some((i, 500, true)))).is_none());
        assert!(replay_roster((0..10).map(|_| Some((1, 500, true)))).is_none());
        for other in [None, Some((2, 500, false)), Some((2, 250, true)), Some((2, 800, true))] {
            assert!(replay_roster((0..9).map(|i| Some((i + 10, 500, true))).chain([other])).is_none());
        }
    }
}

// New Game can snapshot the league settings before on_server_start writes
// start_gold. Correct the stock opening only, before the shop records it.
// Never touch a spectator, replay, exhibition, nonstandard roster or resume.
fn career_origin(kind: u32, match_id: u64) -> bool {
    match_id != u64::MAX && matches!(SimOriginKindV1::from_code(kind),
        Some(SimOriginKindV1::ServerPresim | SimOriginKindV1::ClientMatchView))
}

pub(crate) fn career_start(sim: &mut StableSim<'_>) {
    if sim.tick() != 0 || crate::multiplayer::active() || sim.player_count()!=10 { return; }
    let Some(o) = sim.sim_origin() else { return };
    if !career_origin(o.kind, o.match_id as u64)
        || !sim.player_at(0).is_some_and(|p| p.gold() == 500)
        || crate::build_config::is_test_match(crate::role_gear::simulation_seed(sim)) { return; }
    let Some(ids) = replay_roster((0..10).map(|i| {
        let p = sim.player_at(i)?;
        Some((p.id(), p.gold(), p.item_keys().is_empty()))
    })) else { return };
    for (index, &id) in ids.iter().enumerate() {
        if !sim.player_set_gold(id, START_GOLD) {
            for &prior in &ids[..index] { sim.player_set_gold(prior, 500); }
            crate::purchase_timeline::trace(|| format!("career opening rejected id={id}"));
            return;
        }
    }
    crate::purchase_timeline::trace(|| format!("career opening synchronized seed={} kind={} gold={START_GOLD}", sim.seed(), o.kind));
}

#[test]
fn career_opening_ignores_other_origins_and_unspecified_matches() {
    assert!(career_origin(1,0));
    assert!(career_origin(2,42));
    for other in [0,3,4,99] { assert!(!career_origin(other,0)); }
    assert!(!career_origin(1,u64::MAX));
}
