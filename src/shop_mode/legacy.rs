//! In-memory evidence for old default-policy saves. A mod receipt by
//! itself cannot distinguish a stock opening from a modded one.
use super::{Mode, REVISIONS, SETS, SET_LIMIT};
use crate::purchase_timeline::{self, Timeline};
use crate::utils::match_rules::START_GOLD;
use mod_api_stable::{RecordKindV1, SettingTargetV1, StableClient};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Deserialize)]
struct Player {
    id: usize,
    athlete_id: u64,
    champion: String,
}

#[derive(Deserialize)]
struct Record {
    id: u64,
    seed: u64,
    is_brief: bool,
    game_tick: u32,
    blue_team: [Player; 5],
    red_team: [Player; 5],
}

impl Record {
    // v1.10 issued one opening component per player. With 500 G the
    // affordable follow-up upgrades happened on tick 1. Require evidence
    // from all ten seats before inferring a lower wallet. This is a
    // heuristic, never a recorded balance or a new save entry.
    fn supports_lower_start(&self, id: u64, t: &Timeline) -> bool {
        if self.id != id || self.is_brief || self.seed == 0 || self.seed != t.seed
            || t.serial.is_some() || t.replay.is_some() || !(20..=512).contains(&t.purchases.len())
        {
            return false;
        }
        let mut athletes = HashSet::new();
        let mut roster = [None; 10];
        for (index, p) in self.blue_team.iter().chain(&self.red_team).enumerate() {
            if p.id / 5 != index / 5 || !athletes.insert(p.athlete_id)
                || roster[p.id].replace(p).is_some()
            {
                return false;
            }
        }
        let mut spent = [0u32; 10];
        let mut upgraded = [false; 10];
        let mut last = 0;
        for p in &t.purchases {
            if p.side > 1 || p.lane > 4 || p.athlete == u64::MAX || p.champion.is_empty()
                || p.item.is_empty() || p.gold == 0 || p.tick < last || p.tick > self.game_tick
                || p.tick == 1 || p.field || p.sale.is_some()
            {
                return false;
            }
            last = p.tick;
            let slot = usize::from(p.side) * 5 + usize::from(p.lane);
            let Some(player) = roster[slot] else { return false };
            if p.athlete != player.athlete_id || p.champion != player.champion {
                return false;
            }
            if p.tick == 0 {
                if p.upgrade || spent[slot] != 0 || p.gold > START_GOLD as u32 {
                    return false;
                }
                spent[slot] = p.gold;
            } else if !upgraded[slot] {
                let cost = spent[slot].saturating_add(p.gold);
                if spent[slot] == 0 || !p.upgrade || cost <= START_GOLD as u32 || cost > 500 {
                    return false;
                }
                upgraded[slot] = true;
            }
        }
        upgraded.into_iter().all(|seen| seen)
    }
}

static PENDING: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct Scan {
    candidates: HashSet<u64>,
    ids: Option<Vec<usize>>,
}

#[derive(Default)]
pub(super) struct Index {
    scan: Scan,
    eligible: HashMap<u64, u64>,
}

impl Index {
    pub(super) fn prepare(&mut self, keys: Vec<String>, known: &HashMap<u64, Mode>, explicit: &HashSet<u64>) {
        self.scan.candidates = keys.iter()
            .filter_map(|key| purchase_timeline::seed_from_key(key))
            .filter(|seed| !known.contains_key(seed) && !explicit.contains(seed))
            .take(SET_LIMIT)
            .collect();
    }

    pub(super) fn publish(&self) {
        PENDING.store(!self.scan.candidates.is_empty(), Ordering::Release);
    }

    pub(super) fn matches(&self, seed: u64, id: u64) -> bool {
        id != u64::MAX && self.eligible.get(&seed) == Some(&id)
    }
}

impl Scan {
    fn batch(&mut self, ctx: &StableClient<'_>) -> Vec<(u64, u64)> {
        let ids = self.ids.get_or_insert_with(|| {
            let mut ids = ctx.record_ids(RecordKindV1::MatchReplay);
            ids.sort_unstable();
            ids.into_iter().rev().take(SET_LIMIT).collect()
        });
        let mut found = Vec::new();
        for id in ids.drain(..ids.len().min(8)) {
            if self.candidates.is_empty() {
                break;
            }
            let Some(data) = ctx.record_get_json(RecordKindV1::MatchReplay, id, "") else { continue };
            let Ok(record) = serde_json::from_str::<Record>(&data) else { continue };
            let seed = record.seed;
            if !self.candidates.contains(&seed) || !ctx.setting_get_json(SettingTargetV1::GameSetting, "start_gold")
                .is_some_and(|s| s.parse::<usize>() == Ok(START_GOLD))
            {
                continue;
            }
            if purchase_timeline::saved_result(ctx, seed)
                .is_some_and(|t| record.supports_lower_start(id as u64, &t))
            {
                self.candidates.remove(&seed);
                found.push((seed, id as u64));
                purchase_timeline::trace(|| format!("legacy opening evidence seed={seed} replay={id}"));
            }
        }
        if ids.is_empty() {
            self.candidates.clear();
        }
        found
    }
}

// One batch per client update. Never hold the history mutex across SDK
// callbacks or let a pending read cross a career change.
pub(super) fn pump(ctx: &StableClient<'_>) {
    if !PENDING.load(Ordering::Acquire) || crate::multiplayer::active() {
        return;
    }
    let (epoch, mut scan) = {
        let Ok(mut guard) = SETS.lock() else { return };
        let Some(h) = guard.as_mut() else { return };
        if !PENDING.swap(false, Ordering::AcqRel) {
            return;
        }
        (REVISIONS.load(Ordering::Acquire), std::mem::take(&mut h.legacy.scan))
    };
    let found = scan.batch(ctx);
    let Ok(mut guard) = SETS.lock() else { return };
    if REVISIONS.load(Ordering::Acquire) == epoch {
        if let Some(h) = guard.as_mut() {
            h.legacy.eligible.extend(found);
            h.legacy.scan = scan;
            h.legacy.publish();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::purchase_timeline::Purchase;
    use crate::shop_mode::{SetModes, Swaps};

    fn sample() -> (Record, Timeline) {
        let player = |id| Player { id, athlete_id: id as u64 + 100, champion: format!("c{id}") };
        let r = Record {
            id: 3, seed: u64::MAX - 5, is_brief: false, game_tick: 10_000,
            blue_team: std::array::from_fn(|i| player(4-i)),
            red_team: std::array::from_fn(|i| player(9-i)),
        };
        let purchases = (0..20).map(|i| {
            let seat = i % 10;
            Purchase {
                tick: if i < 10 { 0 } else { 2000 },
                athlete: seat + 100, side: (seat/5) as u8, lane: (seat%5) as u8,
                champion: format!("c{seat}"), item: format!("item{i}"),
                gold: if i < 10 { 100 } else { 190 }, upgrade: i >= 10,
                field: false, sale: None,
            }
        }).collect();
        let t = Timeline { seed: r.seed, serial: None, replay: None, purchases, impact:Vec::new() };
        (r,t)
    }

    #[test]
    fn unordered_teams_with_full_width_seed_and_ten_delayed_upgrades() {
        let (r,t) = sample();
        assert!(r.supports_lower_start(3, &t));
        assert!(!r.supports_lower_start(4, &t));
        assert_eq!(purchase_timeline::seed_from_key(&format!("mlbb_purchase_timeline_v1_{}", r.seed)), Some(r.seed));
        for key in ["mlbb_purchase_timeline_v1_0", "mlbb_purchase_timeline_v1_01", "mlbb_purchase_timeline_v1_2x", "wrong_1"] {
            assert_eq!(purchase_timeline::seed_from_key(key), None);
        }
    }

    #[test]
    fn ambiguous_economy_or_incomplete_wave_is_not_evidence() {
        let (r, t) = sample();
        let mutations: &[fn(&mut Timeline)] = &[
            |t| t.purchases.truncate(19),
            |t| t.purchases[10].tick = 1,
            |t| t.purchases[8].gold = 251,
            |t| t.purchases[10].gold = 150,
            |t| t.purchases[11].gold = 401,
            |t| t.purchases[11].gold = u32::MAX,
            |t| t.purchases[12].field = true,
            |t| t.purchases[11].tick = 42,
            |t| t.purchases[19].tick = 10_001,
            |t| t.purchases[11].upgrade = false,
            |t| t.purchases[0].upgrade = true,
            |t| t.purchases[0].gold = 0,
            |t| t.purchases[9] = t.purchases[0].clone(),
            |t| t.purchases[14].athlete += 1,
            |t| t.purchases[12].champion.push('x'),
            |t| t.purchases[13].lane = 5,
            |t| t.purchases[11].side = 2,
            |t| t.seed -= 1,
            |t| t.serial = Some((1, 2)),
            |t| t.replay = Some(3),
        ];
        for (i, change) in mutations.iter().enumerate() {
            let mut other = t.clone();
            change(&mut other);
            assert!(!r.supports_lower_start(3, &other), "mutation {i}");
        }
    }

    #[test]
    fn malformed_and_brief_records_fail_closed() {
        let (mut r,t) = sample();
        r.is_brief = true;
        assert!(!r.supports_lower_start(3, &t));
        r.is_brief = false;
        r.red_team[0].id = usize::MAX;
        assert!(!r.supports_lower_start(3, &t));
        r.red_team[0].id = 9;
        r.blue_team[0].athlete_id = r.blue_team[1].athlete_id;
        assert!(!r.supports_lower_start(3, &t));
    }

    #[test]
    fn candidates_exclude_known_sets_and_orphaned_explicit_openings() {
        let mut index = Index::default();
        let keys = (1..=5).map(|id| format!("mlbb_purchase_timeline_v1_{id}")).collect();
        index.prepare(keys, &HashMap::from([(1,Mode::Fountain),(2,Mode::Anywhere)]), &HashSet::from([4,5]));
        assert_eq!(index.scan.candidates, HashSet::from([3]));
    }

    #[test]
    fn legacy_match_is_ephemeral_and_never_overrides_observed_gold() {
        let mut a = SetModes::default();
        a.legacy.eligible.insert(99, 7);
        assert!(a.restore_wallet(99, 7));
        assert!(!a.restore_wallet(99, 8));
        assert!(!a.restore_wallet(98, 7));
        assert_eq!(a.revision, 0);
        assert!(a.modes.is_empty() && a.order.is_empty() && a.opening.is_empty());
        assert!(!SetModes::default().restore_wallet(99, 7));
        a.insert(99, Mode::Fountain, Swaps::Off);
        a.note_opening(99, 500);
        assert!(!a.restore_wallet(99, 7));
    }
}
