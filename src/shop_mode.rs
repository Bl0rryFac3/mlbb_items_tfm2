//! Career purchase policy, frozen for a set when its simulation starts.
mod legacy;
use crate::loadout::{self, Rules};
use std::{
    cell::Cell,
    collections::{HashMap, VecDeque},
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering},
        Mutex,
    },
};

use mod_api_stable::{SimOriginKindV1, StableClient, StableCommand, StableServerCtx, StableSim};

const SETTING: &str = "mlbb_item_purchases_v1";
const HISTORY: &str = "mlbb_anywhere_sets_v1";
const COMMAND: &str = "mlbb_items.save_purchase_mode";
const NO_SELECTION: u8 = 255;
const SWAP_SETTING: &str = "mlbb_late_swaps_v1";
// V2 records the policy, not which opening wallet the host actually supplied.
// Keep its shape readable by RC9 and store opening observations separately.
const OPENINGS: &str = "mlbb_set_openings_v1";
const POLICIES: &str = "mlbb_set_policies_v2";
const SWAP_HISTORY: &str = "mlbb_swap_sets_v1";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub(crate) enum Swaps {
    #[default]
    Off,
    Conservative,
    Adaptive,
}

impl Swaps {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Conservative => "Conservative",
            Self::Adaptive => "Adaptive",
        }
    }

    fn decode(n: u8) -> Self {
        match n {
            1 => Self::Conservative,
            2 => Self::Adaptive,
            _ => Self::Off,
        }
    }

    fn load(text: Option<&str>) -> Self {
        match text {
            Some("Conservative") => Self::Conservative,
            Some("Adaptive") => Self::Adaptive,
            _ => Self::Off,
        }
    }

    pub(crate) fn permits(self, field: bool, anywhere: bool) -> bool {
        self != Self::Off && (!field || (self == Self::Adaptive && anywhere))
    }
}

static SWAPS: AtomicU8 = AtomicU8::new(0);
static SWAP_REQUEST: AtomicU8 = AtomicU8::new(NO_SELECTION);
static SWAP_PENDING: AtomicU8 = AtomicU8::new(NO_SELECTION);

pub(crate) fn swaps() -> Swaps {
    Swaps::decode(SWAPS.load(Ordering::Acquire))
}

pub(crate) fn request_swaps(mode: Swaps) {
    SWAP_REQUEST.store(mode as u8, Ordering::Release);
}
const SET_LIMIT: usize = 2048;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Mode {
    #[default]
    Fountain,
    Anywhere,
}

impl Mode {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Fountain => "Fountain Only",
            Self::Anywhere => "Buy Anywhere",
        }
    }

    fn saved(self) -> &'static str {
        match self {
            Self::Fountain => "fountain",
            Self::Anywhere => "anywhere",
        }
    }

    fn load(text: Option<&str>) -> Self {
        if text == Some("anywhere") {
            Self::Anywhere
        } else {
            Self::Fountain
        }
    }
}

static MODE: AtomicU8 = AtomicU8::new(0);
static REQUESTED: AtomicU8 = AtomicU8::new(NO_SELECTION);
static PENDING: AtomicU8 = AtomicU8::new(NO_SELECTION);
static CLIENT: AtomicU64 = AtomicU64::new(u64::MAX);
static REVISIONS: AtomicU64 = AtomicU64::new(0);
static ANYWHERE: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct SetModes {
    modes: HashMap<u64, Mode>,
    swaps: HashMap<u64, Swaps>,
    equipment: HashMap<u64, Rules>,
    opening: HashMap<u64, usize>,
    legacy: legacy::Index,
    order: VecDeque<u64>,
    revision: u64,
    persisted: u64,
}

impl SetModes {
    fn restore_wallet(&self, seed: u64, replay_id: u64) -> bool {
        if self.modes.contains_key(&seed) {
            self.correct_replay_wallet(seed)
        } else {
            self.legacy.matches(seed, replay_id)
        }
    }

    fn correct_replay_wallet(&self, seed: u64) -> bool {
        seed != 0 && self.modes.contains_key(&seed)
            && self.opening.get(&seed).copied().unwrap_or(crate::utils::match_rules::START_GOLD)
                == crate::utils::match_rules::START_GOLD
    }

    fn note_opening(&mut self, seed: u64, gold: usize) {
        if self.modes.contains_key(&seed) && !self.opening.contains_key(&seed) {
            self.opening.insert(seed, gold);
            self.revision += 1;
        }
    }

    fn insert(&mut self, seed: u64, mode: Mode, swap: Swaps) -> Mode {
        if let Some(&known) = self.modes.get(&seed) {
            return known;
        }
        self.modes.insert(seed, mode);
        self.order.push_back(seed);
        if swap != Swaps::Off {
            self.swaps.insert(seed, swap);
        }
        if self.order.len() > SET_LIMIT {
            if let Some(old) = self.order.pop_front() {
                self.equipment.remove(&old);
                self.opening.remove(&old);
                self.swaps.remove(&old);
                self.modes.remove(&old);
            }
        }
        // Even the default policy establishes that this was a modded set.
        // Replays rely on this record to restore the starting wallet.
        self.revision += 1;
        mode
    }
}

static SETS: Mutex<Option<SetModes>> = Mutex::new(None);
thread_local! {
    static RULE_CACHE: Cell<Option<(u64, u64, Rules)>> = const { Cell::new(None) };
    static CACHED: Cell<Option<(u64, u64, Mode)>> = const { Cell::new(None) };
}

pub(crate) fn selected() -> Mode {
    if MODE.load(Ordering::Acquire) == 1 {
        Mode::Anywhere
    } else {
        Mode::Fountain
    }
}

pub(crate) fn editable(ctx: &StableClient<'_>) -> bool {
    ctx.save_can_write()
        && crate::item_stats::save_ready(ctx)
        && crate::tactics::shop::available()
        && !crate::multiplayer::active()
}

pub(crate) fn request(mode: Mode) {
    REQUESTED.store(mode as u8, Ordering::Release);
}

fn publish(mode: Mode) {
    MODE.store(mode as u8, Ordering::Release);
    if mode == Mode::Anywhere {
        ANYWHERE.store(true, Ordering::Release);
    }
}

// TFM2 0.8 can schedule the first league worker before on_server_start.
// Wait once, outside all match locks, only for a career-sized unknown start.
// A standalone simulation without a server must also be able to proceed.
struct CareerGate {
    ready: AtomicBool,
    lock: Mutex<()>,
    changed: std::sync::Condvar,
}

impl CareerGate {
    const fn new() -> Self {
        Self {
            ready: AtomicBool::new(false),
            lock: Mutex::new(()),
            changed: std::sync::Condvar::new(),
        }
    }

    fn set(&self, ready: bool) {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        self.ready.store(ready, Ordering::Release);
        if ready {
            self.changed.notify_all();
        }
    }

    fn wait(&self, budget: std::time::Duration) -> bool {
        let guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let _waited = self.changed.wait_timeout_while(guard, budget, |_| {
            !self.ready.load(Ordering::Acquire)
        }).unwrap_or_else(|e| e.into_inner());
        self.ready.load(Ordering::Acquire)
    }
}

static CAREER: CareerGate = CareerGate::new();

pub(crate) fn publish_career() {
    CAREER.set(true);
    crate::purchase_timeline::trace(|| format!(
        "career ready policy={:?} tier={:?} jungle={:?}", swaps(),
        crate::item_tiers::rule(), crate::jungle_mode::career()
    ));
}

pub(crate) fn league_start(sim: &StableSim<'_>) -> bool {
    sim.tick() == 0
        && sim.sim_origin().is_some_and(|o| SimOriginKindV1::from_code(o.kind) == Some(SimOriginKindV1::Unknown))
        && sim.player_count() == 10
        && sim.player_at(0).is_some_and(|p| p.gold() == crate::utils::match_rules::START_GOLD)
        && !crate::build_config::is_test_match(crate::role_gear::simulation_seed(sim))
        && !crate::multiplayer::active()
}

// Some career simulations have no match ID and use the host opening
// wallet. Only opt the planner in. Do not change money, rules or ownership.
pub(crate) fn career_plan_start(sim: &StableSim<'_>) -> bool {
    if league_start(sim) {
        return true;
    }
    sim.tick() == 0
        && sim.sim_origin().is_some_and(|o| {
            SimOriginKindV1::from_code(o.kind) == Some(SimOriginKindV1::Unknown)
                && o.match_id == mod_api_stable::SimOriginV1::NONE
                && o.replay_id == mod_api_stable::SimOriginV1::NONE
        })
        && CAREER.ready.load(Ordering::Acquire)
        && !crate::multiplayer::active()
        && !crate::build_config::training_requested()
        && !crate::build_config::is_test_match(crate::role_gear::simulation_seed(sim))
        && sim.player_count() == 10
        && (0..10).all(|i| sim.player_at(i).is_some_and(|p| p.gold() == 500 && p.item_count() == 0))
}

pub(crate) fn before_opening(sim: &StableSim<'_>) {
    if CAREER.ready.load(Ordering::Acquire) || !league_start(sim) {
        return;
    }
    let ready = CAREER.wait(std::time::Duration::from_millis(120));
    crate::purchase_timeline::trace(|| format!(
        "opening seed={} ready={ready} policy={:?} tier={:?} jungle={:?}",
        sim.seed(), swaps(), crate::item_tiers::rule(), crate::jungle_mode::career()
    ));
}

pub(crate) fn sync_client(ctx: &mut StableClient<'_>) {
    if !ctx.save_can_write() {
        if CLIENT.load(Ordering::Relaxed) != u64::MAX {
            loadout::reset();
            CLIENT.store(u64::MAX, Ordering::Release);
            CAREER.set(false);
        }
        return;
    }
    if !crate::item_stats::save_ready(ctx) {
        return;
    }
    let generation = crate::item_stats::save_generation();
    let fresh = CLIENT.swap(generation, Ordering::AcqRel) != generation;
    loadout::client(ctx, fresh, COMMAND);
    if fresh {
        publish(Mode::load(ctx.save_get_string(SETTING).as_deref()));
        SWAPS.store(
            Swaps::load(ctx.save_get_string(SWAP_SETTING).as_deref()) as u8,
            Ordering::Release,
        );
        SWAP_REQUEST.store(NO_SELECTION, Ordering::Release);
        REQUESTED.store(NO_SELECTION, Ordering::Release);
    }
    legacy::pump(ctx);
    persist_history(ctx);
    let swaps_requested = SWAP_REQUEST.swap(NO_SELECTION, Ordering::AcqRel);
    if swaps_requested != NO_SELECTION
        && editable(ctx)
        && crate::tactics::shop::swaps_available()
        && swaps_requested != swaps() as u8
        && ctx.save_set_string(SWAP_SETTING, Swaps::decode(swaps_requested).label())
    {
        SWAPS.store(swaps_requested, Ordering::Release);
        SWAP_PENDING.store(swaps_requested, Ordering::Release);
        ctx.send_command(COMMAND, &[]);
    }
    let request = REQUESTED.swap(NO_SELECTION, Ordering::AcqRel);
    if request == NO_SELECTION || !editable(ctx) || request == selected() as u8 {
        return;
    }
    let mode = if request == 1 {
        Mode::Anywhere
    } else {
        Mode::Fountain
    };
    if ctx.save_set_string(SETTING, mode.saved()) {
        publish(mode);
        PENDING.store(request, Ordering::Release);
        ctx.send_command(COMMAND, &[]);
    }
}

pub(crate) fn server_started(ctx: &StableServerCtx<'_>) {
    let mode = Mode::load(ctx.save_get_string(SETTING).as_deref());
    SWAPS.store(
        Swaps::load(ctx.save_get_string(SWAP_SETTING).as_deref()) as u8,
        Ordering::Release,
    );
    SWAP_PENDING.store(NO_SELECTION, Ordering::Release);
    SWAP_REQUEST.store(NO_SELECTION, Ordering::Release);
    loadout::restore(ctx);
    let mut history = SetModes::default();
    if let Some(values) = ctx.save_get_string(POLICIES)
        .and_then(|data| serde_json::from_str::<Vec<(u64, bool, u8)>>(&data).ok()) {
        for (seed, anywhere, policy) in values.into_iter().rev().take(SET_LIMIT).rev() {
            if seed != 0 {
                history.insert(seed, if anywhere { Mode::Anywhere } else { Mode::Fountain }, Swaps::decode(policy));
            }
        }
    } else {
    // Import the two sparse v1 lists when upgrading older careers.
    let mut swaps = ctx
        .save_get_string(SWAP_HISTORY)
        .and_then(|data| serde_json::from_str::<Vec<(u64, u8)>>(&data).ok())
        .unwrap_or_default();
    if let Some(seeds) = ctx
        .save_get_string(HISTORY)
        .and_then(|s| serde_json::from_str::<Vec<u64>>(&s).ok())
    {
        for seed in seeds
            .into_iter()
            .rev()
            .take(SET_LIMIT)
            .rev()
            .filter(|seed| *seed != 0)
        {
            history.insert(seed, Mode::Anywhere, Swaps::Off);
        }
    }
    for (seed, code) in swaps.drain(..).rev().take(SET_LIMIT).rev() {
        let swap = Swaps::decode(code);
        if seed != 0 && swap != Swaps::Off {
            history.insert(seed, Mode::Fountain, swap);
            history.swaps.insert(seed, swap);
        }
    }
    }
    // Older versions recorded the policy even for fresh careers that opened
    // with 500 G. Inspect legacy receipts once, only for sets without a wallet.
    // This is read-only. Do not create new history from a replay.
    let mut explicit = std::collections::HashSet::new();
    if let Some(rows) = ctx.save_get_string(OPENINGS)
        .and_then(|s| serde_json::from_str::<Vec<(u64, usize)>>(&s).ok())
    {
        for (seed, gold) in rows {
            explicit.insert(seed);
            history.note_opening(seed, gold);
        }
    }
    if let Some(rows) = ctx.save_get_string(loadout::HISTORY)
        .and_then(|s| serde_json::from_str::<Vec<(u64, Rules)>>(&s).ok())
    {
        for (id, rules) in rows {
            if history.modes.contains_key(&id) {
                let policy = history.swaps.get(&id).copied().unwrap_or_default();
                history.equipment.insert(id, rules.checked().frozen(policy));
            }
        }
    }
    history.persisted = history.revision;
    for seed in history.order.clone() {
        if !history.opening.contains_key(&seed) {
            if let Some(gold) = crate::purchase_timeline::legacy_opening(ctx, seed) {
                history.note_opening(seed, gold);
            }
        }
    }
    history.legacy.prepare(ctx.save_keys(), &history.modes, &explicit);
    let has_history = history.modes.values().any(|m| *m == Mode::Anywhere);
    {
        let mut sets = SETS.lock().unwrap_or_else(|err| err.into_inner());
        REVISIONS.fetch_add(1, Ordering::AcqRel);
        history.legacy.publish();
        *sets = Some(history);
    }
    ANYWHERE.store(has_history || mode == Mode::Anywhere, Ordering::Release);
    PENDING.store(NO_SELECTION, Ordering::Release);
    REQUESTED.store(NO_SELECTION, Ordering::Release);
    publish(mode);
}

pub(crate) fn sync_server(ctx: &mut StableServerCtx<'_>) {
    loadout::server(ctx);
    let swap = SWAP_PENDING.load(Ordering::Acquire);
    if swap != NO_SELECTION
        && !crate::multiplayer::active()
        && ctx.save_set_string(SWAP_SETTING, Swaps::decode(swap).label())
    {
        let _ = SWAP_PENDING.compare_exchange(swap, NO_SELECTION, Ordering::AcqRel, Ordering::Acquire);
    }
    let pending = PENDING.load(Ordering::Acquire);
    if pending != NO_SELECTION && !crate::multiplayer::active() {
        let mode = if pending == 1 {
            Mode::Anywhere
        } else {
            Mode::Fountain
        };
        if ctx.save_set_string(SETTING, mode.saved()) {
            let _ = PENDING.compare_exchange(pending, NO_SELECTION, Ordering::AcqRel, Ordering::Acquire);
        }
    }
}

fn persist_history(ctx: &mut StableClient<'_>) {
    let snapshot = SETS.lock().ok().and_then(|lock| {
        let history = lock
            .as_ref()
            .filter(|history| history.persisted != history.revision)?;
        let seeds = history
            .order
            .iter()
            .copied()
            .filter(|seed| history.modes.get(seed) == Some(&Mode::Anywhere))
            .collect::<Vec<_>>();
        let swaps = history
            .order
            .iter()
            .filter_map(|id| history.swaps.get(id).map(|s| (*id, *s as u8)))
            .collect::<Vec<_>>();
        let policies = history.order.iter().map(|id| (*id, history.modes.get(id) == Some(&Mode::Anywhere),
            history.swaps.get(id).copied().unwrap_or_default() as u8)).collect::<Vec<_>>();
        let openings = history.order.iter().filter_map(|seed| {
            history.opening.get(seed).map(|gold| (*seed, *gold))
        }).collect::<Vec<_>>();
        let rules = history.order.iter().filter_map(|seed| {
            history.equipment.get(seed).map(|r| (*seed, *r))
        }).collect::<Vec<_>>();
        Some((history.revision, seeds, swaps, policies, openings, rules))
    });
    if let Some((revision, seeds, swaps, policies, openings, rules)) = snapshot {
        if let Ok(text) = serde_json::to_string(&seeds) {
            if serde_json::to_string(&rules).is_ok_and(|s| ctx.save_set_string(loadout::HISTORY, &s))
                && serde_json::to_string(&openings).is_ok_and(|s| ctx.save_set_string(OPENINGS, &s))
                && serde_json::to_string(&policies).is_ok_and(|s| ctx.save_set_string(POLICIES, &s))
                && ctx.save_set_string(HISTORY, &text)
                && serde_json::to_string(&swaps).is_ok_and(|s| ctx.save_set_string(SWAP_HISTORY, &s))
            {
                if let Ok(mut sets) = SETS.lock() {
                    if let Some(history) = sets.as_mut() {
                        history.persisted = revision;
                    }
                }
            }
        }
    }
}

pub(crate) fn handle_command(ctx: &mut StableServerCtx<'_>, command: &StableCommand<'_>) -> bool {
    if command.command != COMMAND {
        return false;
    }
    sync_server(ctx);
    true
}

/// Explicit set history takes priority. Earlier Fountain-only saves have
/// receipts but no default policy, so require the specific replay as well.
pub(crate) fn correct_replay_wallet(seed: u64, replay_id: u64) -> bool {
    seed != 0 && SETS.lock().ok().is_some_and(|slot| {
        slot.as_ref().is_some_and(|h| h.restore_wallet(seed, replay_id))
    })
}

pub(crate) fn begin(sim: &StableSim<'_>) {
    let seed = crate::role_gear::simulation_seed(sim);
    if seed == 0 || sim.tick() > 1 || crate::multiplayer::active() {
        return;
    }
    let replay = sim
        .sim_origin()
        .is_some_and(|origin| SimOriginKindV1::from_code(origin.kind) == Some(SimOriginKindV1::ClientReplay));
    // Read the unspent roster before taking the policy lock. Never learn
    // wallets from a replay, a mid-game callback or a partial roster.
    let opening = if !replay && sim.tick() == 0 && sim.player_count() == 10 {
        sim.player_at(0).map(|p| p.gold()).filter(|gold| {
            (0..10).all(|i| sim.player_at(i).is_some_and(|p| p.gold() == *gold && p.item_count() == 0))
        })
    } else {
        None
    };
    if let Ok(mut slot) = SETS.lock() {
        let history = slot.get_or_insert_with(SetModes::default);
        let mode = if replay {
            history.modes.get(&seed).copied().unwrap_or_default()
        } else {
            let policy = swaps();
            if !history.modes.contains_key(&seed) {
                let rules = loadout::selected().frozen(policy);
                if rules != Rules::default() { history.equipment.insert(seed, rules); }
            }
            history.insert(seed, selected(), policy)
        };
        if let Some(gold) = opening {
            history.note_opening(seed, gold);
        }
        let policy = history.swaps.get(&seed).copied().unwrap_or_default();
        let rules = history.equipment.get(&seed).copied().unwrap_or_default();
        RULE_CACHE.with(|c| c.set(Some((REVISIONS.load(Ordering::Acquire), seed, rules))));
        crate::swaps::begin(seed, policy, rules.boots, rules.potions);
        if replay {
            crate::purchase_timeline::trace(|| format!(
                "replay seed={seed} original opening={:?}", history.opening.get(&seed)
            ));
        }
        crate::purchase_timeline::trace(|| format!(
            "set rules seed={seed} shop={mode:?} swaps={policy:?} rules={rules:?} origin={:?} known={}",
            sim.sim_origin().map(|o| o.kind), history.modes.contains_key(&seed)
        ));
        CACHED.with(|slot| slot.set(Some((REVISIONS.load(Ordering::Acquire), seed, mode))));
    }
}

// A replay never inherits the current career choice. A set recorded before
// v1.12 or no longer in the bounded history always uses the old behavior.
pub(crate) fn profile(seed: u64) -> loadout::Profile { rules(seed).stats }

pub(crate) fn rules(seed: u64) -> Rules {
    if seed == 0 || crate::multiplayer::active() { return Default::default(); }
    let rev = REVISIONS.load(Ordering::Acquire);
    RULE_CACHE.with(|c| {
        if let Some((epoch, id, rules)) = c.get() {
            if epoch == rev && id == seed { return rules; }
        }
        let rules = SETS.lock().ok().and_then(|s| {
            let h = s.as_ref()?;
            h.modes.contains_key(&seed).then(|| h.equipment.get(&seed).copied().unwrap_or_default())
        });
        if let Some(r) = rules { c.set(Some((rev, seed, r))); }
        rules.unwrap_or_default()
    })
}

pub(crate) fn allow(seed: u64) -> bool {
    if seed == 0 || !ANYWHERE.load(Ordering::Acquire) || crate::multiplayer::active() {
        return false;
    }
    let revision = REVISIONS.load(Ordering::Acquire);
    CACHED.with(|cached| {
        if let Some((epoch, id, mode)) = cached.get() {
            if epoch == revision && id == seed {
                return mode == Mode::Anywhere;
            }
        }
        let mode = SETS
            .lock()
            .ok()
            .and_then(|list| list.as_ref()?.modes.get(&seed).copied());
        if let Some(mode) = mode {
            cached.set(Some((revision, seed, mode)));
        }
        mode == Some(Mode::Anywhere)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_opening_is_career_scoped_and_not_replaced_by_another_pass() {
        let mut a = SetModes::default();
        a.note_opening(5, 500);
        assert!(a.opening.is_empty());
        a.insert(5, Mode::Fountain, Swaps::Off);
        a.note_opening(5, 500);
        let revision = a.revision;
        a.note_opening(5, 250);
        assert_eq!(revision, a.revision);
        assert!(!a.correct_replay_wallet(5));
        let mut b = SetModes::default();
        assert!(!b.correct_replay_wallet(5));
        b.insert(5, Mode::Anywhere, Swaps::Adaptive);
        b.note_opening(5, 250);
        assert!(b.correct_replay_wallet(5));
        for i in 6..6 + SET_LIMIT as u64 {
            b.insert(i, Mode::Fountain, Swaps::Off);
        }
        assert!(b.opening.is_empty());
        assert!(!b.correct_replay_wallet(5));
    }

    #[test]
    fn startup_wait_handles_publish_reset_and_standalone() {
        use std::time::Duration;
        let gate = CareerGate::new();
        assert!(!gate.wait(Duration::ZERO));
        std::thread::scope(|s| {
            let first = s.spawn(|| gate.wait(Duration::from_secs(2)));
            gate.set(true);
            assert!(first.join().unwrap());
        });
        assert!(gate.wait(Duration::ZERO));
        gate.set(false);
        assert!(!gate.wait(Duration::ZERO));
    }

    #[test]
    fn default_set_is_saved_once_and_ages_out() {
        let mut modes = SetModes::default();
        modes.insert(101, Mode::Fountain, Swaps::Off);
        assert_ne!(modes.revision, modes.persisted);
        modes.persisted = modes.revision;
        modes.insert(101, Mode::Anywhere, Swaps::Adaptive);
        assert_eq!(modes.revision, modes.persisted);
        assert_eq!(modes.modes[&101], Mode::Fountain);
        assert!(!modes.swaps.contains_key(&101));
        for n in 0..SET_LIMIT {
            modes.insert(n as u64 + 102, Mode::Fountain, Swaps::Off);
        }
        assert!(!modes.modes.contains_key(&101));
        assert_eq!(modes.order.len(), SET_LIMIT);
        assert_eq!(modes.modes.len(), SET_LIMIT);
    }

    #[test]
    fn absent_career_setting_and_set_mode_are_stable() {
        assert_eq!(Swaps::load(None), Swaps::Off);
        assert_eq!(Swaps::load(Some("unknown")), Swaps::Off);
        assert_eq!(Mode::load(None), Mode::Fountain);
        let mut modes = SetModes::default();
        assert_eq!(
            modes.insert(41, Mode::Fountain, Swaps::Conservative),
            Mode::Fountain
        );
        assert_eq!(modes.insert(41, Mode::Anywhere, Swaps::Adaptive), Mode::Fountain);
        assert_eq!(modes.insert(42, Mode::Anywhere, Swaps::Off), Mode::Anywhere);
        assert_eq!(
            modes.insert(42, Mode::Fountain, Swaps::Conservative),
            Mode::Anywhere
        );
        assert_eq!(modes.swaps.get(&41), Some(&Swaps::Conservative));
        assert!(!modes.swaps.contains_key(&42));
    }
}

pub(crate) fn anywhere_flag() -> *const u8 {
    ANYWHERE.as_ptr().cast_const().cast()
}

#[cfg(test)]
pub(crate) fn with_test_rules(seed:u64, rules:Rules, run:impl FnOnce()) {
    RULE_CACHE.with(|c| {
        let saved=c.replace(Some((REVISIONS.load(Ordering::Acquire), seed, rules)));
        run();
        c.set(saved);
    })
}
