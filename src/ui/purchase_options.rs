use mod_api_stable::{StableClient, UiEventKindV1};
use std::sync::atomic::{AtomicU8, Ordering};

use crate::shop_mode::{self, Mode, Swaps};
use crate::strategy_ui::{toggle_off_style_sized, toggle_style_sized};

const NODE: &str = "mlbb_item_purchases";
const CELLS: [(&str, Mode); 2] = [("fountain", Mode::Fountain), ("anywhere", Mode::Anywhere)];

const SWAP_CELLS: [(&str, Swaps); 3] = [
    ("off", Swaps::Off),
    ("conservative", Swaps::Conservative),
    ("adaptive", Swaps::Adaptive),
];

const SOURCE: &str = r#"
mlbb_item_purchases:empty {
    width:1160px; height:108px;
    #header:label {
        @"asset/base/style/main#label";
        width:240px; height:40px; align_y:Center; size:16; text:"Item Purchases";
    }
    #options:color {
        x:255px; width:852px; height:40px;
        padding:{ left:3px; right:3px; top:4px; bottom:4px; }
        color:#4a4c56ff; stroke:1; back_color:#00000000;
        child_type:LeftToRight { spacing:0px; }
        rounding:Uniform { rounding:8; }
        #fountain:color_selectable { @"asset/base/style/main#strategy_option"; width:423px; height:32px; }
        #anywhere:color_selectable { @"asset/base/style/main#strategy_option"; width:423px; height:32px; }
    }
    #swap_label:label {
        @"asset/base/style/main#label";
        y:48px; width:240px; height:40px; align_y:Center; size:16; text:"Late-game swaps";
    }
    #swap:color {
        x:255px; y:48px; width:852px; height:40px;
        padding:{ left:3px; right:3px; top:4px; bottom:4px; }
        color:#4a4c56ff; stroke:1; back_color:#00000000;
        child_type:LeftToRight { spacing:0px; }
        rounding:Uniform { rounding:8; }
        #off:color_selectable { @"asset/base/style/main#strategy_option"; width:282px; height:32px; }
        #conservative:color_selectable { @"asset/base/style/main#strategy_option"; width:282px; height:32px; }
        #adaptive:color_selectable { @"asset/base/style/main#strategy_option"; width:282px; height:32px; }
    }
    #summary:label {
        @"asset/base/style/main#label";
        x:255px; y:90px; width:852px; height:16px; align_y:Center;
        size:13; color:#9da8baff; ignore_event:true;
    }
}
"#;

fn event(ctx: &mut StableClient<'_>) {
    let Some(event) = ctx.ui_current_event() else {
        return;
    };
    if !matches!(event.kind, Some(UiEventKindV1::Click) | None) || super::options_row::locked_now(ctx) {
        return;
    }
    if let Some((_, policy)) = SWAP_CELLS.iter().find(|(name, _)| event.path.ends_with(name)) {
        shop_mode::request_swaps(*policy);
        return;
    }
    let Some((_, mode)) = CELLS.iter().find(|(name, _)| event.path.ends_with(name)) else {
        return;
    };
    shop_mode::request(*mode);
}

pub(super) fn sync(ctx: &mut StableClient<'_>, parent: &str, visible: bool) {
    static PAINTED: AtomicU8 = AtomicU8::new(u8::MAX);

    let row = format!("{parent}.{NODE}");
    let fresh = !ctx.ui_exists(&row);
    if fresh {
        if !visible || !ctx.ui_spawn_source(parent, SOURCE) {
            return;
        }
        for (name, _) in SWAP_CELLS {
            ctx.ui_register_path_events(&format!("{row}.swap.{name}"), event);
        }
        for (name, _) in CELLS {
            ctx.ui_register_path_events(&format!("{row}.options.{name}"), event);
        }
    }
    ctx.ui_set_visible(&row, visible);
    if !visible {
        return;
    }
    let multiplayer = crate::multiplayer::active();
    let locked = !shop_mode::editable(ctx) || super::options_row::locked_now(ctx);
    let mode = shop_mode::selected();
    let supported = crate::tactics::shop::swaps_available() && !multiplayer;
    let policy = if supported { shop_mode::swaps() } else { Swaps::Off };
    let appearance =
        ((policy as u8) << 3) | mode as u8 | (u8::from(locked) << 1) | (u8::from(multiplayer) << 2);
    if PAINTED.swap(appearance, Ordering::Relaxed) == appearance && !fresh {
        return;
    }

    for (name, cell_mode) in CELLS {
        let selected = mode == cell_mode;
        let style = if locked {
            toggle_off_style_sized(selected, 16)
        } else {
            toggle_style_sized(selected, 16)
        };
        ctx.ui_set_properties(
            &format!("{row}.options.{name}"),
            &format!(r#"{style} text:"{}";"#, cell_mode.label()),
        );
    }
    for (name, choice) in SWAP_CELLS {
        let style = if locked || !supported {
            toggle_off_style_sized(policy == choice, 16)
        } else {
            toggle_style_sized(policy == choice, 16)
        };
        ctx.ui_set_properties(
            &format!("{row}.swap.{name}"),
            &format!(r#"{style} text:"{}";"#, choice.label()),
        );
    }
    let note = if !crate::tactics::shop::available() {
        "This game build uses Fountain Only."
    } else if multiplayer {
        "Multiplayer uses Classic Jungle and Fountain Only. Swaps are disabled."
    } else if !supported {
        "Equipment swaps are unavailable for this build."
    } else if locked {
        "Open a career between matches to change purchase rules."
    } else {
        match (policy, mode) {
            (Swaps::Off, _) => {
                "Saved per career. Changes apply next match. Swaps require six finished items."
            }
            (Swaps::Conservative, _) => {
                "At six finished items, each champion can swap once at base. Refunds are 50% of gold paid."
            }
            (Swaps::Adaptive, Mode::Fountain) => {
                "One swap at base per champion. Enable Buy Anywhere for field swaps. Refunds are 50%."
            }
            (Swaps::Adaptive, Mode::Anywhere) => {
                "One swap anywhere at six finished items. Refunds are 50%. Pins, boots and role gear stay."
            }
        }
    };
    ctx.ui_set_properties(&format!("{row}.summary"), &format!(r#"text:"{note}";"#));
}
