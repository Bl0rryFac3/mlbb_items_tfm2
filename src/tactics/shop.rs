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
    target_count: usize,
    targets: [u64; MAX_SLOTS],
    owned_count: usize,
}
#[derive(Default)]
struct Attempts {
    seed: u64,
    players: HashMap<u64, Attempt>,
}

impl Attempts {
    // Replay snapshots can relocate both the athlete and every boxed item.
    // A new allocation is not a new shop decision. In-place upgrades are
    // explicitly invalidated by the native commit below, including at base.
    fn changed(&mut self, seed: u64, id: u64, attempt: Attempt) -> bool {
        if self.seed != seed {
            self.seed = seed;
            self.players.clear();
        }
        if self.players.get(&id) == Some(&attempt) {
            return false;
        }
        self.players.insert(id, attempt);
        true
    }

    fn committed(&mut self, seed: u64, id: u64) {
        if self.seed == seed {
            self.players.remove(&id);
        }
    }
}
struct Debit {
    frame: usize,
    seed: u64,
    athlete: usize,
    key: String,
    gold: u32,
    field: bool,
    sale: Option<crate::swaps::Sale>,
}

thread_local! {
    static ATTEMPTS: RefCell<Attempts> = RefCell::new(Attempts::default());
    static FIELD: Cell<Option<(u64, usize, u32)>> = const { Cell::new(None) };
    static OFFER: RefCell<Option<(usize, usize, usize, crate::swaps::Proposal)>> = const { RefCell::new(None) };
    static DEBIT: RefCell<Option<Debit>> = const { RefCell::new(None) };
}

pub(crate) fn expire_offer() {
    OFFER.with(|slot| { slot.borrow_mut().take(); });
}

unsafe fn accepts_pins(seed: u64, athlete: usize) -> bool {
    !crate::build_config::own_team_only_enabled()
        || crate::build_config::is_test_match(seed)
        || super::pin_owner(athlete).is_some()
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
    let id = rd_u64(athlete + O_ATHLETE_ID);
    let attempt = Attempt {
        gold,
        target_count,
        targets: std::array::from_fn(|i| if i < target_count { rd_u64(build + i * 8) } else { 0 }),
        owned_count,
    };
    let changed = ATTEMPTS.with(|attempts| attempts.borrow_mut().changed(seed,id,attempt));
    let allowed = changed || (owned_count == 6 && crate::swaps::active()
        && seat(athlete).and_then(|s| crate::swaps::offer(seed,s,true)).is_some());
    if allowed {
        let receipt = shop_tick(seed).map(|tick| (seed, athlete, tick));
        FIELD.with(|slot| slot.set(receipt));
    }
    u64::from(allowed)
}

pub(crate) fn start_set() {
    FIELD.with(|slot| slot.set(None));
    DEBIT.with(|slot| *slot.borrow_mut() = None);
    OFFER.with(|slot| *slot.borrow_mut() = None);
    ATTEMPTS.with(|a| a.borrow_mut().players.clear());
}

fn shop_tick(seed:u64) -> Option<u32> {
    crate::purchase_timeline::local_tick(seed).or_else(||crate::swaps::local_tick(seed))
}

unsafe fn seat(athlete:usize) -> Option<usize> {
    let side=rd_u64(athlete+O_ATHLETE_TEAM) as usize;
    let lane=(rd_u64(athlete+O_ATHLETE_POS)&0xffff_ffff) as usize;
    if side<2 && lane<5 { Some(side*5+lane) } else { None }
}

unsafe extern "win64" fn note_debit(frame: usize, item: usize, price: usize, athlete: usize) -> usize {
    if !RECORDING.load(Ordering::Relaxed) {
        return price;
    }
    let seed = seed(frame);
    let debit = (|| {
        let tick = shop_tick(seed);
        if OFFER.with(|o| o.borrow().is_some()) { crate::purchase_timeline::trace(|| format!("exchange debit seed={seed} price={price} tick={tick:?}")); }
        let tick = tick?;
        let proposal=OFFER.with(|pending|pending.borrow_mut().take())
            .filter(|(f,a,i,_)| (*f,*a,*i)==(frame,athlete,item)).map(|(_,_,_,p)|p);
        let (key,gold,sale)=match proposal {
            Some(p) => {
                crate::swaps::trading(true);
                let charge=p.charge();
                (p.target,charge,Some(p.sale))
            }
            None=>(catalog_name_in(item, 1, 0)?,u32::try_from(price).ok()?,None)
        };
        let field = FIELD.with(|slot| slot.replace(None)) == Some((seed, athlete, tick));
        Some(Debit { frame, seed, athlete, key, gold, field, sale })
    })();
    let amount=debit.as_ref().map_or(price,|d|d.gold as usize);
    DEBIT.with(|slot| *slot.borrow_mut() = debit);
    amount
}

unsafe fn commit(frame: usize, athlete: usize, upgrade: bool) {
    crate::swaps::trading(false);
    let Some(debit) = DEBIT.with(|slot| slot.borrow_mut().take()) else { return };
    if debit.frame != frame || debit.athlete != athlete {
        crate::purchase_timeline::trace(|| format!("commit mismatch seed={} player={athlete:x} expected={:x}", debit.seed, debit.athlete));
        return;
    }

    ATTEMPTS.with(|a| a.borrow_mut().committed(debit.seed, rd_u64(athlete + O_ATHLETE_ID)));
    if crate::swaps::active() {
        if let Some(seat)=seat(athlete) {
            let slot=if upgrade {rd_u64(frame+0x6090)} else {rd_u64(athlete+O_ATHLETE_ITEMS_LEN).saturating_sub(1)};
            crate::swaps::paid(debit.seed,seat,slot as usize,upgrade,debit.gold,debit.sale.as_ref(),accepts_pins(debit.seed,athlete));
            if let Some(sale)=debit.sale.as_ref() {
                crate::purchase_timeline::trace(||format!("swap seed={} seat={} slot={} {} -> {} net={} balance={} field={} reason={}",
                    debit.seed,seat,slot,sale.sold,debit.key,debit.gold,rd_u64(athlete+O_ATHLETE_GOLD),debit.field,sale.reason));
            }
        }
    }
    let ptr = rd_u64(athlete + O_ATHLETE_CHAMP_PTR) as usize;
    let len = rd_u64(athlete + O_ATHLETE_CHAMP_LEN) as usize;
    let mut bytes = Vec::new();
    if !(1..=96).contains(&len) || !safe_read_bytes(ptr, len, &mut bytes) {
        return;
    }
    crate::strategy::receipt(debit.seed,athlete,rd_u64(athlete+O_ATHLETE_TEAM) as u8,
        (rd_u64(athlete+O_ATHLETE_POS)&0xff) as u8,&debit.key,
        !upgrade && debit.sale.is_none() && rd_u64(athlete+O_ATHLETE_ITEMS_LEN)==4);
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
        sale: debit.sale,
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
    call_with_saved_registers(&mut stub, args, callback, rva == UPGRADE_DEBIT.0);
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
    let swaps = recording && location && unsafe { install_swaps() };
    SWAP_READY.store(swaps, Ordering::Release);
    crate::hook::build_status("swaps", format!("native exchange={swaps}"));
    crate::hook::build_status("shop", format!("field purchases={location}, receipt recording={recording}"));
}

// The engine asks for upgrades first. Only consider an exchange when it
// declined that request, before it considers opening another slot.
const NO_UPGRADE: (usize,&[u8])=(0x1c3dee6,&[
    0x48,0x8b,0x4e,0xf0,0x48,0x8b,0x46,0xf8,0x48,0x8b,0x80,0x80,0,0,0
]);
const PAY_UPGRADE: (usize,&[u8])=(0x1c3da48,&[
    0x48,0x8b,0x85,0x78,0x60,0,0,0x48,0x8b,0xb0,0xa8,0x09,0,0
]);
// The ordinary upgrade checks the catalog step price. An exchange has
// already checked the wallet against the full route minus its refund.
// Enter at the shared payment path. Keep the native upgrade check for all
// ordinary transactions and decline swaps if this continuation changes.
const PAY_EXCHANGE: (usize,&[u8])=(0x1c3da7b,&[
    0xc6,0x85,0xb7,0x60,0,0,0,0xc6,0x85,0xb6,0x60,0,0,1
]);
static SWAP_READY:AtomicBool=AtomicBool::new(false);
pub(crate) fn swaps_available()->bool {SWAP_READY.load(Ordering::Acquire)}

// Recheck the equipped items, pins and wallet at the actual shop window.
// No writes to equipped item objects. The host owns removal, cloning,
// on_upgrade, on_spawn, stat refresh, and destruction of the old instance.
unsafe fn trade(frame:usize)->Option<usize> {
    let athlete=rd_u64(frame+FRAME_ATHLETE) as usize;
    if rd_u64(athlete+O_ATHLETE_ITEMS_LEN)!=6 {return None}
    let seed=seed(frame);
    let tick=shop_tick(seed)?;
    let field=FIELD.with(|slot|slot.get()==Some((seed,athlete,tick)));
    let idx=seat(athlete)?;
    crate::swaps::shop_visit(seed,idx,tick as usize,field,rd_u64(athlete+O_ATHLETE_ID));
    let proposal=crate::swaps::offer(seed,idx,field)?;
    let slot=proposal.slot;
    if slot>=6 || proposal.items.len()!=6 || proposal.items[slot]!=proposal.sale.sold ||
        rd_u64(athlete+O_ATHLETE_GOLD)<u64::from(proposal.charge()) {return None}
    let items=safe_read_u64(athlete+O_ATHLETE_ITEMS_PTR)? as usize;
    for (j,key) in proposal.items.iter().enumerate() {
        if catalog_name_in(items,6,j as u64)?!=*key {return None}
    }
    let (ptr,build)=super::read_build(athlete)?;
    if build.len()!=6 || (super::control_enabled() &&
        super::control_picks([seed,rd_u64(athlete+O_ATHLETE_ID),ptr],6,&build)&(1<<slot)!=0) {return None}
    let mut chars=[0;super::CHAMP_NAME_MAX];
    let len=super::athlete_champion(athlete,&mut chars)?;
    let champ=std::str::from_utf8(&chars[..len]).ok()?;
    let _scope = crate::jungle_mode::scope(seed);
    let pins=crate::swaps::pins_for(accepts_pins(seed,athlete),champ,super::athlete_lane(athlete)?);
    if crate::swaps::protected(&proposal.items,&pins)&(1<<slot)!=0 {return None}
    let catalog=safe_read_u64(frame+0x5fc0)? as usize;
    let data=safe_read_u64(catalog+8)? as usize;
    let count=safe_read_u64(catalog+16)?;
    if !(1..=4096).contains(&count) {return None}
    for (index,&target) in build.iter().enumerate() {
        if catalog_name_in(data,count,target)?!=proposal.items[index] {return None}
    }
    let target=super::route_index_of(data,count,&proposal.target)?;
    if !crate::mlbb::active_key(&proposal.target) || build.contains(&target) {return None}
    let entry=data+16*target as usize;
    crate::purchase_timeline::trace(||format!("exchange accepted seed={seed} tick={tick} slot={slot} target={} before={} net={}",proposal.target,rd_u64(athlete+O_ATHLETE_GOLD),proposal.charge()));
    OFFER.with(|pending| *pending.borrow_mut()=Some((frame,athlete,entry,proposal)));
    super::wr_u64(frame+0x6090,slot as u64);
    Some(entry)
}

unsafe extern "win64" fn exchange(frame:usize)->usize {
    std::panic::catch_unwind(||trade(frame)).ok().flatten().unwrap_or(0)
}

unsafe fn install_swaps()->bool {
    if !matches(PAY_UPGRADE.0,PAY_UPGRADE.1) || !matches(PAY_EXCHANGE.0,PAY_EXCHANGE.1) {return false}
    let base=exe_base_addr();
    let mut stub=vec![0x48,0xb8];
    stub.extend_from_slice(&(crate::swaps::active_flag() as usize).to_le_bytes());
    stub.extend_from_slice(&[0x80,0x38,0,0x0f,0x84]);
    let skip=stub.len();
    stub.extend_from_slice(&[0;4]);
    call_with_saved_registers(&mut stub,&[0x48,0x89,0xe9],exchange as *const () as usize,true);
    stub.extend_from_slice(&[0x48,0x85,0xc0,0x74,28]); // no offer -> normal shop
    // RBX points to the selected item, R13 is the slot's byte offset.
    stub.extend_from_slice(&[0x48,0x89,0xc3,0x4c,0x8b,0xad,0x90,0x60,0,0,0x49,0xc1,0xe5,4]);
    jump(&mut stub,base+PAY_EXCHANGE.0);
    let delta=(stub.len()-skip-4) as i32;
    stub[skip..skip+4].copy_from_slice(&delta.to_le_bytes());
    stub.extend_from_slice(NO_UPGRADE.1);
    jump(&mut stub,base+NO_UPGRADE.0+NO_UPGRADE.1.len());
    patch(NO_UPGRADE.0,NO_UPGRADE.1,&stub)
}

#[cfg(test)]
mod field_tests {
    use super::{Attempts, Attempt, MAX_SLOTS};

    fn row(gold:u64, target:u64) -> Attempt {
        Attempt { gold, target_count: 6, targets: [target; MAX_SLOTS], owned_count: 1 }
    }

    #[test]
    fn unchanged_snapshot_does_not_reenter_the_field_shop() {
        let mut a=Attempts::default();
        assert!(a.changed(2, 9, row(171, 10)));
        assert!(!a.changed(2, 9, row(171, 10)));
        assert!(a.changed(2, 10, row(171, 10)));
        assert!(a.changed(2, 9, row(172, 10)));
        assert!(a.changed(2, 9, row(172, 20)));
        assert!(!a.changed(2, 9, row(172, 20)));
        a.committed(2,9);
        assert!(a.changed(2, 9, row(172, 20)));
        assert!(a.changed(3, 9, row(172, 20)));
    }
}
