//! Catalog filtering adapted from shirograhm’s Riot Items 1.1.1.
//! Omit the stock equipment and retain MLBB registrations, including shared keys.

use std::sync::atomic::{AtomicU64, Ordering};

use super::{catalog_name_in, install_post_hook, safe_read_u64};

// Off switch for the whole test.
pub(super) const ENABLED: bool = true;

// The catalog builder: rcx = the `Vec` out, rdx = the item settings.
const CATALOG_BUILDER_RVA: usize = 0x20df890; // 0.8.1 (0.8.0: 0x20fa140, 0.8.0-beta: 0x212f580); 17159 bytes (0.8.0: 16773)
// The 8 pushes, an instruction boundary.
const CATALOG_BUILDER_ORIG_LEN: usize = 12;
// Its first 48 bytes, unique in .text: the pushes, `sub rsp,0x368`, the frame
// pointer and the xmm spills.
const CATALOG_BUILDER_SIG: [u8; 48] = [
    0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x68,
    0x03, 0x00, 0x00, 0x48, 0x8d, 0xac, 0x24, 0x80, 0x00, 0x00, 0x00, 0x44, 0x0f, 0x29, 0x85, 0xd0,
    0x02, 0x00, 0x00, 0x0f, 0x29, 0xbd, 0xc0, 0x02, 0x00, 0x00, 0x0f, 0x29, 0xb5, 0xb0, 0x02, 0x00,
];

// The game's data items (0.8.0-beta; the same 12 in 0.8.0 and 0.8.1), by their game keys. The 30 classic items
// come from `crate::item_catalog::GAME_ITEM_NAMES`.
const DATA_ITEMS: [&str; 12] = [
    "brand_of_condemnation",
    "plague_codex",
    "shattering_glaive",
    "frostbound_plate",
    "lifeward_mantle",
    "guardians_oath",
    "pilgrims_charm",
    "novices_candle",
    "acolytes_sigil",
    "high_priests_chalice",
    "war_banner",
    "sanctuary_lantern",
];

pub(super) fn is_data_item(key: &str) -> bool {
    DATA_ITEMS.contains(&key) || (is_classic(key) && !crate::mlbb::active_key(key))
}



// The builder boxes the 30 classic `ItemSetting` fields before any
// `mod_items` entry, so the game's classic items are the catalog's first 30.
pub(super) const CLASSIC_SLOTS: u64 = 30;
pub(super) const STOCK_MAX: usize = CLASSIC_SLOTS as usize + DATA_ITEMS.len();

// Catalogs longer than this are not ours to touch (a misread length).
const CATALOG_MAX: u64 = 4096;

static INSTALLED: AtomicU64 = AtomicU64::new(0); // 0 untried, 1 installed, 2 failed
static CATALOGS: AtomicU64 = AtomicU64::new(0); // catalogs filtered
static REMOVED: AtomicU64 = AtomicU64::new(0); // entries taken out, all catalogs

// Whether catalog entry `index`, of item `key`, is one of the game's: a data
// item anywhere, a classic item only in the game's own slots.
fn denied(index: u64, key: &str) -> bool {
    DATA_ITEMS.contains(&key) || (index < CLASSIC_SLOTS && is_classic(key))
}

// The catalog holds each item's inner `key`, which for the classic items is
// their `ItemSetting` field name except Long Sword's: field `iron_blade`, key
// `ironsword` (the only such item in 0.8.0-beta).
fn is_classic(key: &str) -> bool {
    key == "ironsword"
        || crate::item_catalog::GAME_ITEM_NAMES
            .iter()
            .any(|&(_, game)| game == key)
}

pub(super) fn installed() -> bool {
    INSTALLED.load(Ordering::Acquire) == 1
}

pub(super) fn install() {
    if !ENABLED || INSTALLED.load(Ordering::Relaxed) != 0 {
        return;
    }
    let r = unsafe {
        install_post_hook(
            CATALOG_BUILDER_RVA,
            CATALOG_BUILDER_ORIG_LEN,
            &CATALOG_BUILDER_SIG,
            filter as *const () as usize,
        )
    };
    INSTALLED.store(if r.is_ok() { 1 } else { 2 }, Ordering::Relaxed);
    crate::match_builds::log("vanilla.install", || {
        format!("catalog builder @ {CATALOG_BUILDER_RVA:#x}: {r:?}")
    });
}

// After the builder: `regs[0]` is the rcx it was entered with, the `Vec` it
// has just filled.
unsafe extern "win64" fn filter(regs: *mut u64, _stack: *const u64, _caller: u64) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        if regs.is_null() {
            return;
        }
        let out = *regs as usize;
        if out < 0x10000 {
            return;
        }
        let (Some(ptr), Some(len)) = (safe_read_u64(out + 8), safe_read_u64(out + 0x10)) else {
            return;
        };
        let ptr = ptr as usize;
        if ptr < 0x10000 || len == 0 || len > CATALOG_MAX
            || out % 8 != 0 || ptr % 8 != 0
            || !safe_read_u64(out).is_some_and(|cap| cap >= len)
        {
            return;
        }
        // In order: entry `i` is read before anything is written at or past
        // it, since `kept <= i`.
        let mut kept = 0usize;
        for i in 0..len {
            let keep = match catalog_name_in(ptr, len, i) {
                Some(key) => !denied(i, &key),
                None => true,
            };
            if keep {
                if kept != i as usize {
                    let src = (ptr + i as usize * 16) as *const [u64; 2];
                    let dst = (ptr + kept * 16) as *mut [u64; 2];
                    dst.write(src.read());
                }
                kept += 1;
            }
        }
        if kept == 0 {
            // Nothing was moved. A new career can supply just the game
            // items even though an earlier builder had the full mod list.
            super::catalog_recovery::restore(out, len as usize);
            return;
        }
        if kept as u64 != len {
            ((out + 0x10) as *mut u64).write(kept as u64);
            let catalogs = CATALOGS.fetch_add(1, Ordering::Relaxed) + 1;
            REMOVED.fetch_add(len - kept as u64, Ordering::Relaxed);
            // The first few catalogs only: the builder runs per match and more.
            if catalogs <= 3 {
                crate::match_builds::log("vanilla.filter", || {
                    format!("catalog of {len}: {} vanilla item(s) taken out, {kept} left", len - kept as u64)
                });
            }
        }
        super::catalog_recovery::remember(out, kept);
    }));
}
