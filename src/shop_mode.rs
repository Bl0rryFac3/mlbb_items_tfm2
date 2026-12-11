//! Career purchase policy, frozen for a set when its simulation starts.
use std::{
    cell::Cell,
    collections::{HashMap, VecDeque},
    sync::{atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering}, Mutex},
};

use mod_api_stable::{SimOriginKindV1, StableClient, StableCommand, StableServerCtx, StableSim};

const SETTING: &str = "mlbb_item_purchases_v1";
const HISTORY: &str = "mlbb_anywhere_sets_v1";
const COMMAND: &str = "mlbb_items.save_purchase_mode";
const NO_SELECTION: u8 = 2;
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
        if text == Some("anywhere") { Self::Anywhere } else { Self::Fountain }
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
    order: VecDeque<u64>,
    revision: u64,
    persisted: u64,
}

impl SetModes {
    fn insert(&mut self, seed: u64, mode: Mode) -> Mode {
        if let Some(&known) = self.modes.get(&seed) {
            return known;
        }
        self.modes.insert(seed, mode);
        self.order.push_back(seed);
        let mut changed = mode == Mode::Anywhere;
        if self.order.len() > SET_LIMIT {
            if let Some(old) = self.order.pop_front() {
                changed |= self.modes.remove(&old) == Some(Mode::Anywhere);
            }
        }
        if changed {
            self.revision += 1;
        }
        mode
    }
}

static SETS: Mutex<Option<SetModes>> = Mutex::new(None);
thread_local! {
    static CACHED: Cell<Option<(u64, u64, Mode)>> = const { Cell::new(None) };
}

pub(crate) fn selected() -> Mode {
    if MODE.load(Ordering::Acquire) == 1 { Mode::Anywhere } else { Mode::Fountain }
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

pub(crate) fn sync_client(ctx: &mut StableClient<'_>) {
    if !ctx.save_can_write() {
        CLIENT.store(u64::MAX, Ordering::Release);
        return;
    }
    if !crate::item_stats::save_ready(ctx) {
        return;
    }
    let generation = crate::item_stats::save_generation();
    if CLIENT.swap(generation, Ordering::AcqRel) != generation {
        publish(Mode::load(ctx.save_get_string(SETTING).as_deref()));
        REQUESTED.store(NO_SELECTION, Ordering::Release);
    }
    persist_history(ctx);
    let request = REQUESTED.swap(NO_SELECTION, Ordering::AcqRel);
    if request == NO_SELECTION || !editable(ctx) || request == selected() as u8 {
        return;
    }
    let mode = if request == 1 { Mode::Anywhere } else { Mode::Fountain };
    if ctx.save_set_string(SETTING, mode.saved()) {
        publish(mode);
        PENDING.store(request, Ordering::Release);
        ctx.send_command(COMMAND, &[]);
    }
}

pub(crate) fn server_started(ctx: &StableServerCtx<'_>) {
    let mode = Mode::load(ctx.save_get_string(SETTING).as_deref());
    let mut history = SetModes::default();
    if let Some(seeds) = ctx.save_get_string(HISTORY).and_then(|s| serde_json::from_str::<Vec<u64>>(&s).ok()) {
        for seed in seeds.into_iter().rev().take(SET_LIMIT).rev().filter(|seed| *seed != 0) {
            history.insert(seed, Mode::Anywhere);
        }
    }
    history.persisted = history.revision;
    let has_history = !history.modes.is_empty();
    *SETS.lock().unwrap_or_else(|err| err.into_inner()) = Some(history);
    REVISIONS.fetch_add(1, Ordering::AcqRel);
    ANYWHERE.store(has_history || mode == Mode::Anywhere, Ordering::Release);
    PENDING.store(NO_SELECTION, Ordering::Release);
    REQUESTED.store(NO_SELECTION, Ordering::Release);
    publish(mode);
}

pub(crate) fn sync_server(ctx: &mut StableServerCtx<'_>) {
    let pending = PENDING.load(Ordering::Acquire);
    if pending != NO_SELECTION && !crate::multiplayer::active() {
        let mode = if pending == 1 { Mode::Anywhere } else { Mode::Fountain };
        if ctx.save_set_string(SETTING, mode.saved()) {
            let _ = PENDING.compare_exchange(pending, NO_SELECTION, Ordering::AcqRel, Ordering::Acquire);
        }
    }
}

fn persist_history(ctx: &mut StableClient<'_>) {
    if !ANYWHERE.load(Ordering::Acquire) {
        return;
    }
    let snapshot = SETS.lock().ok().and_then(|lock| {
        let history = lock.as_ref().filter(|history| history.persisted != history.revision)?;
        let seeds = history.order.iter().copied()
            .filter(|seed| history.modes.get(seed) == Some(&Mode::Anywhere))
            .collect::<Vec<_>>();
        Some((history.revision, seeds))
    });
    if let Some((revision, seeds)) = snapshot {
        if let Ok(text) = serde_json::to_string(&seeds) {
            if ctx.save_set_string(HISTORY, &text) {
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

pub(crate) fn begin(sim: &StableSim<'_>) {
    let seed = crate::role_gear::simulation_seed(sim);
    if seed == 0 || sim.tick() > 1 || crate::multiplayer::active() {
        return;
    }
    if sim.sim_origin().is_some_and(|origin| {
        SimOriginKindV1::from_code(origin.kind) == Some(SimOriginKindV1::ClientReplay)
    }) {
        return;
    }
    if let Ok(mut slot) = SETS.lock() {
        let history = slot.get_or_insert_with(SetModes::default);
        let mode = history.insert(seed, selected());
        CACHED.with(|slot| slot.set(Some((REVISIONS.load(Ordering::Acquire), seed, mode))));
    }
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
        let mode = SETS.lock().ok()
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
    fn absent_career_setting_and_set_mode_are_stable() {
        assert_eq!(Mode::load(None), Mode::Fountain);
        let mut modes = SetModes::default();
        assert_eq!(modes.insert(41, Mode::Fountain), Mode::Fountain);
        assert_eq!(modes.insert(41, Mode::Anywhere), Mode::Fountain);
        assert_eq!(modes.insert(42, Mode::Anywhere), Mode::Anywhere);
        assert_eq!(modes.insert(42, Mode::Fountain), Mode::Anywhere);
    }
}

pub(crate) fn anywhere_flag() -> *const u8 {
    ANYWHERE.as_ptr().cast_const().cast()
}
