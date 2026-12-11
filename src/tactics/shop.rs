//! TFM2 0.8.0 native shop integration. The game owns every transaction.
//! Only the location branch changes for field buying. Separate taps observe
//! the debit followed by the successful inventory write on each shop path.

use std::{cell::{Cell, RefCell}, collections::HashMap, sync::atomic::{AtomicBool, Ordering}};

use super::{
    exe_base_addr, readable, rd_u64, safe_read_u64, safe_read_bytes, catalog_name_in,
    GetCurrentProcess, FlushInstructionCache, VirtualAlloc, VirtualProtect,
    O_ATHLETE_BUILD_LEN, O_ATHLETE_BUILD_PTR, O_ATHLETE_CHAMP_LEN, O_ATHLETE_CHAMP_PTR,
    O_ATHLETE_GOLD, O_ATHLETE_ID, O_ATHLETE_ITEMS_LEN, O_ATHLETE_ITEMS_PTR,
    O_ATHLETE_POS, O_ATHLETE_TEAM, O_PROVIDER_SEED,
};

const LOCATION: usize = 0x1c3d86c;
const SKIP_ATHLETE: usize = 0x1c3d6b8;
const LOCATION_BYTES: &[u8] = &[
    0x48, 0x8b, 0x90, 0xe0, 0x06, 0x00, 0x00, 0x48, 0x3b, 0x94, 0x0d, 0xe0, 0x58, 0x00, 0x00,
    0x0f, 0x82, 0x37, 0xfe, 0xff, 0xff, 0x48, 0x3b, 0x94, 0x0d, 0xf0, 0x58, 0x00, 0x00,
    0x0f, 0x87, 0x29, 0xfe, 0xff, 0xff, 0x48, 0x01, 0xe9, 0x48, 0x81, 0xc1, 0xe0, 0x58, 0x00,
    0x00, 0x48, 0x8b, 0x80, 0xe8, 0x06, 0x00, 0x00, 0x48, 0x3b, 0x41, 0x08, 0x0f, 0x82, 0x0e,
    0xfe, 0xff, 0xff, 0x48, 0x3b, 0x41, 0x18, 0x0f, 0x87, 0x04, 0xfe, 0xff, 0xff,
];
const UPGRADE_DEBIT: (usize, &[u8]) = (0x1c3dac6, &[
    0x48, 0x29, 0x87, 0xa8, 0x09, 0x00, 0x00, 0x48, 0x8b, 0x97, 0x38, 0x03, 0x00, 0x00,
]);
const ITEM_DEBIT: (usize, &[u8]) = (0x1c3e14d, &[
    0x49, 0x29, 0x86, 0xa8, 0x09, 0x00, 0x00, 0x48, 0x8b, 0x0e, 0x48, 0x8b, 0x46, 0x08,
]);
const UPGRADE_COMMIT: (usize, &[u8]) = (0x1c3dd4f, &[
    0x48, 0x8b, 0x8d, 0xf0, 0x5f, 0x00, 0x00, 0x48, 0x89, 0x01, 0x48, 0x8b, 0x85, 0xd8, 0x5f,
    0x00, 0x00, 0x48, 0x89, 0x41, 0x08,
]);
const ITEM_COMMIT: (usize, &[u8]) = (0x1c3e21e, &[
    0x48, 0x89, 0xb7, 0x38, 0x03, 0x00, 0x00, 0x48, 0x8b, 0xb7, 0x50, 0x03, 0x00, 0x00,
]);

// run_tick's frame slots, verified alongside the shop instructions.
// RDX at run_tick entry is the provider data. R8 has its vtable.
const FRAME_PROVIDER: usize = 0x60a0;
const FRAME_ATHLETE: usize = 0x6078;
const MAX_SLOTS: usize = 8;
static AVAILABLE: AtomicBool = AtomicBool::new(false);
static RECORDING: AtomicBool = AtomicBool::new(false);

pub(crate) fn available() -> bool {
    AVAILABLE.load(Ordering::Acquire)
}

#[derive(PartialEq)]
struct Attempt {
    gold: u64,
    pins: u64,
    target_count: usize,
    targets: [u64; MAX_SLOTS],
    owned_count: usize,
    owned: [[u64; 2]; MAX_SLOTS],
}
#[derive(Default)]
struct Attempts {
    seed: u64,
    players: HashMap<usize, Attempt>,
}
struct Debit {
    frame: usize,
    seed: u64,
    athlete: usize,
    key: String,
    gold: u32,
    field: bool,
}

thread_local! {
    static ATTEMPTS: RefCell<Attempts> = RefCell::new(Attempts::default());
    static FIELD: Cell<Option<(u64, usize, u32)>> = const { Cell::new(None) };
    static DEBIT: RefCell<Option<Debit>> = const { RefCell::new(None) };
}

unsafe fn seed(frame: usize) -> u64 {
    let provider = rd_u64(frame + FRAME_PROVIDER) as usize;
    if provider < 0x10000 { return 0; }
    rd_u64(provider + O_PROVIDER_SEED)
}

// This is called only after the native rectangle check rejects a living
// champion. The frame and vectors are owned by this simulation thread.
unsafe extern "win64" fn allow_field(frame: usize) -> u64 {
    let seed = seed(frame);
    let Some(tick) = crate::purchase_timeline::local_tick(seed) else { return 0 };
    if !crate::shop_mode::allow(seed) {
        return 0;
    }
    let athlete = rd_u64(frame + FRAME_ATHLETE) as usize;
    let gold = rd_u64(athlete + O_ATHLETE_GOLD);
    let target_count = rd_u64(athlete + O_ATHLETE_BUILD_LEN) as usize;
    let owned_count = rd_u64(athlete + O_ATHLETE_ITEMS_LEN) as usize;
    if gold == 0 || target_count == 0 || target_count > MAX_SLOTS || owned_count > MAX_SLOTS {
        return 0;
    }
    let build = rd_u64(athlete + O_ATHLETE_BUILD_PTR) as usize;
    let items = rd_u64(athlete + O_ATHLETE_ITEMS_PTR) as usize;
    let attempt = Attempt {
        gold,
        pins: crate::build_config::pins_generation(),
        target_count,
        targets: std::array::from_fn(|i| if i < target_count { rd_u64(build + i * 8) } else { 0 }),
        owned_count,
        owned: std::array::from_fn(|i| {
            if i < owned_count {
                [rd_u64(items + i * 16), rd_u64(items + i * 16 + 8)]
            } else {
                [0, 0]
            }
        }),
    };
    let allowed = ATTEMPTS.with(|attempts| {
        let mut attempts = attempts.borrow_mut();
        if attempts.seed != seed {
            attempts.seed = seed;
            attempts.players.clear();
        }
        if attempts.players.get(&athlete) == Some(&attempt) {
            return false;
        }
        attempts.players.insert(athlete, attempt);
        true
    });
    if allowed {
        FIELD.with(|slot| slot.set(Some((seed, athlete, tick))));
    }
    u64::from(allowed)
}

unsafe extern "win64" fn note_debit(frame: usize, item: usize, price: usize, athlete: usize) {
    if !RECORDING.load(Ordering::Relaxed) {
        return;
    }
    let seed = seed(frame);
    let debit = (|| {
        let tick = crate::purchase_timeline::local_tick(seed);
        crate::purchase_timeline::trace(|| format!("debit seed={seed} price={price} tick={tick:?} athlete={athlete:x}"));
        let tick = tick?;
        let key = catalog_name_in(item, 1, 0)?;
        let gold = u32::try_from(price).ok()?;
        let field = FIELD.with(|slot| slot.replace(None)) == Some((seed, athlete, tick));
        Some(Debit { frame, seed, athlete, key, gold, field })
    })();
    DEBIT.with(|slot| *slot.borrow_mut() = debit);
}

unsafe fn commit(frame: usize, athlete: usize, upgrade: bool) {
    let Some(debit) = DEBIT.with(|slot| slot.borrow_mut().take()) else { return };
    if debit.frame != frame || debit.athlete != athlete {
        crate::purchase_timeline::trace(|| format!("commit mismatch seed={} player={athlete:x} expected={:x}", debit.seed, debit.athlete));
        return;
    }
    crate::purchase_timeline::trace(|| format!("commit seed={} item={} price={} field={}", debit.seed, debit.key, debit.gold, debit.field));
    let ptr = rd_u64(athlete + O_ATHLETE_CHAMP_PTR) as usize;
    let len = rd_u64(athlete + O_ATHLETE_CHAMP_LEN) as usize;
    let mut bytes = Vec::new();
    if !(1..=96).contains(&len) || !safe_read_bytes(ptr, len, &mut bytes) {
        return;
    }
    crate::purchase_timeline::record(debit.seed, crate::purchase_timeline::Purchase {
        tick: 0,
        athlete: rd_u64(athlete + O_ATHLETE_ID),
        side: rd_u64(athlete + O_ATHLETE_TEAM) as u8,
        lane: (rd_u64(athlete + O_ATHLETE_POS) & 0xff) as u8,
        champion: String::from_utf8_lossy(&bytes).into_owned(),
        item: debit.key,
        gold: debit.gold,
        upgrade,
        field: debit.field,
    });
}

unsafe extern "win64" fn commit_item(frame: usize, athlete: usize) { commit(frame, athlete, false); }
unsafe extern "win64" fn commit_upgrade(frame: usize, athlete: usize) { commit(frame, athlete, true); }

fn jump(code: &mut Vec<u8>, target: usize) {
    code.extend_from_slice(&[0xff, 0x25, 0, 0, 0, 0]); // jmp qword ptr [rip]
    code.extend_from_slice(&target.to_le_bytes());
}

fn call_with_saved_registers(code: &mut Vec<u8>, args: &[u8], callee: usize, return_bool: bool) {
    // Mid-function, after run_tick's aligned prologue. Save flags, every
    // volatile register and XMM0–5, and provide the Win64 shadow space.
    code.extend_from_slice(&[0x9c, 0x50, 0x51, 0x52, 0x41, 0x50, 0x41, 0x51, 0x41, 0x52, 0x41, 0x53]);
    code.extend_from_slice(&[0x48, 0x81, 0xec, 0x80, 0, 0, 0]); // sub rsp, 128
    for register in 0..6 {
        code.extend_from_slice(&[0xf3, 0x0f, 0x7f, 0x44 | register << 3, 0x24, 0x20 + register * 16]);
    }
    code.extend_from_slice(args);
    code.extend_from_slice(&[0x48, 0xb8]);
    code.extend_from_slice(&callee.to_le_bytes());
    code.extend_from_slice(&[0xff, 0xd0]);
    if return_bool {
        code.extend_from_slice(&[0x48, 0x89, 0x84, 0x24, 0xb0, 0, 0, 0]); // saved RAX
    }
    for register in 0..6 {
        code.extend_from_slice(&[0xf3, 0x0f, 0x6f, 0x44 | register << 3, 0x24, 0x20 + register * 16]);
    }
    code.extend_from_slice(&[0x48, 0x81, 0xc4, 0x80, 0, 0, 0]);
    code.extend_from_slice(&[0x41, 0x5b, 0x41, 0x5a, 0x41, 0x59, 0x41, 0x58, 0x5a, 0x59, 0x58, 0x9d]);
}

unsafe fn matches(rva: usize, signature: &[u8]) -> bool {
    let site = exe_base_addr() + rva;
    readable(site, signature.len()) && core::slice::from_raw_parts(site as *const u8, signature.len()) == signature
}

unsafe fn patch(rva: usize, signature: &[u8], stub: &[u8]) -> bool {
    const RW: u32 = 0x04;
    const RX: u32 = 0x20;
    const RWX: u32 = 0x40;
    let site = exe_base_addr() + rva;
    if signature.len() < 14 || !matches(rva, signature) {
        return false;
    }

    let addr = VirtualAlloc(0, stub.len(), 0x3000, RW);
    if addr == 0 {
        return false;
    }
    core::ptr::copy_nonoverlapping(stub.as_ptr(), addr as *mut u8, stub.len());
    let mut prev = 0;
    if VirtualProtect(addr, stub.len(), RX, &mut prev) == 0 {
        return false;
    }
    FlushInstructionCache(GetCurrentProcess(), addr, stub.len());
    let mut bytes = Vec::new();
    jump(&mut bytes, addr);
    bytes.resize(signature.len(), 0x90);
    if VirtualProtect(site, signature.len(), RWX, &mut prev) == 0 {
        return false;
    }
    core::ptr::copy_nonoverlapping(bytes.as_ptr(), site as *mut u8, bytes.len());
    VirtualProtect(site, signature.len(), prev, &mut prev);
    FlushInstructionCache(GetCurrentProcess(), site, signature.len());
    true
}

unsafe fn install_location() -> bool {
    let base = exe_base_addr();
    let allowed = base + LOCATION + LOCATION_BYTES.len();
    let mut stub = LOCATION_BYTES.to_vec();
    jump(&mut stub, allowed);
    let rejected = stub.len();
    // Point the original four out-of-fountain branches to the optional path.
    for branch in [15, 29, 56, 66] {
        let after = branch + 6;
        let delta = (rejected - after) as i32;
        stub[branch + 2..after].copy_from_slice(&delta.to_le_bytes());
    }
    // RAX is dead on both destinations. A default-career fast exit avoids
    // the Rust call entirely until this process has an Anywhere set.
    stub.extend_from_slice(&[0x48, 0xb8]);
    stub.extend_from_slice(&(crate::shop_mode::anywhere_flag() as usize).to_le_bytes());
    stub.extend_from_slice(&[0x80, 0x38, 0, 0x75, 14]); // cmp byte ptr [rax], 0; jne call
    jump(&mut stub, base + SKIP_ATHLETE);
    call_with_saved_registers(&mut stub, &[0x48, 0x89, 0xe9], allow_field as *const () as usize, true);
    stub.extend_from_slice(&[0x84, 0xc0, 0x74, 14]); // test al, al; je denied
    jump(&mut stub, allowed);
    jump(&mut stub, base + SKIP_ATHLETE);
    patch(LOCATION, LOCATION_BYTES, &stub)
}

unsafe fn tap(site: (usize, &[u8]), args: &[u8], callback: usize, before: bool) -> bool {
    let (rva, signature) = site;
    let mut stub = Vec::new();
    if !before {
        stub.extend_from_slice(signature);
    }
    call_with_saved_registers(&mut stub, args, callback, false);
    if before {
        stub.extend_from_slice(signature);
    }
    jump(&mut stub, exe_base_addr() + rva + signature.len());
    patch(rva, signature, &stub)
}

pub(super) fn install() {
    let location = unsafe { install_location() };
    AVAILABLE.store(location, Ordering::Release);
    let recording = unsafe {
        [UPGRADE_DEBIT, ITEM_DEBIT, UPGRADE_COMMIT, ITEM_COMMIT].into_iter().all(|(site, bytes)| matches(site, bytes))
            // mov rcx, rbp; mov r8, rax; mov rdx, rbx/rsi; mov r9, rdi/r14
            && tap(UPGRADE_DEBIT, &[0x48,0x89,0xe9,0x49,0x89,0xc0,0x48,0x89,0xda,0x49,0x89,0xf9], note_debit as *const () as usize, true)
            && tap(ITEM_DEBIT, &[0x48,0x89,0xe9,0x49,0x89,0xc0,0x48,0x89,0xf2,0x4d,0x89,0xf1], note_debit as *const () as usize, true)
            // mov rcx, rbp; mov rdx, rdi
            && tap(UPGRADE_COMMIT, &[0x48,0x89,0xe9,0x48,0x89,0xfa], commit_upgrade as *const () as usize, false)
            && tap(ITEM_COMMIT, &[0x48,0x89,0xe9,0x48,0x89,0xfa], commit_item as *const () as usize, false)
    };
    RECORDING.store(recording, Ordering::Release);
    crate::hook::build_status("shop", format!("field purchases={location}, receipt recording={recording}"));
}
