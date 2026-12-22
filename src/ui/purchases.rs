//! Read-only purchase receipts on the game's set result.
use std::{sync::{Arc, Mutex}, fmt::Write};
use mod_api_stable::{ClientSceneKindV1, StableClient, UiEventKindV1};

use crate::purchase_timeline::{self, Purchase, Timeline};

const PAGE: usize = 10;
const OPEN: &str = "mlbb_open_purchases";
const PANEL: &str = "mlbb_purchase_timeline";
const BUTTONS: [&str; 9] = ["impact", "trades", "close", "both", "blue", "red", "champion", "previous", "next"];

#[derive(Default)]
struct View {
    surface: &'static str,
    visible: bool,
    can_advance: bool,
    trades: bool,
    impact: bool,
    dirty: bool,
    side: Option<u8>,
    champion: Option<String>,
    page: usize,
    seed: Option<u64>,
    data: Option<Arc<Timeline>>,
    lookup_delay: u8,
    version: u64,
}

// Read only the last watched match in this career, not a second item log.
pub(super) fn recent_items()->std::collections::BTreeSet<String>{
    purchase_timeline::recent_items()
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
    format!(r#"#{id}:label {{@"asset/base/style/main#label"; x:{x}px; y:{y}px; width:{width}px; height:34px; size:{size}; fit_width:true; align_y:Center; color:#{color}; ignore_event:true; text:"{text}"; }}"#)
}

fn permits(side: Option<u8>, purchase: &Purchase) -> bool {
    side.is_none_or(|side| purchase.side == side)
}

fn selectable_champions(view: &View) -> Vec<String> {
    let Some(data) = &view.data else { return Vec::new() };
    if view.impact {
        let mut values:Vec<_>=data.impact.iter().filter(|r|view.side.is_none_or(|side|side==r.side))
            .map(|r|r.champion.clone()).collect();
        values.sort_unstable();
        values.dedup();
        return values;
    }
    let mut values = data.purchases.iter()
        .filter(|p| permits(view.side, p) && (!view.trades || p.sale.is_some()))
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
    apply_click(view, event.path.rsplit('.').next().unwrap_or_default());
}

fn apply_click(view: &mut View, button: &str) {
    // The host may retain callbacks for earlier instances of this screen.
    // Each rendered panel can consume one action before sync repaints it.
    if view.dirty { return; }
    match button {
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
        "impact" if view.surface!="ingame" => {
            view.impact = !view.impact;
            view.trades=false;
            view.page=0;
            view.champion=None;
        }
        "trades" if !view.impact => { view.trades = !view.trades; view.champion = None; view.page = 0; }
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
    // Keep a gutter between long sold names and their refund breakdown.
    // Both normal and exchange rows share the same icon and text origins.
    const ICON_X: u16 = 388;
    const ITEM_X: u16 = ICON_X + 40;
    const PURCHASE_X: u16 = 733;
    const ITEM_WIDTH: u16 = PURCHASE_X - ITEM_X - 16;
    let lang = crate::patches::text::game_language();
    let data = view.data.as_deref().map(|data| data.purchases.as_slice()).unwrap_or_default();
    let filtered = data.iter().filter(|p| {
        (!view.trades || p.sale.is_some()) && permits(view.side, p) && view.champion.as_ref().is_none_or(|champion| *champion == p.champion)
    }).collect::<Vec<_>>();
    let pages = filtered.len().div_ceil(PAGE).max(1);
    view.page = view.page.min(pages - 1);
    view.can_advance = view.page + 1 < pages;

    let mut layout = format!(r#"{PANEL}:color {{
        anchor_x:0.5; pivot_x:0.5; anchor_y:0.5; pivot_y:0.5;
        width:1120px; height:644px; color:#5a6475ff; stroke:1;
        back_color:#151922ff; rounding:Uniform {{rounding:12;}}
    "#);
    // A saved replay reads the original receipts, never simulated playback.
    let title = if view.surface == "ingame" {
        "Purchase Timeline · Original match"
    } else if view.impact {
        "Item Impact Report"
    } else {
        "Purchase Timeline"
    };
    layout += &label("title", 24, 14, 462, 25, "f1f2f5ff", title);
    if view.surface!="ingame" && view.data.as_ref().is_some_and(|r|!r.impact.is_empty()) {
        layout+=&button("impact",916,66,179,if view.impact {"Purchases"}else{"Item Impact"},true);
    }
    if !view.impact && !filtered.is_empty() {
        let spent = filtered.iter().map(|p| u64::from(p.gold)).sum::<u64>();
        let saved = filtered.iter().filter_map(|p| p.sale.as_ref()).map(|s| u64::from(s.refund)).sum::<u64>();
        let totals = if saved > 0 { format!("{spent} G net  ·  {saved} G refunded") } else { format!("{spent} G spent") };
        layout += &label("totals", 500, 15, 450, 17, "edc879ff", &totals);
    }
    layout += &button("close", 970, 14, 125, "Close", false);
    layout += &button("both", 24, 66, 130, "Both teams", view.side.is_none());
    layout += &button("blue", 162, 66, 130, "Blue team", view.side == Some(0));
    layout += &button("red", 300, 66, 130, "Red team", view.side == Some(1));
    let filter = view.champion.as_deref().map(|c| champion_name(&lang, c))
        .unwrap_or_else(|| "All champions".to_owned());
    layout += &button("champion", 460, 66, 294, &format!("{filter}  ›"), false);
    if view.impact {
        return impact_panel(view, layout, &lang);
    }
    if data.iter().any(|p|p.sale.is_some()) {
        layout += &button("trades",765,66,141,"Swaps only",view.trades);
    }
    for (name, x, w, title) in [("clock",24,78,"Time"), ("hero",112,200,"Champion"),
        ("side",322,58,"Team"), ("equipment",ICON_X,ITEM_WIDTH + 40,"Item"), ("purchase",PURCHASE_X,245,"Purchase"),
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
        let method = if crate::potions::name(&p.item).is_some() {"Potion · 120s"} else {match (tier <= 3 && base == p.item, p.upgrade) {
            (true, false) => "Component",
            (true, true) => "Component upgrade",
            (false, false) => "Equipment",
            (false, true) => "Equipment upgrade",
        }};
        let location = if p.field { " · In field" } else { "" };
        let bg = if index % 2 == 0 { "1c222dff" } else { "191e28ff" };
        let _ = write!(layout, r#" #row{index}:color {{ x:16px;y:{y}px;width:1088px;height:39px;color:#{bg};ignore_event:true;rounding:Uniform{{rounding:6;}} }}"#);
        layout += &label(&format!("time{index}"), 24, y + 2, 78, 17, "e3e8f1ff", &format!("{}:{:02}", t / 60, t % 60));
        layout += &label(&format!("hero{index}"), 112, y + 2, 206, 17, "f1f2f5ff", &champion_name(&lang, &p.champion));
        layout += &label(&format!("team{index}"), 322, y + 2, 58, 16, color, team);
        let frame = super::options_dialog::escape(&p.item);
        let icon_y = y + 5;
        let _ = write!(layout, r#" #icon{index}:image {{ x:{ICON_X}px; y:{icon_y}px;width:29px;height:29px;ignore_event:true; source:"asset/mlbb_items/aseprite_resources/ingame/item_icons_640X640";rect_tag:"{frame}"; }}"#);
        if let Some(sale)=&p.sale {
            let sold=crate::patches::text::item_name_in(&lang,&sale.sold)
                .or_else(||crate::game_text::item_name(&lang,&sale.sold)).unwrap_or(&sale.sold);
            let place = if p.field { "Field" } else { "Base" };
            let reason = format!("{} · {place}",sale.reason);
            for (id, x, width, first, second) in [
                ("swap",ITEM_X,ITEM_WIDTH,item,format!("Sold {sold}")),
                ("trade",PURCHASE_X,245,reason.as_str(),format!("{} G less {} G refund",sale.cost,sale.refund)),
            ] {
                for (line,text,color) in [(0,first,"f1f2f5ff"),(1,second.as_str(),"a8b1c1ff")] {
                    let text=super::options_dialog::escape(text);
                    let top=y+1+line*18;
                    let _=write!(layout,r#" #{id}{index}_{line}:label {{ @"asset/base/style/main#label"; x:{x}px;y:{top}px;width:{width}px;height:18px;size:15;fit_width:true;align_y:Center;text:"{text}";color:#{color};ignore_event:true; }}"#);
                }
            }
            layout += &label(&format!("net{index}"),989,y+2,110,16,"edc879ff",&format!("{} G net",p.gold));
            continue;
        }
        layout += &label(&format!("item{index}"), ITEM_X, y + 2, ITEM_WIDTH, 17, "f1f2f5ff", item);
        layout += &label(&format!("type{index}"), PURCHASE_X, y + 2, 245, 15, "bdc6d6ff", &format!("{method}{location}"));
        layout += &label(&format!("gold{index}"), 989, y + 2, 110, 17, "edc879ff", &format!("{} G", p.gold));
    }
    layout += &label("page", 24, 594, 425, 16, "a8b1c1ff",
        &format!("{} {} · Page {} of {pages}", filtered.len(),match (view.trades,filtered.len()) {
            (true,1)=>"swap", (true,_)=>"swaps", (false,1)=>"purchase", (false,_)=>"purchases"
        },view.page + 1));
    if view.page > 0 { layout += &button("previous", 800, 594, 135, "Previous", false); }
    if view.can_advance { layout += &button("next", 951, 594, 145, "Next", false); }
    layout.push('}');
    layout
}

fn impact_panel(view:&mut View,mut layout:String,lang:&str)->String {
    let rows:Vec<_>=view.data.iter().flat_map(|d| &d.impact)
        .filter(|r|view.side.is_none_or(|team|team==r.side) &&
            view.champion.as_ref().is_none_or(|c|c==&r.champion)).collect();
    let pages=rows.len().div_ceil(PAGE).max(1);
    view.page=view.page.min(pages-1);
    view.can_advance=view.page+1<pages;
    for (id,x,w,title) in [("hero",26,180,"Champion"),("side",214,76,"Team"),
        ("equipment",304,292,"Item"),("effect",610,330,"Effect"),("total",971,110,"Total")] {
        layout+=&label(id,x,111,w,15,"a8b1c1ff",title);
    }
    if rows.is_empty() {
        layout+=&label("empty",24,172,900,18,"a8b1c1ff","No recorded effects match these filters.");
    }
    for (index,r) in rows.iter().skip(view.page*PAGE).take(PAGE).enumerate() {
        let y=149+index as u16*42;
        let bg=if index%2==0 {"1c222dff"} else {"191e28ff"};
        let (team,color)=if r.side==0 {("Blue","8aabffff")}else{("Red","ff8f97ff")};
        let name=crate::patches::text::item_name_in(lang,&r.item)
            .or_else(||crate::game_text::item_name(lang,&r.item)).unwrap_or(&r.item);
        let icon=super::options_dialog::escape(&r.item);
        let top=y+5;
        let _=write!(layout,r#" #row{index}:color {{ x:16px;y:{y}px;width:1088px;height:39px;color:#{bg};ignore_event:true;rounding:Uniform{{rounding:6;}} }}
            #icon{index}:image {{ x:304px;y:{top}px;width:29px;height:29px;ignore_event:true;source:"asset/mlbb_items/aseprite_resources/ingame/item_icons_640X640";rect_tag:"{icon}"; }}"#);
        layout+=&label(&format!("hero{index}"),26,y+2,180,17,"f1f2f5ff",&champion_name(lang,&r.champion));
        layout+=&label(&format!("team{index}"),214,y+2,76,16,color,team);
        layout+=&label(&format!("item{index}"),343,y+2,254,17,"f1f2f5ff",name);
        layout+=&label(&format!("effect{index}"),610,y+2,340,16,"ced6e4ff",if r.metric==crate::impact::Metric::HpLost && r.item.ends_with("blade_armor") {"Reflected HP damage"}else{r.metric.label()});
        layout+=&label(&format!("value{index}"),971,y+2,106,18,"edc879ff",&r.value.to_string());
    }
    layout+=&label("page",24,594,745,16,"b7c2d2ff",
        &format!("Page {} of {pages}    ·    Triggered effects only. Totals include earlier item tiers.",view.page+1));
    if view.page>0 {layout+=&button("previous",800,594,135,"Previous",false);}
    if view.can_advance {layout+=&button("next",951,594,145,"Next",false);}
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
            view.trades = false;
            view.impact = false;
            view.champion = None;
            view.page = 0;
            view.side = None;
            view.lookup_delay = 0;
            view.dirty = true;
        }
        let version = purchase_timeline::version();
        if view.version != version && live_result {
            view.version = version;
            view.lookup_delay = 0;
            view.data = None;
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


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impact_preserves_team_but_never_leaks_into_replays(){
        let mut v=View{surface:"main",trades:true,page:3,side:Some(1),..View::default()};
        apply_click(&mut v,"impact");
        assert!(v.impact && !v.trades && v.page==0 && v.side==Some(1));
        v.dirty=false;apply_click(&mut v,"impact");assert!(!v.impact);
        v.surface="ingame";v.dirty=false;apply_click(&mut v,"impact");assert!(!v.impact);
    }
    #[test]
    fn repeated_callbacks_for_one_click_do_not_skip_pages_or_undo_filters() {
        let mut view = View { visible: true, can_advance: true, ..View::default() };
        for _ in 0..3 { apply_click(&mut view, "next"); }
        assert_eq!(view.page, 1);
        view.dirty = false;
        apply_click(&mut view, "next");
        assert_eq!(view.page, 2);
        view.dirty = false;
        for _ in 0..2 { apply_click(&mut view, "trades"); }
        assert!(view.trades);
        assert_eq!(view.page, 0);
        view.dirty = false;
        apply_click(&mut view, "trades");
        assert!(!view.trades);
    }
}
