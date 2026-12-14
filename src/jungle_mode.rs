//! Career-local jungle equipment policy.
use mod_api_stable::{StableClient, StableCommand, StableServerCtx};
use std::{
    cell::Cell,
    collections::{HashMap, VecDeque},
    sync::{Mutex, atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering}},
};

use crate::build_config::Role;

const SAVE_KEY: &str = "mlbb_jungle_equipment";
const HISTORY_KEY: &str = "mlbb_retribution_match_seeds_v1";
const MATCHES_KEPT: usize = 4096;
const COMMAND: &str = "mlbb_items.save_jungle_equipment";
const NO_REQUEST: u8 = u8::MAX;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub(crate) enum Mode {
    #[default]
    Classic,
    Retribution,
}

impl Mode {
    pub(crate) fn code(self) -> u8 {
        self as u8
    }

    pub(crate) fn from_code(value: u8) -> Self {
        if value == Self::Retribution.code() {
            Self::Retribution
        } else {
            Self::Classic
        }
    }

    fn record(self) -> &'static str {
        match self {
            Self::Classic => "1:classic",
            Self::Retribution => "1:boots_retribution",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic Jungle",
            Self::Retribution => "Boots + Retribution",
        }
    }

    pub(crate) fn allows(self, key: &str) -> bool {
        self == Self::Classic || !crate::role_gear::is_jungle_key(key)
    }

    pub(crate) fn applies(self, role: Role) -> bool {
        self == Self::Retribution && role == Role::Jungle
    }
}

static MODE: AtomicU8 = AtomicU8::new(0);
static CLIENT_GENERATION: AtomicU64 = AtomicU64::new(u64::MAX);
static LOADED: AtomicBool = AtomicBool::new(false);
static UNSUPPORTED: AtomicBool = AtomicBool::new(false);
static REQUESTED: AtomicU8 = AtomicU8::new(NO_REQUEST);

fn saved_mode(record: Option<&str>) -> Result<Mode, ()> {
    match record {
        None | Some("1:classic") => Ok(Mode::Classic),
        Some("1:boots_retribution") => Ok(Mode::Retribution),
        Some(_) => Err(()),
    }
}

fn load(record: Option<&str>) {
    let parsed = saved_mode(record);
    UNSUPPORTED.store(parsed.is_err(), Ordering::Release);
    if parsed.is_err() {
        eprintln!("mlbb_items: unsupported saved jungle equipment setting, using Classic");
    }
    publish(parsed.unwrap_or_default());
    LOADED.store(true, Ordering::Release);
}

fn publish(mode: Mode) {
    if MODE.swap(mode.code(), Ordering::AcqRel) != mode.code() {
        crate::build_config::invalidate_caches();
        crate::build_config::pins_changed();
    }
}

pub(crate) fn career() -> Mode {
    Mode::from_code(MODE.load(Ordering::Acquire))
}

fn career_mode() -> Mode {
    crate::multiplayer::effective_jungle_mode(career())
}

pub(crate) fn current() -> Mode {
    SCOPED.with(Cell::get).unwrap_or_else(career_mode)
}

pub(crate) fn sync(ctx: &mut StableClient<'_>) {
    if !ctx.save_can_write() {
        // Menu frames can still arrive between the server publishing the
        // loaded save and the client seeing its first writable frame.
        let previous = CLIENT_GENERATION.swap(u64::MAX, Ordering::AcqRel);
        if previous != u64::MAX && LOADED.swap(false, Ordering::AcqRel) {
            REQUESTED.store(NO_REQUEST, Ordering::Release);
            UNSUPPORTED.store(false, Ordering::Release);
            publish(Mode::Classic);
        }
        return;
    }
    if !crate::item_stats::save_ready(ctx) {
        return;
    }
    let generation = crate::item_stats::save_generation();
    let previous = CLIENT_GENERATION.swap(generation, Ordering::AcqRel);
    if previous != generation || !LOADED.load(Ordering::Acquire) {
        if previous != generation {
            REQUESTED.store(NO_REQUEST, Ordering::Release);
        }
        load(ctx.save_get_string(SAVE_KEY).as_deref());
        load_history(ctx.save_get_string(HISTORY_KEY).as_deref());
    }
    if HISTORY_DIRTY.swap(false, Ordering::AcqRel) {
        let data = match HISTORY.lock() {
            Ok(history) => history.as_ref().map(|history| history.modern_seeds()),
            Err(_) => None,
        };
        if let Some(data) = data {
            if let Ok(text) = serde_json::to_string(&data) {
                if !ctx.save_set_string(HISTORY_KEY, &text) {
                    HISTORY_DIRTY.store(true, Ordering::Release);
                }
            }
        }
    }
    let requested = REQUESTED.swap(NO_REQUEST, Ordering::AcqRel);
    if requested == NO_REQUEST || !can_choose(ctx) {
        return;
    }
    let mode = Mode::from_code(requested);
    if mode != career() {
        if ctx.save_set_string(SAVE_KEY, mode.record()) {
            publish(mode);
            ctx.send_command(COMMAND, &[]);
        } else {
            crate::hook::build_status("jungle/save", "Career rejected the jungle equipment update".into());
        }
    }
}

pub(crate) fn server_started(ctx: &StableServerCtx<'_>) {
    REQUESTED.store(NO_REQUEST, Ordering::Release);
    load(ctx.save_get_string(SAVE_KEY).as_deref());
    load_history(ctx.save_get_string(HISTORY_KEY).as_deref());
}

pub(crate) fn can_choose(ctx: &StableClient<'_>) -> bool {
    ctx.save_can_write()
        && LOADED.load(Ordering::Acquire)
        && !UNSUPPORTED.load(Ordering::Acquire)
        && crate::multiplayer::can_choose_jungle_mode()
}

// UI event contexts cannot write a save. The next management frame applies
// this selection after verifying the active career and its save table.
pub(crate) fn request(mode: Mode) {
    REQUESTED.store(mode.code(), Ordering::Release);
}

pub(crate) fn handle_command(ctx: &mut StableServerCtx<'_>, command: &StableCommand<'_>) -> bool {
    if command.command != COMMAND {
        return false;
    }
    if LOADED.load(Ordering::Acquire) && !UNSUPPORTED.load(Ordering::Acquire) {
        ctx.save_set_string(SAVE_KEY, career().record());
    }
    true
}

#[derive(Default)]
struct MatchModes {
    modes: HashMap<u64, Mode>,
    order: VecDeque<u64>,
}

impl MatchModes {
    fn remember(&mut self, seed: u64, mode: Mode) -> Mode {
        if let Some(&known) = self.modes.get(&seed) {
            return known;
        }
        self.modes.insert(seed, mode);
        self.order.push_back(seed);
        if self.order.len() > MATCHES_KEPT {
            if let Some(old) = self.order.pop_front() {
                self.modes.remove(&old);
            }
        }
        mode
    }

    fn modern_seeds(&self) -> Vec<u64> {
        self.order.iter().copied()
            .filter(|seed| self.modes.get(seed) == Some(&Mode::Retribution))
            .collect()
    }
}

static HISTORY: Mutex<Option<MatchModes>> = Mutex::new(None);
static HISTORY_DIRTY: AtomicBool = AtomicBool::new(false);
static EPOCH: AtomicU64 = AtomicU64::new(0);
thread_local! {
    static SCOPED: Cell<Option<Mode>> = const { Cell::new(None) };
    static KNOWN: Cell<Option<(u64, u64, Mode)>> = const { Cell::new(None) };
}

fn load_history(saved: Option<&str>) {
    let mut history = MatchModes::default();
    if let Some(seeds) = saved.and_then(|text| serde_json::from_str::<Vec<u64>>(text).ok()) {
        for seed in seeds.into_iter().filter(|seed| *seed != 0) {
            history.remember(seed, Mode::Retribution);
        }
    }
    if let Ok(mut slot) = HISTORY.lock() {
        *slot = Some(history);
        HISTORY_DIRTY.store(false, Ordering::Release);
        EPOCH.fetch_add(1, Ordering::Release);
    }
}

// A callback that first sees an old or already-running match must not change
// its equipment. Only a start-of-match callback may take the current choice.
pub(crate) fn match_start(seed: u64, may_start_new: bool) -> Mode {
    known(seed).unwrap_or_else(|| {
        if may_start_new {
            remember(seed, career_mode())
        } else {
            Mode::Classic
        }
    })
}

pub(crate) fn remember(seed: u64, mode: Mode) -> Mode {
    if seed == 0 {
        return mode;
    }
    let Ok(mut slot) = HISTORY.lock() else { return mode };
    let history = slot.get_or_insert_with(MatchModes::default);
    let existing = history.modes.contains_key(&seed);
    let resolved = history.remember(seed, mode);
    if !existing && resolved == Mode::Retribution {
        HISTORY_DIRTY.store(true, Ordering::Release);
    }
    resolved
}

fn known(seed: u64) -> Option<Mode> {
    if seed == 0 {
        return None;
    }
    let epoch = EPOCH.load(Ordering::Acquire);
    KNOWN.with(|last| {
        if let Some((previous, saved_epoch, mode)) = last.get() {
            if seed == previous && epoch == saved_epoch {
                return Some(mode);
            }
        }
        let mode = HISTORY.lock().ok()?.as_ref()?.modes.get(&seed).copied()?;
        last.set(Some((seed, epoch, mode)));
        Some(mode)
    })
}

pub(crate) struct MatchScope(Option<Mode>);

impl Drop for MatchScope {
    fn drop(&mut self) {
        SCOPED.with(|slot| slot.set(self.0));
    }
}

pub(crate) fn scope(seed: u64) -> MatchScope {
    MatchScope(SCOPED.with(|slot| slot.replace(known(seed).or_else(|| slot.get()))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_is_frozen_for_an_existing_match_and_restored_by_seed() {
        let mut modes = MatchModes::default();
        assert_eq!(modes.remember(123, Mode::Classic), Mode::Classic);
        assert_eq!(modes.remember(123, Mode::Retribution), Mode::Classic);
        assert_eq!(modes.remember(456, Mode::Retribution), Mode::Retribution);
        assert_eq!(modes.remember(456, Mode::Classic), Mode::Retribution);
        assert_eq!(modes.modern_seeds(), [456]);
    }

    #[test]
    fn old_careers_default_to_classic_and_unknown_settings_are_rejected() {
        assert_eq!(saved_mode(None), Ok(Mode::Classic));
        for mode in [Mode::Classic, Mode::Retribution] {
            assert_eq!(saved_mode(Some(mode.record())), Ok(mode));
        }
        assert!(saved_mode(Some("2:future_mode")).is_err());
        assert!(Mode::Classic.allows("mythical_beast_killer"));
        assert!(!Mode::Retribution.allows("mythical_beast_killer"));
        assert!(Mode::Retribution.allows("mythical_bloodlust_axe"));
    }
}
