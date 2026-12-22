//! Receipts for measured item effects. Writes only to the local match timeline.
//! No events, timestamps, combat mutations or cross-thread global counter.
use mod_api_stable::StableSim;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialOrd, PartialEq, Serialize, Deserialize)]
pub(crate) enum Metric {
    Recovery,
    Stasis,
    WindChant,
    Shield,
    AllyShield,
    Execute,
    Defense,
    MagicBlocked,
    HpLost,
    Reflection,
    AntiHeal,
    Shred,
    Crit,
    Despair,
    BonusHit,
    Freeze,
    QueensWings,
    ThunderStrike,
    ExtraAttack,
}
impl Metric {
    pub fn label(self) -> &'static str {
        use Metric::*;
        match self {
            Recovery => "Successful revivals",
            Stasis => "Stasis activations",
            WindChant => "Wind Chant activations",
            Shield => "Lifeline shields granted",
            AllyShield => "Ally shields granted",
            Execute => "Confirmed executions",
            Defense => "Permanent defense gained",
            MagicBlocked => "Magic damage reduced",
            HpLost => "Direct HP damage",
            Reflection => "Reflections triggered",
            AntiHeal => "Anti-heal hits on champions",
            Shred => "Peak magic defense reduction",
            Crit => "Critical attacks boosted",
            Despair => "Hits boosted below half HP",
            BonusHit => "Bonus hits triggered",
            Freeze => "Champion slows triggered",
            QueensWings => "Defensive activations",
            ThunderStrike => "Empowered attacks",
            ExtraAttack => "Triple-hit attacks",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Row {
    pub side: u8,
    pub champion: String,
    pub item: String,
    pub metric: Metric,
    pub value: u64,
}
#[derive(Default)]
pub(crate) struct Book {
    seats: BTreeMap<usize, (u8, u8)>,
    values: BTreeMap<(u8, u8, &'static str, bool, Metric), u64>,
}
impl Book {
    // Attribute each effect to its seat while it happens. A later respawn
    // or reused entity ID must never reassign earlier results.
    pub fn bind(&mut self, unit: usize, seat: (u8, u8)) {
        self.seats.retain(|_, owner| *owner != seat);
        self.seats.insert(unit, seat);
    }
    pub fn roster(&mut self, sim: &StableSim<'_>) {
        for p in (0..sim.player_count()).filter_map(|i| sim.player_at(i)) {
            if let (Some(unit), Some(lane)) = (p.champion(), p.lane()) {
                self.bind(unit.id(), (p.team() as u8, lane.code() as u8));
            }
        }
    }
    pub fn seat(&self, unit: usize) -> Option<(u8, u8)> {
        self.seats.get(&unit).copied()
    }
    pub fn add(
        &mut self,
        unit: usize,
        key: &'static str,
        myth: bool,
        metric: Metric,
        value: usize,
    ) {
        if value == 0 {
            return;
        }
        let Some(&(side, lane)) = self.seats.get(&unit) else {
            return;
        };
        let slot = (side, lane, key, myth, metric);
        if self.values.len() >= 256 && !self.values.contains_key(&slot) {
            return;
        }
        let total = self.values.entry(slot).or_default();
        *total = if metric == Metric::Shred {
            (*total).max(value as u64)
        } else {
            total.saturating_add(value as u64)
        };
    }
    pub fn settle(self, receipts: &[crate::purchase_timeline::Purchase]) -> Vec<Row> {
        let mut grouped: BTreeMap<(u8, u8, &str, Metric), Row> = BTreeMap::new();
        for ((side, lane, key, myth, metric), value) in self.values {
            let item = if myth {
                format!("mythical_{key}")
            } else {
                key.into()
            };
            // No attribution without a receipt for that exact item and seat.
            let Some(owner) = receipts
                .iter()
                .find(|p| p.side == side && p.lane == lane && p.item == item)
            else {
                continue;
            };
            let row = grouped
                .entry((side, lane, key, metric))
                .or_insert_with(|| Row {
                    side,
                    champion: owner.champion.clone(),
                    item: item.clone(),
                    metric,
                    value: 0,
                });
            if myth {
                row.item = item;
            }
            row.value = if metric == Metric::Shred {
                row.value.max(value)
            } else {
                row.value.saturating_add(value)
            };
        }
        // Prefer measured HP loss. A triggered-hit count is the fallback
        // for absorbed hits or hosts that do not expose the immediate change.
        let mut rows: Vec<_> = grouped
            .iter()
            .filter_map(|(&(side, lane, key, metric), row)| {
                if matches!(metric, Metric::Reflection | Metric::BonusHit)
                    && grouped.contains_key(&(side, lane, key, Metric::HpLost))
                {
                    return None;
                }
                Some(row.clone())
            })
            .collect();
        rows.sort_by(|a, b| (a.side, &a.champion, &a.item).cmp(&(b.side, &b.champion, &b.item)));
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::purchase_timeline::Purchase;
    fn receipt(side: u8, key: &str) -> Purchase {
        Purchase {
            tick: 0,
            side,
            lane: 2,
            athlete: 7,
            champion: "mage".into(),
            item: key.into(),
            gold: 80,
            upgrade: false,
            field: false,
            sale: None,
        }
    }
    #[test]
    fn separates_teams_and_upgrades_and_uses_peak_not_sum() {
        let mut b = Book::default();
        b.seats.insert(3, (1, 2));
        b.seats.insert(2, (0, 2));
        for v in [3, 9, 5] {
            b.add(2, "genius_wand", false, Metric::Shred, v);
        }
        b.add(3, "genius_wand", true, Metric::Shred, 11);
        b.add(2, "genius_wand", true, Metric::Shred, 25);
        b.add(4, "genius_wand", true, Metric::Shred, 27);
        let rows = b.settle(&[
            receipt(0, "genius_wand"),
            receipt(1, "mythical_genius_wand"),
        ]);
        assert_eq!(
            rows.iter().map(|r| (r.side, r.value)).collect::<Vec<_>>(),
            [(0, 9), (1, 11)]
        );
    }
    #[test]
    fn merge_upgrades_and_prefer_measured_damage() {
        let mut b = Book::default();
        b.seats.insert(1, (0, 2));
        b.add(1, "blade_armor", false, Metric::Reflection, 1);
        b.add(1, "blade_armor", false, Metric::HpLost, 20);
        b.add(1, "blade_armor", true, Metric::HpLost, 25);
        let r = b.settle(&[
            receipt(0, "blade_armor"),
            receipt(0, "mythical_blade_armor"),
        ]);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].value, 45);
        assert_eq!(r[0].metric, Metric::HpLost);
    }
    #[test]
    fn keeps_every_life_and_rejects_an_obsolete_body() {
        let mut book = Book::default();
        for id in [42, 105, 231] {
            book.bind(id, (0, 2));
            book.add(id, "cursed_helmet", false, Metric::BonusHit, 7);
        }
        book.add(42, "cursed_helmet", false, Metric::BonusHit, 100);
        book.bind(42, (1, 2));
        book.add(42, "cursed_helmet", false, Metric::BonusHit, 8);
        let r = book.settle(&[receipt(0, "cursed_helmet"), receipt(1, "cursed_helmet")]);
        assert_eq!(
            r.iter().map(|v| (v.side, v.value)).collect::<Vec<_>>(),
            [(0, 21), (1, 8)]
        );
    }
    #[test]
    fn events_aggregate_without_zero_rows() {
        let mut b = Book::default();
        b.seats.insert(1, (0, 2));
        for v in [20, 0, 5] {
            b.add(1, "valkyries_shield", false, Metric::MagicBlocked, v);
        }
        let r = b.settle(&[receipt(0, "valkyries_shield")]);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].value, 25);
    }
}
