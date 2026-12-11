//! Receipts from committed shop transactions. Replay views read the recorded
//! set. They do not append transactions to it.
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex, OnceLock, atomic::{AtomicU64, AtomicUsize, Ordering}},
};
use mod_api_stable::{SimOriginKindV1, SimOriginV1, StableClient, StableServerCtx, StableSim};
use serde::{Deserialize, Serialize};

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
    save: VecDeque<Arc<Timeline>>,
}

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
    if let Ok(mut out) = std::fs::OpenOptions::new().create(true).append(true).open("mlbb-shop-diagnostics.log") {
        let _ = writeln!(out, "{}", message());
    }
}

fn key(seed: u64) -> String {
    format!("{KEY_PREFIX}{seed}")
}

fn live_origin(origin: Option<SimOriginV1>) -> bool {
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
        sets.insert(seed, Set { origin, ..Set::default() });
    });
}

pub(crate) fn local_tick(seed: u64) -> Option<u32> {
    RUNNING.try_with(|slot| {
        let sets = slot.try_borrow().ok()?;
        let set = sets.get(&seed)?;
        (!set.finished).then_some(set.tick)
    }).ok().flatten()
}

pub(crate) fn record(seed: u64, mut purchase: Purchase) {
    let _ = RUNNING.try_with(|slot| {
        if let Ok(mut sets) = slot.try_borrow_mut() {
            if let Some(set) = sets.get_mut(&seed).filter(|s| !s.finished && s.events.len() < MAX_PURCHASES) {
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
    if seed == 0 { return; }
    let tick = sim.tick() as u32;
    if tick <= 1 {
        mark_viewed(seed, sim.sim_origin());
        if RUNNING.with(|slot| !slot.borrow().contains_key(&seed)) {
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
        trace(|| format!("finish seed={seed} time={tick} events={} origin={:?}", set.events.len(), sim.sim_origin()));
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
        Some((timeline, authoritative))
    });
    let Some((timeline, authoritative)) = result else { return };
    let Ok(mut guard) = RESULTS.lock() else { return };
    let results = guard.get_or_insert_with(Results::default);
    if results.complete.contains_key(&seed) {
        return;
    }
    if std::env::var_os("MLBB_PURCHASE_TRACE").is_some() {
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open("mlbb-purchases.jsonl") {
            let _ = writeln!(file, "{}", serde_json::to_string(&timeline).unwrap_or_default());
        }
    }
    let timeline = Arc::new(timeline);
    results.complete.insert(seed, Arc::clone(&timeline));
    results.order.push_back(seed);
    if authoritative {
        results.save.push_back(timeline);
    }
    if results.order.len() > MAX_COMPLETED {
        if let Some(old) = results.order.pop_front() {
            results.complete.remove(&old);
        }
    }
}

pub(crate) fn saved_result(ctx: &StableClient<'_>, seed: u64) -> Option<Arc<Timeline>> {
    let data = ctx.save_get_bytes(&key(seed))?;
    let saved = serde_json::from_slice::<Timeline>(&data).ok()?;
    (saved.seed == seed).then(|| Arc::new(saved))
}

pub(crate) fn for_result(ctx: &StableClient<'_>, seed: u64) -> Option<Arc<Timeline>> {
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
        lock.as_ref()?.save.front().cloned()
    });
    let Some(timeline) = pending else { return };
    let save_key = key(timeline.seed);
    let done = ctx.save_contains_key(&save_key)
        || serde_json::to_vec(timeline.as_ref()).is_ok_and(|bytes| ctx.save_set_bytes(&save_key, &bytes));
    if done {
        if let Ok(mut lock) = RESULTS.lock() {
            if let Some(results) = lock.as_mut() {
                if results.save.front().is_some_and(|front| Arc::ptr_eq(front, &timeline)) {
                    results.save.pop_front();
                }
            }
        }
    }
}
