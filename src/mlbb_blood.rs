//! Blood Wings owns its shield layer; unrelated shields never drive Guard.
use crate::tactics::heal_shield::{blood_shield, refill_blood_shield, BLOOD_SHIELD_DURATION};
use crate::{refresh_buff, ticks};
use mod_api_stable::*;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Default)]
struct Guard {
    amount: usize,
    initialized: bool,
    recharge_at: Option<usize>,
    burst_until: usize,
    // Accepted Crown only. This holds the actual persistent Guard, never
    // the sum of other temporary shields on the champion.
    frozen: Option<(usize, usize, usize)>,
}
impl Guard {
    fn frozen_debit(&mut self, now: usize, amount: usize, held: bool) -> Option<usize> {
        let (start, end, floor) = self.frozen?;
        // On the activation tick the host accepts banish before changing
        // targetability. The two item callbacks may run in either order.
        if now == start && !held {
            return None;
        }
        if !held || now >= end {
            self.frozen = None;
            return None;
        }
        self.frozen = Some((start, end, floor.max(amount)));
        (amount < floor).then_some(floor)
    }

    fn observe(&mut self, now: usize, amount: usize, recharge: usize, burst: usize) -> bool {
        if self.initialized && amount < self.amount {
            self.recharge_at = Some(now + recharge);
            if amount == 0 {
                self.burst_until = now + burst;
            }
        }
        self.amount = amount;
        !self.initialized || self.recharge_at.is_some_and(|at| now >= at)
    }
    fn granted(&mut self, amount: usize) {
        if let Some((_, _, floor)) = self.frozen.as_mut() {
            *floor = amount;
        }
        self.initialized = true;
        self.amount = amount;
        self.recharge_at = None;
    }
}
thread_local! {static GUARDS: RefCell<HashMap<(usize,u64,usize),Guard>> = RefCell::new(HashMap::new());}
const SPEED: &str = "mlbb_blood_wings_guard";
pub(super) fn reset(ctx: &StableSim<'_>) {
    let game = crate::heal_shield_power::game_of(ctx);
    GUARDS.with(|g| g.borrow_mut().retain(|(id, _, _), _| *id != game));
}
pub(super) fn cleanup(ctx: &mut StableSim<'_>) {
    let game = crate::heal_shield_power::game_of(ctx);
    let gone = GUARDS.with(|guards| {
        let guards = guards.borrow();
        guards
            .keys()
            .filter(|(id, seed, entity)| {
                *id == game
                    && *seed == ctx.seed()
                    && (!ctx.get_entity(*entity).is_some_and(|e| e.is_alive())
                        || !super::rules::inventory(ctx, *entity)
                            .iter()
                            .any(|k| super::rules::base(k) == "blood_wings"))
            })
            .copied()
            .collect::<Vec<_>>()
    });
    for scope in gone {
        blood_shield(game, scope.2, true);
        ctx.entity_remove_buff(scope.2, SPEED);
        GUARDS.with(|g| {
            g.borrow_mut().remove(&scope);
        });
    }
}
pub(super) fn freeze(ctx: &StableSim<'_>, entity: usize, until: usize) {
    let game = crate::heal_shield_power::game_of(ctx);
    let key = (game, ctx.seed(), entity);
    GUARDS.with(|guards| {
        if let Some(guard) = guards.borrow_mut().get_mut(&key) {
            // Snapshot after the triggering hit, including any legitimate
            // partial break. Do not refill an already broken shield.
            guard.frozen = blood_shield(game, entity, false).map(|actual| (ctx.tick(), until, actual));
        }
    });
}

pub(super) fn update(ctx: &mut StableSim<'_>, entity: usize, capacity: usize) {
    let game = crate::heal_shield_power::game_of(ctx);
    let Some(mut amount) = blood_shield(game, entity, false) else {
        return;
    };
    let now = ctx.tick();
    let tune = |id, default| crate::passive_tuning::value("blood_wings", id, default);
    let recharge_time = ticks(tune("rearm_time", 20.));
    let break_time = ticks(tune("break_time", 1.));
    let scope = (game, ctx.seed(), entity);
    let debit = GUARDS.with(|guards| {
        let mut guards = guards.borrow_mut();
        let guard = guards.get_mut(&scope)?;
        guard.frozen?;
        let held = ctx.get_entity(entity).is_some_and(|e| e.is_alive() && !e.is_targetable());
        guard.frozen_debit(now, amount, held)
    });
    if let Some(saved) = debit {
        // The host drops a depleted layer. Recreate only our own persistent
        // layer in that case. This is not a new proc or a recharge.
        match crate::tactics::heal_shield::restore_guard_amount(game, entity, saved) {
            Some(true) => {}
            Some(false) => {
                if !ctx.entity_add_shield(entity, saved, BLOOD_SHIELD_DURATION) {
                    return;
                }
            }
            None => return,
        }
        let Some(restored) = blood_shield(game, entity, false) else { return; };
        amount = restored;
    }
    let (recharge, burst) = GUARDS.with(|guards| {
        let mut guards = guards.borrow_mut();
        if guards.len() >= 256 && !guards.contains_key(&scope) {
            guards.clear();
        }
        let guard = guards.entry(scope).or_default();
        (guard.observe(now, amount, recharge_time, break_time), guard.burst_until)
    });
    let mut current = amount;
    if recharge {
        // Replace only Guard's remaining layer; no periodic shield stacking.
        let granted = match refill_blood_shield(game, entity, capacity) {
            Some(true) => true,
            Some(false) => super::rules::shield(ctx, entity, capacity, BLOOD_SHIELD_DURATION),
            None => false,
        };
        if granted {
            current = blood_shield(game, entity, false).unwrap_or(0);
            if current > 0 {
                GUARDS.with(|g| g.borrow_mut().entry(scope).or_default().granted(current));
                crate::mlbb_vfx::play(ctx, "mlbb_blood_wings_formation", entity, entity);
            }
        }
    }
    let speed = if now < burst {
        tune("break_speed", 50.) as i32
    } else if current > 0 {
        tune("shielded_speed", 10.) as i32
    } else {
        0
    };
    if speed > 0 {
        refresh_buff(
            ctx,
            entity,
            SPEED,
            &BuffV1 {
                move_speed_mult: speed,
                ..BuffV1::timed(SPEED, 2)
            },
        );
    } else {
        ctx.entity_remove_buff(entity, SPEED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crown_can_run_before_or_after_guard_on_the_activation_tick() {
        for guard_first in [false, true] {
            let mut g = Guard::default();
            g.granted(392);
            if guard_first {
                assert_eq!(g.frozen_debit(800, 392, false), None);
            }
            g.frozen = Some((800, 920, 392));
            if !guard_first {
                assert_eq!(g.frozen_debit(800, 392, false), None);
            }
            assert_eq!(g.frozen_debit(810, 65, true), Some(392));
            assert_eq!(g.frozen_debit(811, 392, true), None);
            assert_eq!(g.frozen_debit(919, 300, true), Some(392));
            assert_eq!(g.frozen_debit(920, 300, true), None);
        }
    }
    #[test]
    fn crown_preserves_only_the_guard_remaining_at_freeze() {
        let mut g = Guard::default();
        g.granted(392);
        g.frozen = Some((800, 920, 290));
        assert!(!g.observe(800, 290, 1200, 60));
        assert_eq!(g.frozen_debit(810, 0, true), Some(290));
        assert_eq!(g.frozen_debit(820, 240, true), Some(290));
        assert!(!g.observe(820, 290, 1200, 60));
        assert_eq!((g.recharge_at, g.burst_until), (Some(2000), 0));
        assert_eq!(g.frozen_debit(920, 0, true), None);
        assert!(!g.observe(920, 0, 1200, 60));
        assert_eq!((g.recharge_at, g.burst_until), (Some(2120), 980));
    }
    #[test]
    fn early_return_or_a_broken_guard_cannot_refund_an_old_shield() {
        let mut g = Guard::default();
        assert_eq!(g.frozen_debit(810, 0, true), None);
        g.frozen = Some((800, 920, 0));
        assert_eq!(g.frozen_debit(810, 0, true), None);
        g.granted(201);
        assert_eq!(g.frozen_debit(811, 170, true), Some(201));
        assert_eq!(g.frozen_debit(812, 0, false), None);
        assert_eq!(g.frozen_debit(813, 0, true), None);
    }
    #[test]
    fn guard_waits_for_its_own_damage_and_recharges_after_the_last_hit() {
        let mut g = Guard::default();
        assert!(g.observe(0, 0, ticks(20.), ticks(1.)));
        g.granted(380);
        assert!(!g.observe(1201, 380, ticks(20.), ticks(1.))); // undamaged: no repeating refresh
        assert!(!g.observe(1300, 200, ticks(20.), ticks(1.)));
        assert_eq!(g.recharge_at, Some(2500));
        assert!(!g.observe(1400, 100, ticks(20.), ticks(1.)));
        assert_eq!(g.recharge_at, Some(2600));
        assert!(!g.observe(2599, 100, ticks(20.), ticks(1.)));
        assert!(g.observe(2600, 100, ticks(20.), ticks(1.)));
        g.granted(475);
        assert!(!g.observe(3000, 475, ticks(20.), ticks(1.)));
    }
    #[test]
    fn guard_break_speed_is_one_second_and_other_shields_do_not_enter_state() {
        let mut g = Guard::default();
        g.granted(200);
        assert!(!g.observe(10, 0, ticks(20.), ticks(1.)));
        assert_eq!(g.burst_until, 70);
        assert_eq!(g.recharge_at, Some(1210));
        assert!(!g.observe(900, 0, ticks(20.), ticks(1.)));
        assert_eq!(g.burst_until, 70);
        assert!(g.observe(1210, 0, ticks(20.), ticks(1.)));
    }
}
