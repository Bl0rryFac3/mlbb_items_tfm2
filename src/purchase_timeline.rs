//! Receipts from committed shop transactions. Replay views read the recorded
//! set. They do not append transactions to it.
use mod_api_stable::{SimOriginKindV1, SimOriginV1, StableClient, StableServerCtx, StableSim};
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, VecDeque},
    sync::{
        atomic::{AtomicU64, AtomicUsize, Ordering},
        Arc, Mutex, OnceLock,
    },
};

const MAX_CONTEXTS: usize = 12;
const MAX_COMPLETED: usize = 96;
const MAX_PURCHASES: usize = 512;
const KEY_PREFIX: &str = "mlbb_purchase_timeline_v1_";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Purchase {
    pub tick: u32,
    pub athlete: u64,
    pub side: u8,
    pub lane: u8,
    pub champion: String,
    pub item: String,
    pub gold: u32,
    pub upgrade: bool,
    pub field: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sale: Option<crate::swaps::Sale>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Timeline {
    pub seed: u64,
    pub replay: Option<u64>,
    pub serial: Option<(u64, u64)>,
    pub purchases: Vec<Purchase>,
}

#[derive(Default)]
struct Set {
    tick: u32,
    origin: Option<SimOriginV1>,
    events: Vec<Purchase>,
    finished: bool,
}

thread_local! {
    static RUNNING: RefCell<HashMap<u64, Set>> = RefCell::new(HashMap::new());
}

#[derive(Default)]
struct Results {
    complete: HashMap<u64, Arc<Timeline>>,
    order: VecDeque<u64>,
    viewed: HashSet<u64>,
    save: VecDeque<Arc<Timeline>>,
}

// A server simulation may finish first. The final live view supplies the
// inventories and clock on Match Result. Replace its fallback as a whole,
// never append the same set twice. Replays are excluded by live_origin.
impl Results {
    fn accept(&mut self, timeline: Arc<Timeline>, viewed: bool, authoritative: bool) -> bool {
        let seed = timeline.seed;
        if self.complete.contains_key(&seed) {
            if !viewed || self.viewed.contains(&seed) {
                return false;
            }
            self.save.retain(|pending| pending.seed != seed);
        } else {
            self.order.push_back(seed);
        }
        if viewed {
            self.viewed.insert(seed);
        }
        self.complete.insert(seed, Arc::clone(&timeline));
        if authoritative || viewed && timeline.serial.is_some() {
            self.save.push_back(timeline);
        }
        if self.order.len() > MAX_COMPLETED {
            if let Some(old) = self.order.pop_front() {
                self.complete.remove(&old);
                self.viewed.remove(&old);
            }
        }
        true
    }
}

static RESULT_VERSION: AtomicU64 = AtomicU64::new(0);
pub(crate) fn version() -> u64 { RESULT_VERSION.load(Ordering::Acquire) }
static RESULTS: Mutex<Option<Results>> = Mutex::new(None);
static VIEWED_SEED: AtomicU64 = AtomicU64::new(0);
static REPLAY_SEED: AtomicU64 = AtomicU64::new(0);

pub(crate) fn trace(message: impl FnOnce() -> String) {
    static DIAGNOSTICS: OnceLock<bool> = OnceLock::new();
    static LINES: AtomicUsize = AtomicUsize::new(0);
    if !*DIAGNOSTICS.get_or_init(|| std::env::var_os("MLBB_PURCHASE_TRACE").is_some())
        || LINES.fetch_add(1, Ordering::Relaxed) >= 3500
    {
        return;
    }
    use std::io::Write;
    if let Ok(mut out) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("mlbb-shop-diagnostics.log")
    {
        let _ = writeln!(out, "{}", message());
    }
}

fn key(seed: u64) -> String {
    format!("{KEY_PREFIX}{seed}")
}

pub(crate) fn seed_from_key(name: &str) -> Option<u64> {
    let seed = name.strip_prefix(KEY_PREFIX)?.parse::<u64>().ok()?;
    (seed != 0 && name == key(seed)).then_some(seed)
}

pub(crate) fn live_origin(origin: Option<SimOriginV1>) -> bool {
    !origin.is_some_and(|o| SimOriginKindV1::from_code(o.kind) == Some(SimOriginKindV1::ClientReplay))
}

fn mark_viewed(seed: u64, origin: Option<SimOriginV1>) {
    if seed == 0 {
        return;
    }
    let kind = origin.and_then(|origin| SimOriginKindV1::from_code(origin.kind));
    match kind {
        Some(SimOriginKindV1::ClientReplay) => {
            VIEWED_SEED.store(seed, Ordering::Release);
            REPLAY_SEED.store(seed, Ordering::Release);
        }
        Some(SimOriginKindV1::ClientMatchView | SimOriginKindV1::ClientSpectate) => {
            REPLAY_SEED.store(0, Ordering::Release);
            VIEWED_SEED.store(seed, Ordering::Release);
        }
        _ => {}
    }
}

pub(crate) fn viewed_seed() -> Option<u64> {
    let seed = VIEWED_SEED.load(Ordering::Acquire);
    (seed != 0).then_some(seed)
}

pub(crate) fn replay_seed() -> Option<u64> {
    let seed = REPLAY_SEED.load(Ordering::Acquire);
    (seed != 0 && viewed_seed() == Some(seed)).then_some(seed)
}

pub(crate) fn start(sim: &StableSim<'_>) {
    let seed = crate::role_gear::simulation_seed(sim);
    let origin = sim.sim_origin();
    mark_viewed(seed, origin);
    trace(|| format!("start seed={seed} time={} origin={origin:?}", sim.tick()));
    if seed != 0 && !live_origin(origin) {
        RUNNING.with(|slot| {
            slot.borrow_mut().remove(&seed);
        });
    }
    if seed == 0 || !live_origin(origin) {
        return;
    }
    RUNNING.with(|slot| {
        let mut sets = slot.borrow_mut();
        if sets.len() >= MAX_CONTEXTS && !sets.contains_key(&seed) {
            if let Some(old) = sets.iter().find_map(|(&id, set)| set.finished.then_some(id)) {
                sets.remove(&old);
            } else {
                sets.clear();
            }
        }
        sets.insert(
            seed,
            Set {
                origin,
                ..Set::default()
            },
        );
    });
}

pub(crate) fn local_tick(seed: u64) -> Option<u32> {
    RUNNING
        .try_with(|slot| {
            let sets = slot.try_borrow().ok()?;
            let set = sets.get(&seed)?;
            (!set.finished).then_some(set.tick)
        })
        .ok()
        .flatten()
}

pub(crate) fn record(seed: u64, mut purchase: Purchase) {
    let _ = RUNNING.try_with(|slot| {
        if let Ok(mut sets) = slot.try_borrow_mut() {
            if let Some(set) = sets
                .get_mut(&seed)
                .filter(|s| !s.finished && s.events.len() < MAX_PURCHASES)
            {
                purchase.tick = set.tick;
                set.events.push(purchase);
            }
        }
    });
}

fn id(n: u64) -> Option<u64> {
    (n != SimOriginV1::NONE).then_some(n)
}

pub(crate) fn tick(sim: &StableSim<'_>) {
    let seed = crate::role_gear::simulation_seed(sim);
    if seed == 0 {
        return;
    }
    let tick = sim.tick() as u32;
    if tick <= 1 {
        mark_viewed(seed, sim.sim_origin());
        if live_origin(sim.sim_origin()) && RUNNING.with(|slot| !slot.borrow().contains_key(&seed)) {
            crate::shop_mode::begin(sim);
            start(sim);
        }
    }
    let finished = sim.is_end();
    let result = RUNNING.with(|slot| {
        let mut sets = slot.borrow_mut();
        let set = sets.get_mut(&seed)?;
        if set.finished {
            return None;
        }
        set.tick = tick;
        if !finished {
            return None;
        }
        set.finished = true;
        trace(|| {
            format!(
                "finish seed={seed} time={tick} events={} origin={:?}",
                set.events.len(),
                sim.sim_origin()
            )
        });
        if set.events.is_empty() || !live_origin(sim.sim_origin()) {
            set.events.clear();
            return None;
        }
        let origin = sim.sim_origin().or(set.origin).unwrap_or_default();
        let authoritative = origin.match_id != SimOriginV1::NONE
            && SimOriginKindV1::from_code(origin.kind) == Some(SimOriginKindV1::ServerPresim);
        let timeline = Timeline {
            seed,
            replay: id(origin.replay_id),
            serial: id(origin.match_id).zip(id(origin.set_index)),
            purchases: std::mem::take(&mut set.events),
        };
        let viewed = SimOriginKindV1::from_code(origin.kind) == Some(SimOriginKindV1::ClientMatchView);
        Some((timeline, authoritative, viewed))
    });
    let Some((timeline, authoritative, viewed)) = result else {
        return;
    };
    let Ok(mut guard) = RESULTS.lock() else { return };
    let results = guard.get_or_insert_with(Results::default);
    let timeline = Arc::new(timeline);
    if !results.accept(Arc::clone(&timeline), viewed, authoritative) {
        return;
    }
    RESULT_VERSION.fetch_add(1, Ordering::Release);
    if std::env::var_os("MLBB_PURCHASE_TRACE").is_some() {
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("mlbb-purchases.jsonl")
        {
            let _ = writeln!(
                file,
                "{}",
                serde_json::to_string(timeline.as_ref()).unwrap_or_default()
            );
        }
    }
}

// RC9 did not record wallets. A complete first wave followed by a
// second debit above the 250 G budget before the first income tick
// rules out a normal opening. Never enqueue or apply these purchases.
fn legacy_stock_start(timeline: &Timeline, seed: u64) -> bool {
    if seed == 0 || timeline.seed != seed {
        return false;
    }
    let mut spent = [0u32; 10];
    let mut first = [None; 10];
    let mut second = [false; 10];
    for p in timeline.purchases.iter().take_while(|p| p.tick <= 1) {
        if p.side >= 2 || p.lane >= 5 || p.gold == 0 || p.sale.is_some() {
            return false;
        }
        let seat = p.side as usize * 5 + p.lane as usize;
        if p.tick == 0 {
            if p.upgrade || first[seat].replace(p.athlete).is_some() {
                return false;
            }
        } else if first[seat] != Some(p.athlete) || second[seat] {
            return false;
        } else {
            second[seat] = true;
        }
        spent[seat] = spent[seat].saturating_add(p.gold);
        if spent[seat] > 500 {
            return false;
        }
    }
    first.iter().all(Option::is_some)
        && spent.iter().any(|&gold| gold > crate::utils::match_rules::START_GOLD as u32)
}

pub(crate) fn legacy_opening(ctx: &StableServerCtx<'_>, seed: u64) -> Option<usize> {
    let data = ctx.save_get_bytes(&key(seed))?;
    let timeline = serde_json::from_slice::<Timeline>(&data).ok()?;
    legacy_stock_start(&timeline, seed).then_some(500)
}

pub(crate) fn saved_result(ctx: &StableClient<'_>, seed: u64) -> Option<Arc<Timeline>> {
    let data = ctx.save_get_bytes(&key(seed))?;
    let saved = serde_json::from_slice::<Timeline>(&data).ok()?;
    (saved.seed == seed).then(|| Arc::new(saved))
}

pub(crate) fn for_result(ctx: &StableClient<'_>, seed: u64) -> Option<Arc<Timeline>> {
    if let Some(live) = RESULTS.lock().ok().and_then(|mut lock| {
        let results = lock.as_mut()?;
        if !results.viewed.contains(&seed) {
            return None;
        }
        let live = results.complete.get(&seed)?.clone();
        if live.serial.is_none() && !results.save.iter().any(|p| p.seed == seed) {
            results.save.push_back(live.clone());
        }
        Some(live)
    }) {
        return Some(live);
    }
    if let Some(saved) = saved_result(ctx, seed) {
        return Some(saved);
    }
    let mut lock = RESULTS.lock().ok()?;
    let results = lock.as_mut()?;
    let timeline = results.complete.get(&seed)?.clone();
    if !results.save.iter().any(|pending| pending.seed == seed) {
        results.save.push_back(Arc::clone(&timeline));
    }
    trace(|| format!("view seed={seed} purchases={}", timeline.purchases.len()));
    Some(timeline)
}

pub(crate) fn server_started(_: &StableServerCtx<'_>) {
    RESULT_VERSION.fetch_add(1, Ordering::Release);
    REPLAY_SEED.store(0, Ordering::Release);
    VIEWED_SEED.store(0, Ordering::Release);
    if let Ok(mut lock) = RESULTS.lock() {
        *lock = None;
    }
    RUNNING.with(|slot| slot.borrow_mut().clear());
}

pub(crate) fn sync_client(ctx: &mut StableClient<'_>) {
    // The career file takes its mod snapshot from the client namespace.
    if !ctx.save_can_write() || !crate::item_stats::save_ready(ctx) {
        return;
    }
    let pending = RESULTS.lock().ok().and_then(|lock| {
        let results = lock.as_ref()?;
        let entry = results.save.front()?.clone();
        Some((entry.clone(), results.viewed.contains(&entry.seed)))
    });
    let Some((timeline, viewed)) = pending else { return };
    let save_key = key(timeline.seed);
    let done = (!viewed && ctx.save_contains_key(&save_key))
        || serde_json::to_vec(timeline.as_ref()).is_ok_and(|bytes| ctx.save_set_bytes(&save_key, &bytes));
    if done {
        if let Ok(mut lock) = RESULTS.lock() {
            if let Some(results) = lock.as_mut() {
                if results
                    .save
                    .front()
                    .is_some_and(|front| Arc::ptr_eq(front, &timeline))
                {
                    results.save.pop_front();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(id: u64) -> Arc<Timeline> {
        Arc::new(Timeline {
            seed: 42,
            serial: Some((9, 0)),
            replay: Some(id),
            purchases: Vec::new(),
        })
    }

    #[test]
    fn legacy_opening_requires_a_matching_complete_and_plausible_record() {
        let mut t = (*sample(1)).clone();
        for i in 0..10 {
            t.purchases.push(Purchase {
                tick: 0, athlete: i, side: (i / 5) as u8, lane: (i % 5) as u8,
                champion: "fighter".into(), item: "leather_jerkin".into(),
                gold: 70, upgrade: false, field: false, sale: None,
            });
        }
        assert!(!legacy_stock_start(&t, 42));
        let mut next = t.purchases[0].clone();
        next.tick = 1;
        next.gold = 200;
        next.item = "steel_legplates".into();
        next.upgrade = true;
        t.purchases.push(next);
        assert!(legacy_stock_start(&t, 42));
        assert!(!legacy_stock_start(&t, 43));
        t.purchases[10].tick = 2530;
        assert!(!legacy_stock_start(&t, 42));
        t.purchases[10].tick = 1;
        t.purchases[10].gold = 180;
        assert!(!legacy_stock_start(&t, 42));
        t.purchases[10].gold = u32::MAX;
        assert!(!legacy_stock_start(&t, 42));
        t.purchases[10].gold = 200;
        t.purchases.remove(1);
        assert!(!legacy_stock_start(&t, 42));
    }

    #[test]
    fn final_view_supersedes_presim_once_in_either_order() {
        for first_view in [true, false] {
            let mut results = Results::default();
            if !first_view {
                assert!(results.accept(sample(1), false, true));
            }
            assert!(results.accept(sample(2), true, false));
            assert!(!results.accept(sample(3), false, true));
            assert!(!results.accept(sample(4), true, false));
            assert_eq!(results.order.len(), 1);
            assert_eq!(results.complete[&42].replay, Some(2));
            assert_eq!(results.save.len(), 1);
            assert_eq!(results.save[0].replay, Some(2));
        }
    }
}
