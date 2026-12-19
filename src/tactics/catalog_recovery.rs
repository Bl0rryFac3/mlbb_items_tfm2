//! Keep a clean set of item definitions for careers which start with no mod
//! items on the match viewer. These are the engine's fresh catalog entries,
//! never a player's live items. No save, unit, wallet or match data is copied.
use game_core::ItemInfo;
use std::collections::HashSet;
use std::sync::OnceLock;

type Items = Vec<Box<dyn ItemInfo>>;
static DEFINITIONS: OnceLock<Items> = OnceLock::new();

fn expected() -> &'static HashSet<String> {
    static KEYS: OnceLock<HashSet<String>> = OnceLock::new();
    KEYS.get_or_init(|| {
        let mut keys = HashSet::new();
        for (key, _, _, _, mythical) in crate::mlbb::catalog_rows() {
            keys.insert(key.to_owned());
            if mythical {
                keys.insert(format!("mythical_{key}"));
            }
        }
        keys
    })
}

fn complete(keys: &[String]) -> bool {
    keys.len() == expected().len()
        && keys.iter().all(|k| expected().contains(k))
        && keys.iter().collect::<HashSet<_>>().len() == keys.len()
}

fn recoverable(total: usize, kept: usize, career: bool, multiplayer: bool) -> bool {
    career && !multiplayer && kept == 0
        && (super::vanilla_removal::CLASSIC_SLOTS as usize..=super::vanilla_removal::STOCK_MAX).contains(&total)
}

// Only the 0.8.0 catalog builder calls these helpers. As in the existing
// build adapter, the output is the host's Vec<Box<dyn ItemInfo>>. Use the
// shared DynClone supertrait, never the legacy post-key item methods. Own
// every copy and keep none of the game's transient addresses.
unsafe fn names(items: &Items) -> Option<Vec<String>> {
    let data = items.as_ptr() as usize;
    let len = items.len() as u64;
    (0..len).map(|i| super::catalog_name_in(data, len, i)).collect()
}

pub(super) unsafe fn remember(out: usize, count: usize) {
    if DEFINITIONS.get().is_some() || count != expected().len() || crate::multiplayer::active() {
        return;
    }
    let items = &*(out as *const Items);
    let Some(keys) = names(items) else { return };
    if !complete(&keys) {
        return;
    }
    let fresh = items.clone();
    if names(&fresh).as_ref() == Some(&keys) && DEFINITIONS.set(fresh).is_ok() {
        crate::purchase_timeline::trace(|| format!("shop definitions ready count={count}"));
    }
}

// Called before stock filtering, only if every entry would be removed.
// Never merge different catalogs, reuse a partial set or strip a shop to zero.
pub(super) unsafe fn restore(out: usize, count: usize) {
    if !recoverable(count, 0, crate::build_config::roster_career() != 0, crate::multiplayer::active()) {
        return;
    }
    let Some(source) = DEFINITIONS.get() else {
        crate::purchase_timeline::trace(|| "shop definitions unavailable; retaining stock".into());
        return;
    };
    let fresh = source.clone();
    if !names(&fresh).is_some_and(|keys| complete(&keys)) {
        return;
    }
    let target = &mut *(out as *mut Items);
    if target.len() != count || target.capacity() < count {
        return;
    }
    *target = fresh;
    crate::purchase_timeline::trace(|| format!("shop restored from {count} stock entries to {} MLBB definitions", target.len()));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshot_must_cover_every_registration_exactly_once() {
        let mut keys: Vec<_> = expected().iter().cloned().collect();
        assert_eq!(keys.len(), 185);
        assert!(complete(&keys));
        assert!(!complete(&keys[1..]));
        keys[0]=keys[1].clone();
        assert!(!complete(&keys));
        keys[0]="foreign_item".into();
        assert!(!complete(&keys));
        assert!(!complete(&[]));
    }
    #[test]
    fn never_replace_nonempty_unrecognized_or_multiplayer_catalogs() {
        for n in [30,42] { assert!(recoverable(n,0,true,false)); }
        for n in [0,29,43,185] { assert!(!recoverable(n,0,true,false)); }
        assert!(!recoverable(42,1,true,false));
        assert!(!recoverable(42,0,true,true));
        assert!(!recoverable(42,0,false,false));
    }
}
