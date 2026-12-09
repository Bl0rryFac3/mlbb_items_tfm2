//! Catalog filter adapted from shirograhm/riot-items-tfm2 release 1.1.0.
//! The game destroys removed item boxes. It retains ownership of the catalog backing buffer.
use std::sync::atomic::{AtomicU64, Ordering};

use super::{catalog_name_in, install_post_hook, safe_read_u64};

// The catalog builder: rcx = the `Vec` out, rdx = the item settings.
const CATALOG_BUILDER_RVA: usize = 0x20fa140; // 0.8.0 (0.8.0-beta: 0x212f580); exe2exe strict, 16773 bytes both, same SIG
// The 8 pushes, an instruction boundary.
const CATALOG_BUILDER_ORIG_LEN: usize = 12;
// Its first 48 bytes, unique in .text: the pushes, `sub rsp,0x378`, the frame
// pointer and the xmm spills.
const CATALOG_BUILDER_SIG: [u8; 48] = [
    0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x78,
    0x03, 0x00, 0x00, 0x48, 0x8d, 0xac, 0x24, 0x80, 0x00, 0x00, 0x00, 0x44, 0x0f, 0x29, 0x85, 0xe0,
    0x02, 0x00, 0x00, 0x0f, 0x29, 0xbd, 0xd0, 0x02, 0x00, 0x00, 0x0f, 0x29, 0xb5, 0xc0, 0x02, 0x00,
];

// The game's data items (0.8.0-beta; the same 12 in 0.8.0), by their game keys. The 30 classic items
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

// The builder boxes the 30 classic `ItemSetting` fields before any
// `mod_items` entry, so the game's classic items are the catalog's first 30.
const CLASSIC_SLOTS: u64 = 30;

// Catalogs longer than this are not ours to touch (a misread length).
const CATALOG_MAX: u64 = 4096;

static INSTALLED: AtomicU64 = AtomicU64::new(0); // 0 untried, 1 installed, 2 failed
static CATALOGS: AtomicU64 = AtomicU64::new(0); // catalogs filtered
static OBSERVED: AtomicU64 = AtomicU64::new(0);

// PROCESS_MEMORY_COUNTERS_EX on x64. PrivateUsage measures the entire process.
#[repr(C)]
#[derive(Default)]
struct MemoryCounters {
    size: u32,
    faults: u32,
    counters: [usize; 9],
}

#[link(name = "psapi")]
extern "system" {
    fn GetProcessMemoryInfo(process: usize, counters: *mut MemoryCounters, size: u32) -> i32;
}

fn private_bytes() -> Option<usize> {
    let size = core::mem::size_of::<MemoryCounters>() as u32;
    let mut memory = MemoryCounters { size, ..Default::default() };
    let ok = unsafe { GetProcessMemoryInfo(super::GetCurrentProcess(), &mut memory, size) };
    (ok != 0).then_some(memory.counters[8])
}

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

// The game calls this with RCX pointing to its {cap, ptr, len} header,
// then separately frees the outer buffer. Only the entries are destroyed.
const DROP_ENTRIES_RVA: usize = 0x171cf0;

fn verified_drop_entries() -> bool {
    let mut bytes = Vec::new();
    let address = super::exe_base_addr() + DROP_ENTRIES_RVA;
    if !unsafe { super::safe_read_bytes(address, 192, &mut bytes) } {
        return false;
    }
    bytes.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    }) == 0xc0e3fa872d378585
}

pub(crate) fn install() {
    if super::exe_path().and_then(|p| std::fs::metadata(p).ok()).map(|m| m.len()) != Some(103_913_984) {
        crate::hook::build_status("vanilla.install", "unrecognized executable size".into());
        return;
    }
    if INSTALLED.load(Ordering::Relaxed) != 0 {
        return;
    }
    // Standalone catalog builds skip tactics_init, which normally enables
    // guarded reads. Without this every callback returns before inspecting len.
    super::seh_install();
    if !verified_drop_entries() {
        crate::hook::build_status("vanilla.install", "catalog destruction routine mismatch".into());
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
    crate::hook::build_status("vanilla.install", format!("catalog builder @ {CATALOG_BUILDER_RVA:#x}: {r:?}"));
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
        if ptr < 0x10000 || len == 0 || len > CATALOG_MAX {
            return;
        }
        // In order: entry `i` is read before anything is written at or past
        // it, since `kept <= i`.
        let keys: Vec<_> = (0..len).map(|i| catalog_name_in(ptr, len, i)).collect();
        if OBSERVED.fetch_add(1, Ordering::Relaxed) < 3 {
            let stock = keys.iter().take(3).collect::<Vec<_>>();
            let extras = keys.iter().skip(30).take(4).collect::<Vec<_>>();
            crate::hook::build_status("vanilla.observe", format!("{len} entries; first={stock:?}, additional={extras:?}"));
        }
        if !keys.iter().flatten().any(|key| crate::mlbb::active_key(key)) {
            return;
        }
        let classic_count = keys.iter().take(CLASSIC_SLOTS as usize)
            .flatten().filter(|key| is_classic(key)).count();
        if classic_count != CLASSIC_SLOTS as usize {
            crate::hook::build_status("vanilla.layout", format!("expected 30 classic items, found {classic_count}"));
            return;
        }
        // Reserve before moving ownership. After compaction the game's vector
        // owns only its prefix and this temporary buffer owns the removed boxes.
        let mut removed = Vec::<[u64; 2]>::with_capacity(len as usize);
        let mut kept = 0usize;
        for i in 0..len {
            let keep = match keys[i as usize].as_deref() {
                Some(key) => !denied(i, key),
                None => true,
            };
            if keep {
                if kept != i as usize {
                    let src = (ptr + i as usize * 16) as *const [u64; 2];
                    let dst = (ptr + kept * 16) as *mut [u64; 2];
                    dst.write(src.read());
                }
                kept += 1;
            } else {
                removed.push(((ptr + i as usize * 16) as *const [u64; 2]).read());
            }
        }
        if kept as u64 != len {
            ((out + 0x10) as *mut u64).write(kept as u64);
            let drop_entries: unsafe extern "win64" fn(*const [usize; 3]) =
                core::mem::transmute(super::exe_base_addr() + DROP_ENTRIES_RVA);
            drop_entries(&[removed.capacity(), removed.as_ptr() as usize, removed.len()]);
            let catalogs = CATALOGS.fetch_add(1, Ordering::Relaxed) + 1;
            if catalogs == 1 {
                let after: Vec<_> = (0..kept).map(|i| catalog_name_in(ptr, kept as u64, i as u64)).collect();
                crate::hook::build_status("vanilla.before", format!("{keys:?}"));
                crate::hook::build_status("vanilla.after", format!("{after:?}"));
            }
            // The first few catalogs only: the builder runs per match and more.
            if catalogs <= 3 || catalogs.is_power_of_two() {
                crate::hook::build_status("vanilla.filter", format!("catalog {catalogs}: {len} entries, {} vanilla removed, {kept} retained, private_bytes={:?}", len - kept as u64, private_bytes()));
            }
        }
    }));
}
