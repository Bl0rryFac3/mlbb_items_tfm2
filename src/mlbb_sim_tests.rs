//! Stable-API callback tests with a deliberately small fake host, not the game engine.
use super::*;
use std::ffi::c_void;
use std::mem::size_of;
#[derive(Default)]
#[repr(C)]
struct State {
    game_id: usize,
    tick: usize,
    hp: [usize; 4],
    cd: [usize; 4],
    targetable: bool,
    buffs: Vec<BuffV1>,
    removed_buffs: Vec<(usize, String)>,
    view_effects: Vec<(String, usize, usize)>,
    banishes: Vec<usize>,
    banish_visuals: Vec<(String, String)>,
    typed: Vec<(usize, usize, u32)>,
    inventory: Vec<String>,
    heals: Vec<(usize, usize)>,
    shields: Vec<(usize, usize)>,
    reject_banish: bool,
    reject_hp: bool,
    reject_shield: bool,
    sim_kind: u32,
}
unsafe fn state<'a>(p: *const c_void) -> &'a mut State {
    &mut *(p as *mut State)
}
unsafe extern "C" fn tick(p: *const c_void) -> usize {
    state(p).tick
}
unsafe extern "C" fn sim_origin(p: *const c_void, out: *mut SimOriginV1) -> bool {
    *out = SimOriginV1 { kind: state(p).sim_kind, ..SimOriginV1::default() };
    true
}
unsafe extern "C" fn valid(_p: *const c_void, h: EntityHandleV1) -> bool {
    h.id().is_some_and(|i| i < 4)
}
unsafe extern "C" fn player(_p: *const c_void, h: PlayerHandleV1) -> bool {
    h.id() == Some(0)
}
unsafe extern "C" fn champion(_p: *const c_void, _h: PlayerHandleV1) -> EntityHandleV1 {
    EntityHandleV1::from_id(0)
}
unsafe extern "C" fn hp(p: *const c_void, h: EntityHandleV1, a: *mut usize, b: *mut usize) -> bool {
    *a = state(p).hp[h.id().unwrap()];
    *b = 1000;
    true
}
unsafe extern "C" fn stats(_p: *const c_void, _h: EntityHandleV1, out: *mut StatV1) -> bool {
    *out = StatV1 {
        attack: 100,
        magic_power: 100,
        hp: 1000,
        ..Default::default()
    };
    true
}
unsafe extern "C" fn alive(p: *const c_void, h: EntityHandleV1) -> bool {
    state(p).hp[h.id().unwrap()] > 0
}
unsafe extern "C" fn yes(_p: *const c_void, _h: EntityHandleV1) -> bool {
    true
}
unsafe extern "C" fn targetable(p: *const c_void, _h: EntityHandleV1) -> bool {
    state(p).targetable
}
unsafe extern "C" fn level(_p: *const c_void, _h: EntityHandleV1) -> usize {
    10
}
unsafe extern "C" fn cd(
    p: *const c_void,
    _h: PlayerHandleV1,
    a: *mut usize,
    b: *mut usize,
    c: *mut usize,
    d: *mut usize,
) -> bool {
    let x = state(p).cd;
    *a = x[0];
    *b = x[1];
    *c = x[2];
    *d = x[3];
    true
}
unsafe extern "C" fn buff(p: *mut c_void, _target: usize, b: *const BuffV1) {
    state(p).buffs.push(*b)
}
unsafe extern "C" fn remove_buff(
    p: *mut c_void,
    target: EntityHandleV1,
    name: *const u8,
    len: usize,
) -> usize {
    let name = String::from_utf8_lossy(std::slice::from_raw_parts(name, len));
    state(p).removed_buffs.push((target.id().unwrap(), name.into_owned()));
    1
}
unsafe extern "C" fn view_effect(
    p: *mut c_void,
    name: *const u8,
    len: usize,
    caster: usize,
    target: *const InputTargetV1,
    _range: u64,
    _radius: u64,
    _time: u64,
) -> bool {
    let name = String::from_utf8_lossy(std::slice::from_raw_parts(name, len));
    state(p).view_effects.push((name.into_owned(), caster, (*target).target_id));
    true
}
unsafe extern "C" fn banish(
    p: *mut c_void,
    _caster: usize,
    _target: EntityHandleV1,
    n: usize,
    a: *const u8,
    b: usize,
    c: *const u8,
    d: usize,
) -> bool {
    if state(p).reject_banish {
        return false;
    }
    state(p).banishes.push(n);
    state(p).banish_visuals.push((
        String::from_utf8_lossy(std::slice::from_raw_parts(a, b)).into_owned(),
        String::from_utf8_lossy(std::slice::from_raw_parts(c, d)).into_owned(),
    ));
    state(p).targetable = false;
    true
}
unsafe extern "C" fn set_hp(p: *mut c_void, h: EntityHandleV1, n: usize) -> bool {
    if state(p).reject_hp {
        return false;
    }
    state(p).hp[h.id().unwrap()] = n;
    true
}
unsafe extern "C" fn typed(
    p: *mut c_void,
    _caster: usize,
    target: usize,
    n: usize,
    kind: u32,
    _attack: u32,
) -> bool {
    state(p).typed.push((target, n, kind));
    state(p).hp[target] = state(p).hp[target].saturating_sub(n);
    true
}
unsafe extern "C" fn count(_p: *const c_void) -> usize {
    1
}
unsafe extern "C" fn player_at(_p: *const c_void, n: usize) -> PlayerHandleV1 {
    PlayerHandleV1::from_id(n)
}
unsafe extern "C" fn item_count(p: *const c_void, _h: PlayerHandleV1) -> usize {
    state(p).inventory.len()
}
unsafe extern "C" fn item_key(
    p: *const c_void,
    _h: PlayerHandleV1,
    i: usize,
    out: *mut u8,
    cap: usize,
    len: *mut usize,
) -> bool {
    let Some(k) = state(p).inventory.get(i) else {
        return false;
    };
    *len = k.len();
    if out.is_null() && cap == 0 {
        return true;
    }
    if cap < k.len() {
        return false;
    }
    std::ptr::copy_nonoverlapping(k.as_ptr(), out, k.len());
    true
}
unsafe extern "C" fn heal(p: *mut c_void, _caster: usize, target: usize, amount: usize) {
    state(p).heals.push((target, amount));
    state(p).hp[target] = (state(p).hp[target] + amount).min(1000);
}
unsafe extern "C" fn shield(
    p: *mut c_void,
    target: EntityHandleV1,
    amount: usize,
    _duration: usize,
) -> bool {
    if state(p).reject_shield {
        return false;
    }
    state(p).shields.push((target.id().unwrap(), amount));
    true
}
unsafe extern "C" fn deal(
    p: *mut c_void,
    _caster: usize,
    target: usize,
    ad: usize,
    ap: usize,
    _kind: u32,
) {
    state(p)
        .typed
        .push((target, ad + ap, if ap > 0 { 1 } else { 0 }));
    state(p).hp[target] = state(p).hp[target].saturating_sub(ad + ap);
}
struct Host {
    state: Box<State>,
    table: Box<SimVtableV1>,
}
impl Host {
    fn new() -> Self {
        // The SDK vtable consists exclusively of a usize header and nullable C function pointers.
        let mut v: SimVtableV1 = unsafe { std::mem::zeroed() };
        v.size = size_of::<SimVtableV1>();
        v.tick = Some(tick);
        v.sim_origin = Some(sim_origin);
        v.player_count = Some(count);
        v.player_at = Some(player_at);
        v.player_item_count = Some(item_count);
        v.player_item_key_at = Some(item_key);
        v.heal = Some(heal);
        v.entity_add_shield = Some(shield);
        v.deal_damage = Some(deal);
        v.entity_is_valid = Some(valid);
        v.player_is_valid = Some(player);
        v.player_champion = Some(champion);
        v.entity_hp = Some(hp);
        v.entity_stat = Some(stats);
        v.entity_is_alive = Some(alive);
        v.entity_is_champion = Some(yes);
        v.entity_is_targetable = Some(targetable);
        v.entity_level = Some(level);
        v.player_cooldowns = Some(cd);
        v.add_buff = Some(buff);
        v.entity_remove_buff = Some(remove_buff);
        v.play_view_effect = Some(view_effect);
        v.entity_banish = Some(banish);
        v.entity_set_hp = Some(set_hp);
        v.deal_damage_typed = Some(typed);
        let mut host = Self {
            state: Box::new(State {
                hp: [1000; 4],
                targetable: true,
                ..Default::default()
            }),
            table: Box::new(v),
        };
        host.state.game_id = (&*host.state as *const State) as usize;
        host.run(|s| rules::on_match_start(s));
        host
    }
    fn run(&mut self, f: impl FnOnce(&mut StableSim<'_>)) {
        let mut raw = SimCtxV1 {
            size: size_of::<SimCtxV1>(),
            sim: &*self.table,
            frame: std::ptr::null(),
            state: (&mut *self.state as *mut State).cast(),
        };
        let mut sim = unsafe { StableSim::from_raw(&mut raw).unwrap() };
        f(&mut sim);
    }
}
#[test]
fn immortality_ready_aura_clears_on_handoff_and_rearms_after_cooldown() {
    let mut host = Host::new();
    host.state.inventory = vec!["immortality".into()];
    let mut item = make("immortality", false, None);
    let name = visuals::IMMORTALITY_READY;
    host.run(|sim| item.update_immortality(sim, 0, false));
    assert!(host.state.buffs.is_empty());
    host.run(|sim| item.update_immortality(sim, 0, true));
    assert_eq!(host.state.buffs.last().unwrap().name(), name);
    host.state.removed_buffs.clear();
    host.state.tick = 1;
    host.run(|sim| {
        rules::note_immortal_hit(crate::heal_shield_power::game_of(sim), 0, 1, 1, 1000, 1001);
        item.update_immortality(sim, 0, true);
    });
    assert!(host.state.removed_buffs.contains(&(0, name.into())));
    assert_eq!(host.state.banish_visuals, vec![("mlbb_immortality_hold".into(), "mlbb_immortality_return".into())]);
    host.state.buffs.clear();
    host.state.tick = item.ready - 1;
    host.run(|sim| {
        rules::set_immortal_recovery(sim, 0, None);
        item.update_immortality(sim, 0, true);
    });
    assert!(host.state.buffs.is_empty());
    host.state.tick += 1;
    host.run(|sim| item.update_immortality(sim, 0, true));
    assert_eq!(host.state.buffs.last().unwrap().name(), name);
}

#[test]
fn sky_piercer_visual_fires_only_when_threshold_executes_a_living_enemy() {
    let mut host = Host::new();
    let mut item = make("sky_piercer", false, None);
    host.state.hp = [1000, 90, 30, 0];
    item.executions.extend([(1, 40), (2, 40), (3, 40)]);
    host.run(|sim| item.update(sim, 0, 0));
    assert_eq!(host.state.hp, [1000, 90, 0, 0]);
    assert_eq!(host.state.view_effects, vec![("mlbb_sky_piercer_execute".into(), 0, 2)]);
    host.state.sim_kind = SimOriginKindV1::ServerPresim.code();
    host.state.view_effects.clear();
    host.state.hp[2] = 30;
    item.executions.push((2, 40));
    host.run(|sim| item.update(sim, 0, 0));
    assert_eq!(host.state.hp[2], 0);
    assert!(host.state.view_effects.is_empty());
}

#[test]
fn ice_queen_wand_uses_the_existing_slow_as_its_visual_marker() {
    let mut host = Host::new();
    let mut wand = make("ice_queen_wand", false, None);
    let mut damage = 100;
    host.run(|sim| wand.on_attack(sim, 0, 1, &mut damage, DamageTypeV1::Ap, AttackTypeV1::Skill, false));
    let marker = host.state.buffs.iter().find(|buff| buff.name() == "mlbb_ice_queen_wand_slow").unwrap();
    assert_eq!(marker.move_speed_mult, -10);
    assert_eq!(marker.duration_tick, ticks(2.));
    assert!(host.state.view_effects.is_empty());
}

#[test]
fn delayed_item_visual_waits_for_landing_and_drops_dead_targets() {
    let mut host = Host::new();
    let mut queue = ProcQueue::new();
    let name = "mlbb_wishing_lantern_burst";
    host.run(|sim| {
        queue.push_magic(sim, 1, 20);
        queue.push_magic(sim, 2, 20);
    });
    assert!(host.state.view_effects.is_empty());
    host.state.hp[1] = 0;
    for _ in 0..=crate::PROC_STAGGER_MAX_TICKS + crate::PROC_STAGGER_STEP_TICKS {
        host.state.tick += 1;
        host.run(|sim| { queue.update(sim, 0, Some(name)); });
    }
    assert_eq!(host.state.view_effects, vec![(name.into(), 0, 2)]);
    assert_eq!(host.state.hp[2], 980);
}

#[test]
fn wisps_follow_the_active_burning_soul_item_and_stop_on_death() {
    let mut host = Host::new();
    host.state.inventory = vec!["cursed_helmet".into(), "molten_essence".into()];
    let mut helmet = make("cursed_helmet", false, None);
    let mut essence = make("molten_essence", false, None);
    host.run(|sim| {
        helmet.update(sim, 0, 0);
        essence.update(sim, 0, 0);
    });
    assert!(host.state.buffs.iter().any(|buff| buff.name() == visuals::CURSED_WISPS));
    assert!(!host.state.buffs.iter().any(|buff| buff.name() == visuals::MOLTEN_WISPS));
    host.state.removed_buffs.clear();
    host.state.hp[0] = 0;
    host.run(|sim| helmet.on_dead(sim, 0));
    assert!(host.state.removed_buffs.contains(&(0, visuals::CURSED_WISPS.into())));
}
#[test]
fn demon_hunter_applies_current_health_bonus_without_item_proc_recursion() {
    let mut host = Host::new();
    let mut item = make("demon_hunter_sword", false, None);
    let mut damage = 100;
    host.run(|s| {
        item.on_attack(
            s,
            0,
            1,
            &mut damage,
            DamageTypeV1::Ad,
            AttackTypeV1::BaseAttack,
            false,
        )
    });
    assert_eq!(damage, 100);
    host.run(|s| {
        item.on_attack(
            s,
            0,
            1,
            &mut damage,
            DamageTypeV1::Ad,
            AttackTypeV1::Item,
            false,
        )
    });
    assert_eq!(damage, 100);
}
#[test]
fn spellblade_arms_on_skill_two_but_not_attack_cooldown() {
    let mut host = Host::new();
    let mut item = make("starlium_scythe", false, None);
    host.state.cd[0] = 30;
    host.run(|s| item.update(s, 0, 0));
    assert_eq!(item.armed, 0);
    host.state.tick = 1;
    host.state.cd[2] = 600;
    host.run(|s| item.update(s, 0, 0));
    assert!(item.armed > 1);
    let mut damage = 100;
    host.run(|s| {
        item.on_attack(
            s,
            0,
            1,
            &mut damage,
            DamageTypeV1::Ad,
            AttackTypeV1::BaseAttack,
            false,
        )
    });
    assert_eq!(item.armed, 0);
    host.state.tick = 2;
    host.run(|s| item.update(s, 0, 0));
    assert_eq!(host.state.typed, vec![(1, 90, DamageTypeV1::Fixed.code())]);
}
#[test]
fn wind_visual_buff_uses_immunity_duration_and_does_not_retrigger_on_cooldown() {
    let mut host = Host::new();
    host.state.hp[0] = 250;
    let mut item = make("wind_of_nature", false, None);
    host.run(|s| item.on_damaged(s, 0, 0, 1, 10, DamageTypeV1::Ad, AttackTypeV1::Skill, false));
    let wind: Vec<_> = host.state.buffs.iter()
        .filter(|b| b.name() == "mlbb_wind_of_nature_wind_chant").collect();
    assert_eq!(wind.len(), 1);
    // The unnamed fake champion is not a Range-class champion.
    assert_eq!(wind[0].duration_tick, ticks(1.));
    assert_eq!(item.ready, ticks(90.));
    host.state.tick = 1;
    host.run(|s| item.on_damaged(s, 0, 0, 1, 10, DamageTypeV1::Ad, AttackTypeV1::Skill, false));
    assert_eq!(host.state.buffs.iter().filter(|b| b.name() == "mlbb_wind_of_nature_wind_chant").count(), 1);
    assert!(host.state.banishes.is_empty());
}
#[test]
fn winter_crown_banishes_once_and_keeps_cooldown() {
    let mut host = Host::new();
    host.state.hp[0] = 250;
    let mut item = make("winter_crown", false, None);
    host.run(|s| item.update(s, 0, 0));
    assert_eq!(host.state.banishes, vec![ticks(2.)]);
    assert_eq!(host.state.banish_visuals, vec![("mlbb_winter_frozen".into(), "mlbb_winter_break".into())]);
    assert_eq!(item.ready, ticks(100.));
    host.state.tick = 200;
    host.state.targetable = true;
    host.run(|s| item.update(s, 0, 0));
    assert_eq!(host.state.banishes.len(), 1);
}
#[test]
fn immortality_waits_for_revive_delay_and_retains_rearm_timer() {
    let mut host = Host::new();
    let mut item = make("immortality", false, None);
    host.run(|s| simulate_immortal(&mut item, s));
    assert!(!host.state.buffs.iter().any(|b| b.undying));
    host.state.hp[0] = 1;
    host.state.tick = 1;
    host.run(|s| {
        rules::note_immortal_hit(crate::heal_shield_power::game_of(s), 0, 1, 1000, 0, 1000);
    });
    host.run(|s| simulate_immortal(&mut item, s));
    assert_eq!(host.state.banishes, vec![ticks(2.5)]);
    assert_eq!(host.state.banish_visuals, vec![("mlbb_immortality_hold".into(), "mlbb_immortality_return".into())]);
    host.state.tick = 100;
    host.run(|s| simulate_immortal(&mut item, s));
    assert_eq!(host.state.hp[0], 1);
    host.state.tick = 152;
    host.run(|s| simulate_immortal(&mut item, s));
    assert_eq!(host.state.hp[0], 160);
    assert_eq!(item.ready, 1 + ticks(210.));
}
#[test]
fn sky_piercer_checks_health_after_the_original_hit() {
    let mut host = Host::new();
    host.state.hp[1] = 100;
    let mut item = make("sky_piercer", false, None);
    let mut damage = 70;
    host.run(|s| {
        item.on_attack(
            s,
            0,
            1,
            &mut damage,
            DamageTypeV1::Ad,
            AttackTypeV1::BaseAttack,
            false,
        )
    });
    host.state.hp[1] = 30;
    host.state.tick = 1;
    host.run(|s| item.update(s, 0, 0));
    assert_eq!(host.state.hp[1], 0);
    assert_eq!(host.state.typed, vec![(1, 30, DamageTypeV1::Fixed.code())]);
}

#[test]
fn gift_recovers_over_three_seconds_and_stronger_gift_supersedes_component() {
    let mut h = Host::new();
    h.state.hp[0] = 400;
    h.state.inventory = vec!["elegant_gem".into(), "clock_of_destiny".into()];
    let mut small = make("elegant_gem", false, None);
    let mut big = make("clock_of_destiny", false, None);
    h.run(|s| {
        rules::on_match_start(s);
        small.update(s, 0, 0);
        big.update(s, 0, 0);
    });
    assert_eq!(h.state.hp[0], 400);
    assert_eq!(small.ready, 0);
    for t in 1..=180 {
        h.state.tick = t;
        h.run(|s| big.update(s, 0, 0));
    }
    assert_eq!(h.state.hp[0], 550);
    assert_eq!(h.state.heals.len(), 6);
    assert_eq!(big.ready, ticks(60.));
}
#[test]
fn oracle_and_lifebane_expire_and_are_isolated_between_matches() {
    let mut h = Host::new();
    let mut other = Host::new();
    h.run(|s| {
        rules::on_match_start(s);
        rules::note_oracle(s, 0, 25);
        rules::note_lifebane(s, 0, 120);
        rules::shield(s, 0, 100, 60);
    });
    assert_eq!(h.state.shields, vec![(0, 75)]);
    other.run(|s| {
        rules::on_match_start(s);
        rules::shield(s, 0, 100, 60);
    });
    assert_eq!(other.state.shields, vec![(0, 100)]);
    h.state.tick = 120;
    h.run(|s| {
        rules::on_match_tick(s);
        rules::shield(s, 0, 100, 60);
    });
    assert_eq!(h.state.shields[1], (0, 100));
}
#[test]
fn golden_staff_repeats_eligible_attack_effects_without_repeating_the_attack() {
    let mut h = Host::new();
    h.state.inventory = vec!["golden_staff".into(), "demon_hunter_sword".into()];
    let mut golden = make("golden_staff", false, None);
    let mut dhs = make("demon_hunter_sword", false, None);
    h.run(|s| rules::on_match_start(s));
    for t in 0..3 {
        h.state.tick = t;
        let mut damage = 100;
        h.run(|s| {
            golden.on_attack(
                s,
                0,
                1,
                &mut damage,
                DamageTypeV1::Ad,
                AttackTypeV1::BaseAttack,
                false,
            );
            dhs.on_attack(
                s,
                0,
                1,
                &mut damage,
                DamageTypeV1::Ad,
                AttackTypeV1::BaseAttack,
                false,
            );
        });
        assert_eq!(damage, 100); // extra effects are queued individually, not a 3x attack.
    }
    assert_eq!(h.state.heals, vec![(0, 50), (0, 50), (0, 150)]);
    for t in 3..15 {
        h.state.tick = t;
        h.run(|s| dhs.update(s, 0, 0));
    }
    assert_eq!(h.state.typed.len(), 5);
    assert_eq!(h.state.typed[0].1, 80);
    assert_eq!(h.state.typed[3].1, 61);
    assert_eq!(h.state.typed[4].1, 56); // second effect reads HP after the first.
}
#[test]
fn radiant_armor_accepts_item_magic_and_its_stacks_expire() {
    let mut h = Host::new();
    let mut item = make("radiant_armor", false, None);
    h.run(|s| item.on_damaged(s, 0, 0, 1, 20, DamageTypeV1::Ap, AttackTypeV1::Item, false));
    assert_eq!(item.combo.count(0), 1);
    h.state.tick = ticks(5.);
    h.run(|s| item.on_damaged(s, 0, 0, 2, 20, DamageTypeV1::Ap, AttackTypeV1::Skill, false));
    assert_eq!(item.combo.count(ticks(5.)), 1);
}

#[test]
fn native_landing_policy_blocks_physical_skills_but_preserves_magic_and_true_damage() {
    let mut h = Host::new();
    h.run(|s| {
        rules::on_match_start(s);
        rules::on_match_tick(s);
        rules::note_protection(s, 0, "physical", 120);
        let g = crate::heal_shield_power::game_of(s);
        assert_eq!(rules::landing_damage(g, 0, None, 2000, 0), 0);
        assert_eq!(rules::landing_damage(g, 0, None, 2000, 1), 2000);
        assert_eq!(rules::landing_damage(g, 0, None, 2000, 2), 2000);
    });
    h.state.tick = 120;
    h.run(|s| {
        rules::on_match_tick(s);
        assert_eq!(
            rules::landing_damage(crate::heal_shield_power::game_of(s), 0, None, 2000, 0),
            2000
        );
    });
}
#[test]
fn athena_protects_first_magic_hit_and_rearms_only_after_a_gap() {
    let mut h = Host::new();
    h.run(|s| {
        rules::on_match_start(s);
        rules::note_protection(s, 0, "athena", 2);
        assert_eq!(
            rules::landing_damage(crate::heal_shield_power::game_of(s), 0, None, 100, 1),
            75
        );
    });
    for t in 1..=660 {
        h.state.tick = t;
        h.run(|s| {
            rules::on_match_tick(s);
            rules::note_protection(s, 0, "athena", t + 2);
            if [180, 360, 660].contains(&t) {
                assert_eq!(
                    rules::landing_damage(crate::heal_shield_power::game_of(s), 0, None, 100, 1),
                    if t == 660 { 75 } else { 100 }
                );
            }
        });
    }
}
#[test]
fn flask_watches_actual_aid_and_has_a_separate_cooldown_for_each_ally() {
    let mut h = Host::new();
    let mut item = make("flask_of_the_oasis", false, None);
    h.run(|s| {
        rules::on_match_start(s);
        rules::on_match_tick(s);
        rules::note_aid(crate::heal_shield_power::game_of(s), 0, 1);
        item.update(s, 0, 0);
    });
    assert!(h.state.shields.is_empty());
    h.state.tick = 60;
    h.state.hp[1] = 300;
    h.state.hp[2] = 300;
    h.run(|s| {
        rules::on_match_tick(s);
        rules::note_aid(crate::heal_shield_power::game_of(s), 0, 2);
        item.update(s, 0, 0);
    });
    assert_eq!(h.state.shields, vec![(1, 350), (2, 350)]);
    h.state.tick = 120;
    h.run(|s| {
        rules::on_match_tick(s);
        rules::note_aid(crate::heal_shield_power::game_of(s), 0, 1);
        item.update(s, 0, 0);
    });
    assert_eq!(h.state.shields.len(), 2);
}
#[test]
fn genius_stacks_are_target_local_and_expire_without_generic_combat_resets() {
    let mut h = Host::new();
    let mut item = make("genius_wand", false, None);
    let mut damage = 100;
    for target in [1, 1, 2] {
        h.run(|s| {
            item.on_attack(
                s,
                0,
                target,
                &mut damage,
                DamageTypeV1::Ap,
                AttackTypeV1::Skill,
                false,
            )
        });
    }
    assert_eq!(item.target_stacks[&1].count(0), 2);
    assert_eq!(item.target_stacks[&2].count(0), 1);
    h.state.tick = 120;
    h.run(|s| {
        item.on_attack(
            s,
            0,
            1,
            &mut damage,
            DamageTypeV1::Ap,
            AttackTypeV1::Skill,
            false,
        )
    });
    assert_eq!(item.target_stacks[&1].count(120), 1);
}

#[test]
fn duplicate_dhs_keeps_stats_but_only_one_copy_produces_attack_effects() {
    let mut host = Host::new();
    host.state.inventory = vec!["demon_hunter_sword".into(), "demon_hunter_sword".into()];
    let mut first = make("demon_hunter_sword", false, None);
    let mut second = first.clone();
    assert_eq!(
        first.stat().attack + second.stat().attack,
        first.stat().attack * 2
    );
    host.run(|s| {
        let mut a = 100;
        first.on_attack(
            s,
            0,
            1,
            &mut a,
            DamageTypeV1::Ad,
            AttackTypeV1::BaseAttack,
            false,
        );
        let mut b = 100;
        second.on_attack(
            s,
            0,
            1,
            &mut b,
            DamageTypeV1::Ad,
            AttackTypeV1::BaseAttack,
            false,
        );
    });
    assert_eq!(host.state.heals.len(), 1);
    for tick in 1..=10 {
        host.state.tick = tick;
        host.run(|s| {
            first.update(s, 0, 0);
            second.update(s, 0, 0);
        });
    }
    assert_eq!(host.state.typed.len(), 1);
}
#[test]
fn mythical_effect_wins_even_when_finished_callbacks_run_first() {
    let mut host = Host::new();
    host.state.inventory = vec![
        "blade_of_despair".into(),
        "mythical_blade_of_despair".into(),
    ];
    host.state.hp[1] = 400;
    let mut finished = make("blade_of_despair", false, None);
    let mut myth = make("blade_of_despair", true, None);
    host.run(|s| {
        let mut damage = 100;
        finished.on_attack(
            s,
            0,
            1,
            &mut damage,
            DamageTypeV1::Ad,
            AttackTypeV1::BaseAttack,
            false,
        );
        assert_eq!(damage, 100);
        myth.on_attack(
            s,
            0,
            1,
            &mut damage,
            DamageTypeV1::Ad,
            AttackTypeV1::BaseAttack,
            false,
        );
        assert_eq!(damage, 131);
    });
}
#[test]
fn unique_owner_handoff_and_rebuy_do_not_reset_winter_cooldown() {
    let mut host = Host::new();
    host.state.inventory = vec!["winter_crown".into(), "winter_crown".into()];
    host.state.hp[0] = 200;
    let mut first = make("winter_crown", false, None);
    let mut second = first.clone();
    host.run(|s| {
        first.update(s, 0, 0);
        second.update(s, 0, 0);
    });
    assert_eq!(host.state.banishes.len(), 1);
    host.state.tick = 2;
    host.state.inventory.pop();
    host.run(|s| second.update(s, 0, 0));
    assert_eq!(host.state.banishes.len(), 1);
    let mut rebought = make("winter_crown", false, None);
    host.state.tick = 4;
    host.run(|s| rebought.update(s, 0, 0));
    assert_eq!(host.state.banishes.len(), 1);
    host.state.tick = ticks(100.);
    host.state.targetable = true; // the fake host does not advance banish lifetimes
    host.run(|s| rebought.update(s, 0, 0));
    assert_eq!(host.state.banishes.len(), 2);
}

#[test]
fn manual_patcher_stat_change_reaches_carried_copies_in_the_simulation_hook() {
    let base = crate::patches::base::test_mlbb_base(serde_json::json!({}));
    let original = base.value("blade_of_despair", "attack") as i32;
    let mut patch_state = crate::patches::state::State::default();
    patch_state.stage("blade_of_despair", "attack", Some((original + 12) as f64));
    let patch = crate::patches::balance::manual(&base, &patch_state, 1, "25.1");
    patch_state.adopt(patch);
    crate::patches::live::rebuild(&base, &patch_state);
    let mut host = Host::new();
    host.state.inventory = vec![
        "blade_of_despair".into(),
        "blade_of_despair".into(),
        "mythical_blade_of_despair".into(),
    ];
    host.run(|s| crate::patches::on_match_tick(s));
    let delta = host
        .state
        .buffs
        .iter()
        .find(|buff| buff.name() == "riot_item_patch")
        .unwrap();
    assert_eq!(delta.attack, 24); // +12 for each Finished copy, no Mythical change
    let configured = crate::patches::live::config_for("blade_of_despair").unwrap();
    assert_eq!(
        make("blade_of_despair", false, Some(&configured))
            .stat()
            .attack,
        original + 12
    );
    crate::patches::live::rebuild(&base, &crate::patches::state::State::default());
}

#[test]
fn unique_permanent_stacks_survive_mythical_handoff_and_death_loss_applies_once() {
    let mut host = Host::new();
    host.state.inventory = vec!["sky_piercer".into(), "sky_piercer".into()];
    let mut first = make("sky_piercer", false, None);
    let mut second = first.clone();
    host.run(|s| {
        first.on_kill(s, 0, 0, 0, 1);
        second.on_kill(s, 0, 0, 0, 1);
    });
    assert_eq!(first.permanent, 10);
    host.run(|s| {
        first.on_dead(s, 0);
        second.on_dead(s, 0);
    });
    assert_eq!(first.permanent, 7);
    let mut mythical = make("sky_piercer", true, None);
    host.state.tick = 1;
    host.state.inventory = vec!["sky_piercer".into(), "mythical_sky_piercer".into()];
    host.run(|s| mythical.on_kill(s, 0, 0, 0, 1));
    assert_eq!(mythical.permanent, 17);
    host.state.inventory.clear();
    host.run(|s| rules::on_match_tick(s));
    let mut bought = make("sky_piercer", false, None);
    host.state.inventory = vec!["sky_piercer".into()];
    host.state.tick = 3;
    host.run(|s| bought.on_kill(s, 0, 0, 0, 1));
    assert_eq!(bought.permanent, 10);
}
#[test]
fn immortality_revive_is_not_lost_or_duplicated_when_mythical_takes_ownership() {
    let mut host = Host::new();
    host.state.inventory = vec!["immortality".into()];
    host.state.hp[0] = 1;
    let mut first = make("immortality", false, None);
    host.run(|s| simulate_immortal(&mut first, s));
    host.run(|s| {
        rules::note_immortal_hit(crate::heal_shield_power::game_of(s), 0, 0, 1, 0, 1);
        simulate_immortal(&mut first, s);
    });
    assert_eq!(host.state.banishes.len(), 1);
    host.state.tick = 1;
    host.state.inventory.push("mythical_immortality".into());
    let mut mythical = make("immortality", true, None);
    host.run(|s| {
        simulate_immortal(&mut first, s);
        simulate_immortal(&mut mythical, s);
    });
    host.state.tick = ticks(2.5);
    host.run(|s| simulate_immortal(&mut mythical, s));
    assert_eq!(host.state.hp[0], 160);
    assert_eq!(host.state.banishes.len(), 1);
    assert_eq!(host.state.shields.len(), 1);
}

// Explicit fake-native availability for algorithm tests; production uses the
// installed-hook flag and never substitutes a hardcoded success.
fn simulate_immortal(item: &mut MlbbItem, sim: &mut StableSim<'_>) {
    if item.owns_effects(sim, 0) {
        item.update_immortality(sim, 0, true);
    }
}
#[test]
fn immortality_falls_back_to_recovery_when_banish_is_rejected() {
    let mut host = Host::new();
    host.state.inventory = vec!["immortality".into()];
    host.state.hp[0] = 1;
    host.state.reject_banish = true;
    let mut item = make("immortality", false, None);
    host.run(|sim| {
        simulate_immortal(&mut item, sim);
        let game = crate::heal_shield_power::game_of(sim);
        rules::note_immortal_hit(game, 0, 0, 1, 0, 1);
        simulate_immortal(&mut item, sim);
    });
    assert_eq!(host.state.hp[0], 160);
    assert!(host.state.banishes.is_empty());
    assert_eq!(host.state.shields, vec![(0, 300)]);
}

#[test]
fn immortality_retries_only_the_rejected_part_of_recovery() {
    let mut host = Host::new();
    host.state.inventory = vec!["mythical_immortality".into()];
    host.state.hp[0] = 1;
    let mut item = make("immortality", true, None);
    host.run(|sim| {
        simulate_immortal(&mut item, sim);
        let game = crate::heal_shield_power::game_of(sim);
        assert_eq!(rules::note_immortal_hit(game, 0, 0, 1, 0, 1), 0);
    });
    host.state.tick = 2;
    host.run(|sim| simulate_immortal(&mut item, sim));
    assert_eq!(host.state.banishes, vec![ticks(2.5)]);

    host.state.tick += ticks(2.5);
    host.state.reject_hp = true;
    host.run(|sim| simulate_immortal(&mut item, sim));
    assert_eq!(host.state.hp[0], 1);
    assert_eq!(host.state.shields, vec![(0, 375)]);

    host.state.reject_hp = false;
    host.state.tick += 1;
    host.run(|sim| simulate_immortal(&mut item, sim));
    assert_eq!(host.state.hp[0], 160);
    assert_eq!(host.state.shields, vec![(0, 375)]);
}

#[test]
fn immortality_requires_a_lethal_hit_after_shields_not_merely_one_hp() {
    let mut host = Host::new();
    host.state.inventory = vec!["immortality".into()];
    host.state.hp[0] = 1;
    let mut item = make("immortality", false, None);
    host.run(|s| {
        simulate_immortal(&mut item, s);
        assert!(!rules::take_immortal_hit(s, 0));
        rules::note_immortal_hit(crate::heal_shield_power::game_of(s), 0, 0, 1, 200, 200);
        simulate_immortal(&mut item, s);
    });
    assert!(host.state.banishes.is_empty());
    host.run(|s| {rules::note_immortal_hit(crate::heal_shield_power::game_of(s), 0, 0, 1, 200, 201);});
    // An allied heal or Guardian refund between landing and the item update
    // must not turn a consumed lethal guard into a free, repeatable rescue.
    host.state.hp[0] = 350;
    host.run(|s| simulate_immortal(&mut item, s));
    assert_eq!(host.state.banishes.len(), 1);
    let mut unavailable = make("immortality", false, None);
    let mut other = Host::new();
    other.run(|s| unavailable.update_immortality(s, 0, false));
    assert!(!other.state.buffs.iter().any(|b| b.undying));
}

#[test]
fn expert_gloves_adaptive_stats_stack_even_though_unique_effects_have_one_owner() {
    let mut one = Host::new();
    one.state.inventory = vec!["expert_gloves".into()];
    let mut single = make("expert_gloves", false, None);
    one.run(|s| single.update(s, 0, 0));
    let amount = one
        .state
        .buffs
        .iter()
        .find(|b| b.name() == "mlbb_expert_gloves_adaptive")
        .unwrap()
        .attack;
    let mut two = Host::new();
    two.state.inventory = vec!["expert_gloves".into(), "expert_gloves".into()];
    let mut first = make("expert_gloves", false, None);
    let mut second = first.clone();
    two.run(|s| {
        first.update(s, 0, 0);
        second.update(s, 0, 0);
    });
    let stats = two
        .state
        .buffs
        .iter()
        .filter(|b| b.name() == "mlbb_expert_gloves_adaptive")
        .collect::<Vec<_>>();
    assert_eq!(stats.len(), 1);
    assert_eq!(stats[0].attack, amount * 2);
}

#[test]
fn oracle_is_primed_before_the_first_other_item_shield_callback() {
    let mut host = Host::new();
    host.state.inventory = vec!["blood_wings".into(), "oracle".into()];
    let mut blood = make("blood_wings", false, None);
    host.run(|s| {
        assert!(blood.owns_effects(s, 0));
        assert_eq!(
            rules::recipient_gain(crate::heal_shield_power::game_of(s), 0, 100, true),
            125
        );
    });
}

#[test]
fn immortality_without_lethal_events_never_refreshes_a_permanent_one_hp_guard() {
    let mut h=Host::new();h.state.inventory=vec!["immortality".into()];h.state.hp[0]=1;let mut item=make("immortality",false,None);
    for now in [0,1,60,600] {h.state.tick=now;h.run(|s|simulate_immortal(&mut item,s));}
    assert!(h.state.banishes.is_empty());assert!(!h.state.buffs.iter().any(|b|b.undying));
}
#[test]
fn native_immortality_rescues_once_then_banishes_and_stops_protecting_on_cooldown() {
    let mut h=Host::new();h.state.inventory=vec!["immortality".into()];let mut item=make("immortality",false,None);
    h.run(|s| {
        simulate_immortal(&mut item,s);
        let game=crate::heal_shield_power::game_of(s);
        assert_eq!(rules::note_immortal_hit(game,0,0,1000,200,1200),1199);
        assert_eq!(rules::note_immortal_hit(game,0,0,1,0,999),0);
    });
    h.state.hp[0]=1;h.run(|s|simulate_immortal(&mut item,s));assert_eq!(h.state.banishes,vec![ticks(2.5)]);
    h.run(|s| {assert_eq!(rules::landing_damage(crate::heal_shield_power::game_of(s),0,None,999,DamageTypeV1::Fixed.code()),0);});
    h.state.tick=ticks(2.5);h.run(|s| {rules::on_match_tick(s);simulate_immortal(&mut item,s);});
    assert_eq!(h.state.hp[0],160);assert_eq!(h.state.shields.len(),1);
    h.run(|s|assert_eq!(rules::note_immortal_hit(crate::heal_shield_power::game_of(s),0,s.tick(),160,0,200),200));
}

#[test]
fn pending_immortality_does_not_spend_winter_or_replace_the_revive_visuals() {
    let mut h=Host::new();h.state.inventory=vec!["immortality".into(),"winter_crown".into()];
    let mut immo=make("immortality",false,None);let mut winter=make("winter_crown",false,None);
    h.run(|s|{simulate_immortal(&mut immo,s);rules::note_immortal_hit(crate::heal_shield_power::game_of(s),0,s.tick(),1000,0,1000);});
    h.state.hp[0]=1;
    h.run(|s|{winter.update(s,0,0);simulate_immortal(&mut immo,s);});
    assert_eq!(winter.ready,0);assert_eq!(h.state.banishes,vec![ticks(2.5)]);
    assert_eq!(h.state.banish_visuals[0].0,"mlbb_immortality_hold");
}

#[test]
fn native_context_exists_without_flask_or_heal_power_and_tracks_the_current_sim() {
    let mut first=Host::new();let mut second=Host::new();
    first.run(|s| {
        crate::heal_shield_power::on_match_start(s);
        assert_eq!(crate::heal_shield_power::current_game(),Some(crate::heal_shield_power::game_of(s)));
        assert_eq!(crate::heal_shield_power::of(s,0),0.);
    });
    second.run(|s| {crate::heal_shield_power::on_match_tick(s);assert_eq!(crate::heal_shield_power::current_game(),Some(crate::heal_shield_power::game_of(s)));});
    let mut ordinary=make("mlbb_dagger",false,None);
    first.run(|s| {ordinary.owns_effects(s,0);assert_eq!(crate::heal_shield_power::current_game(),Some(crate::heal_shield_power::game_of(s)));assert_eq!(crate::heal_shield_power::of(s,0),0.);});
}

#[test]
fn legacy_windtalker_shares_typhoon_cooldown_and_activates_when_selected() {
    let mut host = Host::new();
    host.state.inventory = vec!["legacy_windtalker".into(), "windtalker".into()];
    let mut legacy = make("legacy_windtalker", false, None);
    let mut modern = make("windtalker", false, None);
    fn attack(item: &mut MlbbItem, ctx: &mut StableSim<'_>) {
        item.on_attack(ctx, 0, 1, &mut 100, DamageTypeV1::Ad, AttackTypeV1::BaseAttack, false);
    }
    host.run(|ctx| {
        rules::on_match_start(ctx);
        attack(&mut legacy, ctx);
        attack(&mut modern, ctx);
        assert_eq!(rules::item_ready(ctx, 0, "windtalker"), ticks(4.));
    });
    assert!(host.state.buffs.is_empty());
    host.state.inventory.pop();
    host.state.tick = 1;
    host.run(|ctx| attack(&mut legacy, ctx));
    assert!(host.state.buffs.is_empty());
    for tick in 2..=5 {
        host.state.tick = tick;
        host.run(|ctx| attack(&mut legacy, ctx));
        assert!(host.state.buffs.is_empty());
    }
    host.state.tick = ticks(4.);
    host.run(|ctx| attack(&mut legacy, ctx));
    assert!(host.state.buffs.iter().any(|buff| {
        buff.name() == "mlbb_legacy_windtalker_activate" && buff.move_speed_mult == 10
    }));
}

#[test]
fn deadly_blade_applies_shared_lifebane_on_basic_hits_only() {
    let mut host = Host::new();
    host.state.inventory = vec!["deadly_blade".into(), "sea_halberd".into()];
    let mut blade = make("deadly_blade", false, None);
    let mut halberd = make("sea_halberd", false, None);
    host.run(|ctx| {
        blade.on_attack(ctx, 0, 1, &mut 100, DamageTypeV1::Ad, AttackTypeV1::Skill, false);
    });
    assert!(host.state.buffs.is_empty());
    host.run(|ctx| {
        blade.on_attack(ctx, 0, 1, &mut 100, DamageTypeV1::Ad, AttackTypeV1::BaseAttack, false);
        halberd.on_attack(ctx, 0, 1, &mut 100, DamageTypeV1::Ad, AttackTypeV1::Skill, false);
        rules::shield(ctx, 1, 100, ticks(1.));
    });
    assert_eq!(host.state.buffs.len(), 2);
    let expected_durations = [ticks(1.5), ticks(3.)];
    for (buff, duration) in host.state.buffs.iter().zip(expected_durations) {
        assert_eq!(buff.name(), "mlbb_shared_lifebane");
        assert_eq!(buff.heal_reduce, 40);
        assert_eq!(buff.duration_tick, duration);
    }
    assert_eq!(host.state.shields, vec![(1, 60)]);
}

#[test]
fn soul_steal_awards_once_and_carries_progress_through_upgrade_and_death() {
    let mut host = Host::new();
    host.state.inventory = vec!["spirit_wheel".into(), "soul_scroll".into()];
    let mut wheel = make("spirit_wheel", false, None);
    let mut scroll = make("soul_scroll", false, None);
    host.run(|sim| {
        wheel.on_assist(sim, 0, 0);
        scroll.on_assist(sim, 0, 0);
    });
    assert_eq!((wheel.stacks, scroll.stacks), (0, 3));

    host.state.tick = 1;
    host.run(|sim| {
        for _ in 0..3 {
            scroll.on_kill(sim, 0, 0, 0, 1);
        }
    });
    assert_eq!((scroll.permanent, scroll.stacks), (6, 3));
    let carry = scroll.on_upgrade("mythical_soul_scroll");
    let mut mythical = make("soul_scroll", true, None);
    mythical.on_upgraded_from("soul_scroll", carry);
    assert_eq!((mythical.permanent, mythical.stacks), (6, 3));

    host.state.tick = 2;
    host.state.inventory = vec!["mythical_soul_scroll".into()];
    host.run(|sim| {
        rules::on_match_tick(sim);
        mythical.on_dead(sim, 0);
    });
    assert_eq!((mythical.permanent, mythical.stacks), (6, 0));

    host.state.tick = 3;
    host.state.inventory.clear();
    host.run(|sim| {
        rules::on_match_tick(sim);
        assert!(rules::item_memory(sim, 0, "soul_scroll").is_none());
    });
}

#[test]
fn tranquility_improves_healing_but_leaves_shields_to_oracle() {
    let mut host = Host::new();
    host.state.inventory = vec!["boots_of_tranquility".into()];
    host.run(|sim| {
        rules::note_boot_healing(sim, 0, &rules::inventory(sim, 0));
        let game = crate::heal_shield_power::game_of(sim);
        assert_eq!(rules::recipient_gain(game, 0, 100, false), 110);
        assert_eq!(rules::recipient_gain(game, 0, 100, true), 100);
    });

    host.state.tick = 1;
    host.state.inventory.push("oracle".into());
    host.run(|sim| {
        rules::on_match_tick(sim);
        rules::note_boot_healing(sim, 0, &rules::inventory(sim, 0));
        rules::note_oracle(sim, 0, 25);
        let game = crate::heal_shield_power::game_of(sim);
        assert_eq!(rules::recipient_gain(game, 0, 100, false), 125);
        assert_eq!(rules::recipient_gain(game, 0, 100, true), 125);
    });
    host.state.inventory.clear();
    host.state.tick = 3;
    host.run(|sim| {
        rules::on_match_tick(sim);
        rules::note_boot_healing(sim, 0, &rules::inventory(sim, 0));
        assert_eq!(rules::recipient_gain(crate::heal_shield_power::game_of(sim), 0, 100, false), 100);
    });
}

#[test]
fn runner_waits_for_the_idle_window_and_ends_on_damage() {
    let mut host = Host::new();
    host.state.inventory = vec!["ancient_ghostatue".into()];
    let mut gear = make("ancient_ghostatue", false, None);
    let name = "mlbb_shared_runner";
    host.state.tick = ticks(4.);
    host.run(|sim| gear.update(sim, 0, 0));
    assert!(host.state.buffs.iter().all(|buff| buff.name() != name));

    host.state.tick = ticks(6.);
    host.run(|sim| gear.update(sim, 0, 0));
    assert!(host.state.buffs.iter().any(|buff| {
        buff.name() == name && buff.move_speed_mult == 12
    }));
    host.run(|sim| gear.on_damaged(sim, 0, 0, 1, 40, DamageTypeV1::Ad, AttackTypeV1::BaseAttack, false));
    assert!(host.state.removed_buffs.iter().any(|(_, removed)| removed == name));
}

#[test]
fn exchange_does_not_transfer_revival_to_crown_or_refresh_rebought_immortality() {
    for myth in [false, true] {
        let mut host = Host::new();
        host.state.inventory = vec!["immortality".into()];
        let mut old = make("immortality",false,None);
        host.run(|sim| {
            rules::on_match_start(sim);
            simulate_immortal(&mut old, sim);
            rules::note_immortal_hit(crate::heal_shield_power::game_of(sim),0,0,1,0,1);
            simulate_immortal(&mut old, sim);
            assert!(rules::immortal_recovery_pending(sim,0));
        });
        assert_eq!(host.state.banishes.len(),1);
        host.state.tick=ticks(2.5);
        host.run(|sim|simulate_immortal(&mut old,sim));
        let until=old.ready;
        assert!(until>host.state.tick);
        crate::swaps::trading(true);
        let mut crown=make("winter_crown",false,None);
        let carry=old.on_upgrade("winter_crown");
        crown.on_upgraded_from("immortality",carry);
        crate::swaps::trading(false);
        assert_eq!(carry,0);
        assert_eq!(crown.ready,0);
        host.state.inventory=vec!["winter_crown".into()];
        host.state.tick+=30;
        host.run(|sim|rules::on_match_tick(sim));
        host.state.hp[0] = 250;
        host.state.targetable = true;
        host.run(|sim| crown.update(sim, 0, 0));
        assert_eq!(host.state.banish_visuals.last().unwrap().0, "mlbb_winter_frozen");
        assert_eq!(host.state.banishes.len(), 2);
        host.state.tick += ticks(2.5);
        host.state.targetable = true;
        host.run(|sim| crown.update(sim, 0, 0));
        assert_eq!(host.state.banishes.len(), 2);
        let mut rebought=make("immortality",myth,None);
        host.state.inventory=vec![rebought.key()];
        host.state.tick=until-1;
        host.run(|sim| {
            rules::on_match_tick(sim);
            simulate_immortal(&mut rebought,sim);
            assert_eq!(rebought.ready,until);
            assert_eq!(rules::note_immortal_hit(crate::heal_shield_power::game_of(sim),0,sim.tick(),1000,0,1200),1200);
        });
        host.state.tick=until;
        host.run(|sim| {
            rules::on_match_tick(sim);
            simulate_immortal(&mut rebought,sim);
            assert_eq!(rules::note_immortal_hit(crate::heal_shield_power::game_of(sim),0,sim.tick(),1000,0,1200),999);
            simulate_immortal(&mut rebought,sim);
        });
        assert_eq!(host.state.banishes.len(),3);
    }
}

#[test]
fn selling_immortality_and_rebuying_a_new_copy_retains_the_original_deadline() {
    let mut host = Host::new();
    host.state.inventory = vec!["immortality".into()];
    host.state.hp[0] = 1;
    let mut original = make("immortality", false, None);
    host.run(|s| {
        simulate_immortal(&mut original, s);
        rules::note_immortal_hit(crate::heal_shield_power::game_of(s), 0, 0, 1, 0, 1);
        simulate_immortal(&mut original, s);
    });
    let deadline = original.ready;
    assert_eq!(deadline, ticks(210.));
    host.state.tick = ticks(2.5);
    host.run(|s| simulate_immortal(&mut original, s));
    assert_eq!(host.state.banishes.len(), 1);
    assert_eq!(host.state.shields.len(), 1);
    host.state.inventory.clear();
    drop(original);
    host.state.tick += 1;
    host.run(|s| assert_eq!(rules::item_ready(s, 0, "immortality"), deadline));
    host.state.buffs.clear();
    host.state.tick += 10;
    host.state.inventory = vec!["immortality".into()];
    let mut rebought = make("immortality", false, None);
    host.run(|s| simulate_immortal(&mut rebought, s));
    assert_eq!(rebought.ready, deadline);
    host.state.tick = deadline - 1;
    host.state.inventory = vec!["mythical_immortality".into()];
    let mut upgrade = make("immortality", true, None);
    host.run(|s| simulate_immortal(&mut upgrade, s));
    assert_eq!(upgrade.ready, deadline);
    assert!(host.state.buffs.iter().all(|b| b.name() != visuals::IMMORTALITY_READY));
    assert_eq!(host.state.banishes.len(), 1);
    host.state.tick = deadline;
    host.run(|s| simulate_immortal(&mut upgrade, s));
    assert!(host.state.buffs.iter().any(|b| b.name() == visuals::IMMORTALITY_READY));
}

#[test]
fn necklace_heals_on_a_real_level_up_even_out_of_combat() {
    unsafe extern "C" fn eleven(_: *const c_void,_:EntityHandleV1)->usize {11}
    let mut h=Host::new();
    h.state.hp[0]=420;
    h.state.inventory=vec!["necklace_of_durance".into()];
    let mut gear=make("necklace_of_durance",false,None);
    for now in [360,420,480] {
        h.state.tick=now;
        h.run(|sim|gear.update(sim,0,0));
    }
    assert!(h.state.heals.is_empty());
    h.table.entity_level=Some(eleven);
    for now in [540,570,600,630,660,690,720] {
        h.state.tick=now;
        h.run(|sim|gear.update(sim,0,0));
    }
    assert_eq!(h.state.heals,vec![(0,50);4]);
    let mut repurchased=make("necklace_of_durance",false,None);
    for now in [750,780,810] {
        h.state.tick=now;
        h.run(|sim|repurchased.update(sim,0,0));
    }
    assert_eq!(h.state.heals.len(),4);
}

#[test]
fn modern_rapid_leaves_runner_to_ghostatue_in_both_orders() {
    unsafe extern "C" fn seed(_: *const c_void)->u64 {71313}
    let rules=crate::loadout::Rules{modern_boots:true,..Default::default()};
    crate::shop_mode::with_test_rules(71313,rules,|| {
        for inventory in [vec!["rapid_boots"],vec!["ancient_ghostatue"],
            vec!["rapid_boots","ancient_ghostatue"],vec!["ancient_ghostatue","rapid_boots"]] {
            let mut h=Host::new();
            h.table.seed=Some(seed);
            h.state.inventory=inventory.iter().map(|s|s.to_string()).collect();
            let mut gear:Vec<_>=inventory.iter().map(|&key|make(key,false,None)).collect();
            let bonus=inventory.contains(&"ancient_ghostatue");
            for t in [4.,5.,6.] {
                h.state.tick=ticks(t);
                h.state.buffs.clear();
                h.run(|sim|for g in &mut gear {g.update(sim,0,0)});
                let observed=h.state.buffs.iter().filter(|b|b.name()=="mlbb_shared_runner").map(|b|b.move_speed_mult).sum::<i32>();
                assert_eq!(observed,if t>5. && bonus{12}else{0},"{inventory:?} at {t}");
            }
            h.state.removed_buffs.clear();
            h.run(|sim|for g in &mut gear {g.on_damaged(sim,0,0,1,15,DamageTypeV1::Ad,AttackTypeV1::BaseAttack,false)});
            assert_eq!(h.state.removed_buffs.iter().any(|(_,s)|s=="mlbb_shared_runner"),bonus);
        }
    })
}

#[test]
fn sdk_sustain_counts_one_callback_with_two_items_and_uses_original_rates() {
    unsafe extern "C" fn seed(_: *const c_void)->u64 {71314}
    unsafe extern "C" fn side(_: *const c_void,e:EntityHandleV1)->usize {e.id().unwrap()}
    let rules=crate::loadout::Rules{
        stats:crate::loadout::Profile{balance:crate::loadout::Balance::Original,..Default::default()},
        ..Default::default()
    };
    crate::shop_mode::with_test_rules(71314,rules,|| {
        let mut h=Host::new();
        h.table.seed=Some(seed);
        h.table.entity_team=Some(side);
        h.state.inventory=vec!["rapid_boots".into(),"haas_claws".into()];
        h.state.hp[0]=500;
        h.run(|sim|{
            rules::note_inventory(sim);
            for key in ["rapid_boots","haas_claws"] {
                rules::sdk_sustain(sim,0,1,key,AttackTypeV1::BaseAttack,100);
                rules::sdk_sustain(sim,0,1,key,AttackTypeV1::Skill,100);
            }
        });
        h.state.tick=1;
        h.run(rules::recover_sustain);
        assert_eq!(h.state.heals,vec![(0,20)]);
    });
}

#[test]
fn rc6_spellblade_has_one_owner_in_both_orders_and_all_tiers() {
    let mut outcomes = Vec::new();
    for reverse in [false, true] {
        for a in [false, true] {
            for b in [false, true] {
                let mut host = Host::new();
                let mut items = [
                    make("calamity_reaper", a, None),
                    make("starlium_scythe", b, None),
                ];
                if reverse {
                    items.reverse();
                }
                host.state.inventory = items.iter().map(|x| x.key()).collect();
                let owner = rules::selected(&host.state.inventory, "calamity")
                    .unwrap()
                    .to_owned();
                host.run(|s| {
                    for item in &mut items {
                        item.update(s, 0, 0)
                    }
                });
                host.state.tick = 1;
                host.state.cd[2] = 600;
                host.run(|s| {
                    for item in &mut items {
                        item.update(s, 0, 0);
                        assert!(item.armed > 1);
                        item.on_attack(
                            s,
                            0,
                            1,
                            &mut 100,
                            DamageTypeV1::Ad,
                            AttackTypeV1::BaseAttack,
                            false,
                        );
                    }
                });
                host.state.tick = 2;
                host.run(|s| {
                    for item in &mut items {
                        item.update(s, 0, 0)
                    }
                });
                let actual: Vec<_> = items
                    .iter()
                    .filter(|x| x.ready > 0)
                    .map(|x| x.key())
                    .collect();
                println!(
                    "order={:?} intended={owner} actual={actual:?} hits={:?}",
                    host.state.inventory, host.state.typed
                );
                outcomes.push(actual == [owner] && host.state.typed.len() == 1);
            }
        }
    }
    assert!(outcomes.iter().all(|x| *x), "{outcomes:?}");
}

#[test]
fn rc6_defensive_actives_wait_for_each_other() {
    for wind_first in [false, true] {
        let mut h = Host::new();
        h.state.hp[0] = 250;
        let mut wind = make("wind_of_nature", false, None);
        let mut crown = make("winter_crown", false, None);
        h.state.inventory = vec![wind.key(), crown.key()];
        let hit = |s: &mut StableSim<'_>, wind: &mut MlbbItem| {
            wind.on_damaged(s, 0, 0, 1, 10, DamageTypeV1::Ad, AttackTypeV1::Skill, false)
        };
        h.run(|s| {
            if wind_first {
                hit(s, &mut wind);
            }
            crown.update(s, 0, 0);
            if !wind_first {
                hit(s, &mut wind);
            }
        });
        assert_eq!(wind.ready > 0, wind_first);
        assert_eq!(crown.ready > 0, !wind_first);
        h.state.tick = ticks(2.) + 1;
        h.state.targetable = true;
        h.run(|s| {
            hit(s, &mut wind);
            crown.update(s, 0, 0);
        });
        assert!(wind.ready > 0 && crown.ready > 0);
    }
}

#[test]
fn rc6_callback_inventory_is_local_fresh_and_cleared_on_restart() {
    let mut h = Host::new();
    h.state.tick = 10;
    h.state.inventory = vec!["starlium_scythe".into(), "mythical_calamity_reaper".into()];
    h.run(|s| rules::note_inventory(s));
    h.state.inventory.clear();
    h.state.tick += 1;
    h.run(|s| {
        assert!(rules::active(s, 0, "mythical_calamity_reaper", "calamity"));
        assert!(!rules::active(s, 0, "starlium_scythe", "calamity"));
        assert!(rules::inventory(s, 1).is_empty());
    });
    h.state.inventory.push("oracle".into());
    h.run(|s| assert_eq!(rules::inventory(s, 0), ["oracle"]));
    h.state.inventory.clear();
    h.state.tick += 1;
    h.run(|s| assert!(rules::inventory(s, 0).is_empty()));
    h.state.tick = 10;
    h.run(|s| {
        rules::on_match_start(s);
        assert!(rules::inventory(s, 0).is_empty());
    });
}

#[test]
fn rc6_role_penalties_use_class_and_keep_incomplete_stacks() {
    use crate::champion_traits::Class::*;
    for (class, war, belt, rose) in [
        (None, 1, 1, 1),
        (Some(Melee), 1, 1, 1),
        (Some(Tank), 1, 1, 2),
        (Some(Util), 2, 1, 2),
        (Some(Range), 2, 2, 2),
        (Some(Magician), 2, 2, 2),
        (Some(Assassin), 1, 2, 2),
    ] {
        assert_eq!(role_divisor("war_axe", class), war);
        assert_eq!(role_divisor("thunder_belt", class), belt);
        assert_eq!(role_divisor("rose_gold_meteor", class), rose);
    }
    let d = role_divisor("thunder_belt", Some(Range));
    assert_eq!([1, 2, 3, 4].map(|n| n / d), [0, 1, 1, 2]);
}

#[test]
fn rc6_spellblade_leaves_divine_justice_and_azure_blade_independent() {
    let mut h = Host::new();
    let mut items = [
        "endless_battle",
        "azure_blade",
        "starlium_scythe",
        "calamity_reaper",
    ]
    .map(|k| make(k, false, None));
    h.state.inventory = items.iter().map(|i| i.key()).collect();
    h.state.tick = 10;
    h.run(|s| {
        for item in &mut items {
            item.armed = 100;
            item.on_attack(
                s,
                0,
                1,
                &mut 100,
                DamageTypeV1::Ad,
                AttackTypeV1::BaseAttack,
                false,
            );
        }
    });
    assert_eq!(
        items.each_ref().map(|x| x.ready > 0),
        [true, true, true, false]
    );
    assert_eq!(items[3].armed, 0);
    h.state.inventory.remove(2);
    h.state.tick += 1;
    h.run(|s| {
        items[3].armed = 100;
        items[3].on_attack(
            s,
            0,
            1,
            &mut 100,
            DamageTypeV1::Ad,
            AttackTypeV1::BaseAttack,
            false,
        );
    });
    assert_eq!(items[3].ready, 0);
}

#[test]
fn marker_mutations_match_while_only_the_viewer_draws() {
    fn observe(kind: SimOriginKindV1) -> (Vec<(String,usize)>,Vec<(usize,String)>,usize) {
        let mut host = Host::new();
        host.state.sim_kind = kind.code();
        host.run(|sim| {
            for name in [visuals::IMMORTALITY_READY, visuals::CURSED_WISPS, visuals::MOLTEN_WISPS] {
                let mut next = 0;
                visuals::keep_aura(sim, 0, name, true, &mut next);
                visuals::keep_aura(sim, 0, name, true, &mut next);
                visuals::keep_aura(sim, 0, name, false, &mut next);
            }
            visuals::timed_marker(sim, 1, visuals::SCORCH_EMBERS, 60);
            visuals::play(sim, "mlbb_sky_piercer_execute", 0, 1);
        });
        (host.state.buffs.iter().map(|b| (b.name().to_string(), b.duration_tick)).collect(),
            host.state.removed_buffs.clone(), host.state.view_effects.len())
    }
    let (server, removed, rendered) = observe(SimOriginKindV1::ServerPresim);
    let (live, live_removed, shown) = observe(SimOriginKindV1::ClientMatchView);
    assert_eq!(live.len(), 4);
    assert_eq!(server, live);
    assert_eq!(removed, live_removed);
    assert_eq!((rendered, shown), (0, 1));
}

#[test]
fn lethal_followups_have_a_finite_guard_during_accepted_stasis() {
    for mythical in [false,true] {
        let mut host = Host::new();
        let mut gear = make("immortality", mythical, None);
        host.state.hp[0] = 1;
        host.run(|s| {
            simulate_immortal(&mut gear,s);
            rules::note_immortal_hit(crate::heal_shield_power::game_of(s),0,s.tick(),1,0,1000);
            simulate_immortal(&mut gear,s);
        });
        let b=host.state.buffs.iter().find(|b|b.name()=="mlbb_immortality_revive").unwrap();
        assert!(b.undying);
        assert_eq!((b.duration_kind,b.duration_tick),(BuffDurationV1::Time.code(),150));
        let mut host=Host::new();
        host.state.hp[0]=100;
        let mut crown=make("winter_crown",mythical,None);
        host.run(|s|crown.update(s,0,0));
        let b=host.state.buffs.iter().find(|b|b.name()=="mlbb_winter_crown_frozen").unwrap();
        assert!(b.undying);
        assert_eq!((b.duration_kind,b.duration_tick),(BuffDurationV1::Time.code(),120));
    }
}

#[test]
fn frozen_health_survives_direct_debits_and_expires_with_crown() {
    for mythical in [false, true] {
        let mut h = Host::new();
        let mut item = make("winter_crown", mythical, None);
        h.state.hp[0] = 50;
        h.run(|s| item.update(s, 0, 0));
        let begin = h.state.tick;
        h.state.targetable = false;
        for (elapsed, hp, expected) in [(10,1,50), (60,89,89), (119,1,89), (120,1,1)] {
            h.state.tick = begin + elapsed;
            h.state.hp[0] = hp;
            h.run(|s| item.update(s, 0, 0));
            assert_eq!(h.state.hp[0],expected);
        }
    }
}
