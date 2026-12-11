use mod_api_stable::{StableClient, UiEventKindV1};
use std::sync::atomic::{AtomicU8, Ordering};

use crate::shop_mode::{self, Mode};
use crate::strategy_ui::{toggle_off_style_sized, toggle_style_sized};

const NODE: &str = "mlbb_item_purchases";
const CELLS: [(&str, Mode); 2] = [
    ("fountain", Mode::Fountain),
    ("anywhere", Mode::Anywhere),
];

const SOURCE: &str = r#"
mlbb_item_purchases:empty {
    width:1160px; height:60px;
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
    #summary:label {
        @"asset/base/style/main#label";
        x:255px; y:42px; width:852px; height:16px; align_y:Center;
        size:13; color:#9da8baff; ignore_event:true;
    }
}
"#;

fn event(ctx: &mut StableClient<'_>) {
    let Some(event) = ctx.ui_current_event() else { return };
    if !matches!(event.kind, Some(UiEventKindV1::Click) | None)
        || super::options_row::locked_now(ctx)
    {
        return;
    }
    let Some((_, mode)) = CELLS.iter().find(|(name, _)| event.path.ends_with(name)) else { return };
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
    let appearance = mode as u8 | (u8::from(locked) << 1) | (u8::from(multiplayer) << 2);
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
    let note = if !crate::tactics::shop::available() {
        "This game build uses Fountain Only."
    } else if multiplayer {
        "Multiplayer uses Fountain Only."
    } else if locked {
        "Open a career between matches to change purchase rules."
    } else {
        "Saved for this career. Applies when the next match starts."
    };
    ctx.ui_set_properties(&format!("{row}.summary"), &format!(r#"text:"{note}";"#));
}
