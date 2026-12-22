// Delayed delivery of on-hit item damage.
use mod_api_stable::*;
use std::cell::Cell;

use crate::{PROC_STAGGER_MAX_TICKS, PROC_STAGGER_STEP_TICKS};

#[derive(Clone, Copy, Debug)]
struct PendingProc {
    remaining: usize,
    target: usize,
    physical: usize,
    magic: usize,
    current_hp_physical: f64,
    current_hp_magic: f64,
    cap: usize,
}

#[derive(Clone, Copy)]
struct ProcSlot {
    target: usize,
    game: usize,
    seed: u64,
    landing_tick: usize,
}

thread_local! {
    static LAST_PROC: Cell<Option<ProcSlot>> = Cell::new(None);
}

fn reserve_landing(ctx: &mut StableSim<'_>, target: usize) -> usize {
    let now = ctx.tick();
    let earliest = now + PROC_STAGGER_STEP_TICKS;

    let landing = LAST_PROC.with(|cell| {
        let landing = match cell.get() {
            Some(prev)
                if prev.target == target
                    && prev.game == crate::heal_shield_power::game_of(ctx)
                    && prev.seed == ctx.seed()
                    && prev.landing_tick >= earliest
                    && prev.landing_tick <= earliest + PROC_STAGGER_MAX_TICKS =>
            {
                (prev.landing_tick + PROC_STAGGER_STEP_TICKS).min(earliest + PROC_STAGGER_MAX_TICKS)
            }
            _ => earliest,
        };
        cell.set(Some(ProcSlot {
            target,
            game: crate::heal_shield_power::game_of(ctx),
            seed: ctx.seed(),
            landing_tick: landing,
        }));
        landing
    });

    (landing - now).max(1)
}

// Whether `target` is still alive. Entity ids are reused slot indices with no
// generation, so the queue re-checks every tick and drops a proc the moment its
// target dies, before a stranger takes the slot.
fn target_still_valid(ctx: &StableSim<'_>, target: usize) -> bool {
    ctx.get_entity(target)
        .is_some_and(|target_ref| target_ref.is_alive())
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ProcQueue {
    pending: Vec<PendingProc>,
}

impl ProcQueue {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    // Queues a hit to land in a few ticks. Landing procs come back through
    // `on_attack` as `AttackTypeV1::Item`, so a caller that queues off an
    // `Item` hit cycles forever: gate on `attack_type` first (Serpent's Fang
    // flags its own procs instead).
    pub(crate) fn push(
        &mut self,
        ctx: &mut StableSim<'_>,
        target: usize,
        physical: usize,
        magic: usize,
    ) {
        if physical == 0 && magic == 0 {
            return;
        }
        let remaining = reserve_landing(ctx, target);
        self.pending.push(PendingProc {
            remaining,
            target,
            physical,
            magic,
            current_hp_physical: 0.,
            current_hp_magic: 0.,
            cap: usize::MAX,
        });
    }

    pub(crate) fn push_current_hp_physical(
        &mut self,
        ctx: &mut StableSim<'_>,
        target: usize,
        percent: f64,
        cap: usize,
    ) {
        let remaining = reserve_landing(ctx, target);
        self.pending.push(PendingProc {
            remaining,
            target,
            physical: 0,
            magic: 0,
            current_hp_physical: percent,
            current_hp_magic: 0.,
            cap,
        });
    }
    pub(crate) fn push_current_hp_magic(
        &mut self,
        ctx: &mut StableSim<'_>,
        target: usize,
        percent: f64,
    ) {
        let remaining = reserve_landing(ctx, target);
        self.pending.push(PendingProc {
            remaining,
            target,
            physical: 0,
            magic: 0,
            current_hp_physical: 0.,
            current_hp_magic: percent,
            cap: usize::MAX,
        });
    }
    pub(crate) fn push_physical(
        &mut self,
        ctx: &mut StableSim<'_>,
        target: usize,
        physical: usize,
    ) {
        self.push(ctx, target, physical, 0);
    }

    pub(crate) fn push_magic(&mut self, ctx: &mut StableSim<'_>, target: usize, magic: usize) {
        self.push(ctx, target, 0, magic);
    }

    // Typed on-hit payloads are queued separately: the native swing has already
    // been mitigated before item callbacks. Appending raw damage would skip armor.
    pub(crate) fn on_hit_physical(
        &mut self,
        ctx: &mut StableSim<'_>,
        target: usize,
        damage: &mut usize,
        swing: DamageTypeV1,
        is_crit: bool,
        physical: usize,
    ) {
        // The inspected 0.7.2 pipeline has already applied armor before item
        // callbacks. Appending raw on-hit damage here would bypass mitigation.
        let _ = (damage, swing, is_crit);
        self.push_physical(ctx, target, physical);
    }

    // Magic damage on-hit; see [`ProcQueue::on_hit_physical`].
    pub(crate) fn on_hit_magic(
        &mut self,
        ctx: &mut StableSim<'_>,
        target: usize,
        damage: &mut usize,
        swing: DamageTypeV1,
        is_crit: bool,
        magic: usize,
    ) {
        let _ = (damage, swing, is_crit);
        self.push_magic(ctx, target, magic);
    }

    pub(crate) fn clear(&mut self) {
        self.pending.clear();
    }

    // Lands the procs whose delay has run out. Call once per `update`.
    pub(crate) fn update(&mut self, ctx: &mut StableSim<'_>, player: usize, impact: Option<&str>) -> (usize,usize) {
        if self.pending.is_empty() {
            return (0,0);
        }
        let Some(caster) = ctx
            .get_player(player)
            .and_then(|player_ref| player_ref.champion())
            .map(|champion| champion.id())
        else {
            return (0,0);
        };
        let mut count=0;
        let mut lost=0usize;
        let mut landed = Vec::new();
        self.pending.retain_mut(|hit| {
            if !target_still_valid(ctx, hit.target) {
                return false;
            }
            hit.remaining = hit.remaining.saturating_sub(1);
            if hit.remaining > 0 {
                return true;
            }
            landed.push(*hit);
            false
        });

        let mut shown_targets = Vec::new();
        for hit in landed {
            // Still worth re-testing: an earlier proc in this same batch can
            // have killed a target that a later one also points at.
            if target_still_valid(ctx, hit.target) {
                let hp = ctx.get_entity(hit.target).map(|e| e.hp().0).unwrap_or(0);
                let physical = hit.physical
                    + ((hp as f64 * hit.current_hp_physical / 100.).round() as usize).min(hit.cap);
                let magic = hit.magic
                    + ((hp as f64 * hit.current_hp_magic / 100.).round() as usize).min(hit.cap);
                if let Some(effect) = impact {
                    if (physical != 0 || magic != 0) && !shown_targets.contains(&hit.target) {
                        crate::mlbb_vfx::play(ctx, effect, caster, hit.target);
                        shown_targets.push(hit.target);
                    }
                }
                ctx.deal_damage(caster, hit.target, physical, magic, AttackTypeV1::Item);
                // This is immediate health loss only. Ignore overkill, shields
                // and unobservable targets rather than crediting raw damage.
                if let Some(after)=ctx.get_entity(hit.target).map(|e|e.hp().0) {
                    lost=lost.saturating_add(hp.saturating_sub(after).min(physical.saturating_add(magic)));
                }
                count+=usize::from(physical!=0 || magic!=0);
            }
        }
        (count,lost)
    }
}
