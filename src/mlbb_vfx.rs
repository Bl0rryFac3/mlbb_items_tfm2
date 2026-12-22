use crate::ticks;
use mod_api_stable::{BuffV1, InputTargetV1, SimOriginKindV1, StableSim};

pub(crate) const IMMORTALITY_READY: &str = "mlbb_immortality_ready";
pub(crate) const CURSED_WISPS: &str = "mlbb_cursed_helmet_burning_soul_view";
pub(crate) const MOLTEN_WISPS: &str = "mlbb_molten_essence_burning_soul_view";
pub(crate) const SCORCH_EMBERS: &str = "mlbb_glowing_wand_scorch";

fn shows_view(ctx: &StableSim<'_>) -> bool {
    !ctx.sim_origin().is_some_and(|origin| origin.kind == SimOriginKindV1::ServerPresim.code())
}

pub(crate) fn play(ctx: &mut StableSim<'_>, name: &str, caster: usize, target: usize) {
    if !shows_view(ctx) {return}
    // Preserve the original replay renderer, all buff markers and spell cues.
    if crate::display_prefs::quality().shows(name) || ctx.sim_origin().is_some_and(|o|o.kind==SimOriginKindV1::ClientReplay.code()) {
        ctx.play_view_effect(name, caster, &InputTargetV1::target(target), 0, 0, 0);
    }
}

pub(crate) fn timed_marker(ctx: &mut StableSim<'_>, target: usize, name: &str, duration: usize) {
    // These markers are buffs in the engine. Adding one can refresh the
    // target's derived stats even if the marker has no stat modifiers.
    // Keep the mutation identical on both sides. Only gate actual drawing.
    let marker = BuffV1::timed(name, duration);
    if ctx.entity_stack_buff(target, &marker, 1, true) == 0 {
        crate::refresh_buff(ctx, target, name, &marker);
    }
}

pub(crate) fn keep_aura(
    ctx: &mut StableSim<'_>,
    target: usize,
    name: &str,
    active: bool,
    next_refresh: &mut usize,
) {
    if !active {
        if *next_refresh != 0 {
            ctx.entity_remove_buff(target, name);
            *next_refresh = 0;
        }
        return;
    }
    let now = ctx.tick();
    if now >= *next_refresh {
        // Bounded lifetime covers an item disappearing without an update or
        // death callback for that instance. Refresh before it can expire.
        timed_marker(ctx, target, name, ticks(0.6));
        *next_refresh = now + ticks(0.5);
    }
}
