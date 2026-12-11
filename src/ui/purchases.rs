//! Read-only purchase receipts on the game's set result.
use std::{sync::{Arc, Mutex}, fmt::Write};
use mod_api_stable::{ClientSceneKindV1, StableClient, UiEventKindV1};

use crate::purchase_timeline::{self, Purchase, Timeline};

const PAGE: usize = 10;
const OPEN: &str = "mlbb_open_purchases";
const PANEL: &str = "mlbb_purchase_timeline";
const BUTTONS: [&str; 7] = ["close", "both", "blue", "red", "champion", "previous", "next"];

#[derive(Default)]
struct View {
    surface: &'static str,
    visible: bool,
    can_advance: bool,
    dirty: bool,
    side: Option<u8>,
    champion: Option<String>,
    page: usize,
    seed: Option<u64>,
    data: Option<Arc<Timeline>>,
    lookup_delay: u8,
}

static VIEW: Mutex<Option<View>> = Mutex::new(None);
static EVENTS: super::Registered = super::Registered::new(event);

fn button(id: &str, x: u16, y: u16, width: u16, name: &str, primary: bool) -> String {
    let text = super::button_text(name, 16, false);
    let style = if primary { "primary_button" } else { "tertiary_button" };
    format!(r#"#{id}:color_icon_button {{@"asset/base/style/main#{style}"; x:{x}px; y:{y}px; width:{width}px; height:36px; {text}}}"#)
}

fn label(id: &str, x: u16, y: u16, width: u16, size: u8, color: &str, text: &str) -> String {
    let text = super::options_dialog::escape(text);
    format!(r#"#{id}:label {{@"asset/base/style/main#label"; x:{x}px; y:{y}px; width:{width}px; height:34px; size:{size}; align_y:Center; color:#{color}; ignore_event:true; text:"{text}"; }}"#)
}

fn permits(side: Option<u8>, purchase: &Purchase) -> bool {
    side.is_none_or(|side| purchase.side == side)
}

fn selectable_champions(view: &View) -> Vec<String> {
    let Some(data) = &view.data else { return Vec::new() };
    let mut values = data.purchases.iter()
        .filter(|p| permits(view.side, p))
        .map(|p| p.champion.clone())
        .collect::<Vec<_>>();
    values.sort_unstable();
    values.dedup();
    values
}

fn event(ctx: &mut StableClient<'_>) {
    let Some(event) = ctx.ui_current_event() else { return };
    if !matches!(event.kind, Some(UiEventKindV1::Click) | None) {
        return;
    }
    let Ok(mut lock) = VIEW.lock() else { return };
    let view = lock.get_or_insert_with(View::default);
    match event.path.rsplit('.').next().unwrap_or_default() {
        OPEN => view.visible = true,
        "close" => view.visible = false,
        side @ ("both" | "blue" | "red") => {
            view.side = match side { "blue" => Some(0), "red" => Some(1), _ => None };
            view.champion = None;
            view.page = 0;
        }
        "champion" => {
            let ids = selectable_champions(view);
            let next = match &view.champion {
                Some(id) => ids.iter().position(|key| key == id).map_or(ids.len(), |n| n + 1),
                None => 0,
            };
            view.champion = ids.get(next).cloned();
            view.page = 0;
        }
        "previous" => view.page = view.page.saturating_sub(1),
        "next" if view.can_advance => view.page += 1,
        _ => return,
    }
    view.dirty = true;
}

fn champion_name(lang: &str, key: &str) -> String {
    crate::game_text::champion_name(lang, key).unwrap_or(key).to_owned()
}

fn panel(view: &mut View) -> String {
    let lang = crate::patches::text::game_language();
    let data = view.data.as_deref().map(|data| data.purchases.as_slice()).unwrap_or_default();
    let filtered = data.iter().filter(|p| {
        permits(view.side, p) && view.champion.as_ref().is_none_or(|champion| *champion == p.champion)
    }).collect::<Vec<_>>();
    let pages = filtered.len().div_ceil(PAGE).max(1);
    view.page = view.page.min(pages - 1);
    view.can_advance = view.page + 1 < pages;

    let mut layout = format!(r#"{PANEL}:color {{
        anchor_x:0.5; pivot_x:0.5; anchor_y:0.5; pivot_y:0.5;
        width:1120px; height:644px; color:#5a6475ff; stroke:1;
        back_color:#151922ff; rounding:Uniform {{rounding:12;}}
    "#);
    layout += &label("title", 24, 14, 650, 25, "f1f2f5ff", "Purchase Timeline");
    layout += &button("close", 970, 14, 125, "Close", false);
    layout += &button("both", 24, 66, 130, "Both teams", view.side.is_none());
    layout += &button("blue", 162, 66, 130, "Blue team", view.side == Some(0));
    layout += &button("red", 300, 66, 130, "Red team", view.side == Some(1));
    let filter = view.champion.as_deref().map(|c| champion_name(&lang, c))
        .unwrap_or_else(|| "All champions".to_owned());
    layout += &button("champion", 460, 66, 294, &format!("{filter}  ›"), false);
    for (name, x, w, title) in [("clock",24,78,"Time"), ("hero",112,200,"Champion"),
        ("side",322,105,"Team"), ("equipment",445,262,"Item"), ("purchase",733,270,"Purchase"),
        ("spent",989,110,"Gold spent")] {
        layout += &label(name, x, 111, w, 15, "a8b1c1ff", title);
    }
    if filtered.is_empty() {
        let text = if view.data.is_none() {
            "No purchase history was recorded for this match."
        } else {
            "No purchases match these filters."
        };
        layout += &label("empty", 24, 172, 900, 18, "a8b1c1ff", text);
    }

    for (index, p) in filtered.iter().skip(view.page * PAGE).take(PAGE).enumerate() {
        let y = 149 + index as u16 * 42;
        let t = p.tick / 60;
        let color = if p.side == 0 { "8aabffff" } else { "ff8f97ff" };
        let team = if p.side == 0 { "Blue" } else { "Red" };
        let item = crate::patches::text::item_name_in(&lang, &p.item)
            .or_else(|| crate::game_text::item_name(&lang, &p.item)).unwrap_or(&p.item);
        let base = p.item.strip_prefix("mythical_").unwrap_or(&p.item);
        let tier = crate::mlbb::catalog_rows().find(|entry| entry.0 == base).map_or(4, |entry| entry.2);
        let method = match (tier <= 3 && base == p.item, p.upgrade) {
            (true, false) => "Component",
            (true, true) => "Component upgrade",
            (false, false) => "Equipment",
            (false, true) => "Equipment upgrade",
        };
        let location = if p.field { " · In field" } else { "" };
        let bg = if index % 2 == 0 { "1c222dff" } else { "191e28ff" };
        let _ = write!(layout, r#" #row{index}:color {{ x:16px;y:{y}px;width:1088px;height:39px;color:#{bg};ignore_event:true;rounding:Uniform{{rounding:6;}} }}"#);
        layout += &label(&format!("time{index}"), 24, y + 2, 78, 17, "e3e8f1ff", &format!("{}:{:02}", t / 60, t % 60));
        layout += &label(&format!("hero{index}"), 112, y + 2, 206, 17, "f1f2f5ff", &champion_name(&lang, &p.champion));
        layout += &label(&format!("team{index}"), 322, y + 2, 100, 16, color, team);
        let frame = super::options_dialog::escape(&p.item);
        let icon_y = y + 5;
        let _ = write!(layout, r#" #icon{index}:image {{ x:445px; y:{icon_y}px;width:29px;height:29px;ignore_event:true; source:"asset/mlbb_items/aseprite_resources/ingame/item_icons_640X640";rect_tag:"{frame}"; }}"#);
        layout += &label(&format!("item{index}"), 485, y + 2, 240, 17, "f1f2f5ff", item);
        layout += &label(&format!("type{index}"), 733, y + 2, 277, 15, "bdc6d6ff", &format!("{method}{location}"));
        layout += &label(&format!("gold{index}"), 989, y + 2, 110, 17, "edc879ff", &format!("{} G", p.gold));
    }
    layout += &label("page", 24, 594, 425, 16, "a8b1c1ff",
        &format!("{} purchases · Page {} of {pages}", filtered.len(), view.page + 1));
    if view.page > 0 { layout += &button("previous", 800, 594, 135, "Previous", false); }
    if view.can_advance { layout += &button("next", 951, 594, 145, "Next", false); }
    layout.push('}');
    layout
}

fn root(ctx: &StableClient<'_>) -> Option<&'static str> {
    ["match_result", "set_result", "main", "match_result_ui"]
        .into_iter().find(|root| ctx.ui_exists(&format!("{root}.item_tooltip")))
}

pub(super) fn sync(ctx: &mut StableClient<'_>) {
    let live_result = ctx.client_scene_kind() == Some(ClientSceneKindV1::MatchResult);
    let replay_seed = purchase_timeline::replay_seed();
    let surface = if live_result {
        root(ctx)
    } else if replay_seed.is_some() && ctx.ui_exists("ingame.header.game_time.value") {
        Some("ingame")
    } else {
        None
    };
    let Some(root) = surface else {
        if let Ok(mut view) = VIEW.lock() {
            if let Some(previous) = view.take() {
                EVENTS.forget();
                ctx.ui_remove_node(&format!("{}.{}", previous.surface, PANEL));
                ctx.ui_remove_node(&format!("{}.{}", previous.surface, OPEN));
            }
        }
        return;
    };
    let Ok(mut lock) = VIEW.lock() else { return };
    if lock.as_ref().is_some_and(|view| view.surface != root) {
        *lock = None;
        EVENTS.forget();
    }
    let button_path = format!("{root}.{OPEN}");
    if !ctx.ui_exists(&button_path) {
        let text = super::button_text("Purchase Timeline", 18, false);
        let position = if live_result { "x:-34px; y:26px;" }
            else { "x:-20px; anchor_y:1; pivot_y:1; y:-16px;" };
        let source = format!(r#"{OPEN}:color_icon_button {{@"asset/base/style/main#tertiary_button";
            anchor_x:1; pivot_x:1; {position} width:232px; height:36px; {text} }}"#);
        if ctx.ui_spawn_source(root, &source) {
            EVENTS.register(ctx, &button_path);
        }
    }
    let view = lock.get_or_insert_with(|| View { surface: root, ..View::default() });
    let seed = if live_result { purchase_timeline::viewed_seed().or_else(crate::tactics::rendered_seed) }
        else { replay_seed };
    if let Some(seed) = seed {
        if view.seed != Some(seed) {
            view.data = None;
            view.seed = Some(seed);
            view.lookup_delay = 0;
            view.dirty = true;
        }
        if view.data.is_none() && view.lookup_delay == 0 {
            view.lookup_delay = 15;
            let data = if live_result {
                purchase_timeline::for_result(ctx, seed)
            } else {
                purchase_timeline::saved_result(ctx, seed)
            };
            if let Some(data) = data {
                view.data = Some(data);
                view.dirty = true;
            }
        }
        view.lookup_delay = view.lookup_delay.saturating_sub(1);
    }
    if !view.dirty { return; }
    view.dirty = false;
    let path = format!("{root}.{PANEL}");
    ctx.ui_remove_node(&path);
    if view.visible && ctx.ui_spawn_source(root, &panel(view)) {
        for button in BUTTONS {
            let cell = format!("{path}.{button}");
            if ctx.ui_exists(&cell) { EVENTS.register(ctx, &cell); }
        }
    }
}
