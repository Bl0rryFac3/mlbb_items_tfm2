use mod_api_stable::{StableClient, UiEventKindV1};
use std::sync::Mutex;
use crate::display_prefs;
use crate::shop_mode::{self, Mode, Swaps};
use crate::loadout::{self, Balance, Boots, Rules};
use crate::strategy_ui::{toggle_off_style_sized, toggle_style_sized};

const NODE: &str = "mlbb_item_purchases";
const MODES: [Mode; 2] = [Mode::Fountain, Mode::Anywhere];
const SWAPS: [Swaps; 3] = [Swaps::Off, Swaps::Conservative, Swaps::Adaptive];
const BOOTS: [(Boots,&str); 4] = [
    (Boots::Off,"Off"), (Boots::Marksmen,"Marksmen only"),
    (Boots::Damage,"Damage dealers"), (Boots::Everyone,"All champions")
];
const STATS: [(Balance,&str); 3] = [
    (Balance::Balanced,"TFM2 Balanced"), (Balance::Original,"MLBB Original"),
    (Balance::Custom,"Custom")
];

// Preserve the space for first-slot rules and the game's help footer at 720p.
fn source() -> String {
    use std::fmt::Write;
    let mut out = format!("{NODE}:empty {{ width:1160px; height:150px;");
    for (i, (name,title,widths)) in [
        ("buy","Shop and equipment",&[150,155,175,175,167][..]),
        ("swap","Late-game swaps",&[100,165,114]),
        ("boots","Replace boots",&[210,210,210,210]),
        ("stats","Item balance",&[179,179,120,119,112,123]),
    ].into_iter().enumerate() {
        let y = i*34;
        let _ = write!(out, r#"#label{i}:label {{
            @"asset/base/style/main#label"; y:{y}px; width:245px; height:31px;
            align_y:Center; size:16; text:"{title}"; ignore_event:true; }}"#);
        let mut x = 255;
        // The first two shop choices exclude each other. The three feature
        // switches next to them are independent. Keep the original node IDs.
        let tracks: &[(usize,usize)] = match name {
            "buy" => &[(253,313), (580,529)],
            "stats" => &[(253,490)],
            "swap" => &[(253,391), (766,343)],
            _ => &[(253,856)],
        };
        for (k, (left, width)) in tracks.iter().enumerate() {
            let _ = write!(out, r#"#track{i}_{k}:color {{
                x:{left}px; y:{y}px; width:{width}px; height:31px;
                rounding:Uniform {{ rounding:7; }} color:#4a4c56ff;
                stroke:1; back_color:#00000000; ignore_event:true; }}"#);
        }
        for (j,w) in widths.iter().enumerate() {
            if name == "buy" && j == 2 { x += 14; }
            let _ = write!(out, r#"#{}{}:color_selectable {{
                @"asset/base/style/main#strategy_option";
                x:{x}px; y:{}px; width:{w}px; height:27px; }}"#,name,j,y+2);
            x += w+4;
        }
    }
    out.push_str(r#"#fxlabel:label {
        @"asset/base/style/main#label"; x:665px; y:34px; width:98px; height:31px;
        align_y:Center; size:16; text:"Item VFX"; ignore_event:true; }"#);
    for i in 0..3 {
        let x=768+i*113;
        let _=write!(out,r#"#fx{i}:color_selectable {{
            @"asset/base/style/main#strategy_option";
            x:{x}px; y:36px; width:110px; height:27px; }}"#);
    }
    out.push_str(r#"#summary:label {
        @"asset/base/style/main#label";
        x:255px; y:135px; width:852px; height:16px; align_y:Center;
        size:14; color:#bcc9d9ff; ignore_event:true;
    }}"#);
    out
}

fn event(ctx: &mut StableClient<'_>) {
    let Some(event) = ctx.ui_current_event() else { return };
    // Event callbacks do not expose the writable save namespace. Only
    // queue the choice here. sync_client rechecks editability before writing.
    if !matches!(event.kind, Some(UiEventKindV1::Click) | None)
        || super::options_row::locked_now(ctx) || crate::multiplayer::active() { return; }
    crate::purchase_timeline::trace(|| format!("competition click {}", event.path));
    let id = event.path.as_str();
    let mut rules = loadout::selected();
    let supported = crate::tactics::shop::swaps_available();
    let index = |prefix: &str| (0..6).find(|i| id.ends_with(&format!("{prefix}{i}")));
    if let Some(&q)=index("fx").and_then(|i|display_prefs::CHOICES.get(i)) {
        display_prefs::select(q);
    } else if let Some(&mode) = index("buy").and_then(|i| MODES.get(i)) {
        shop_mode::request(mode);
    } else if let Some(i) = index("buy") {
        match i {
            2 => rules.modern_boots = !rules.modern_boots,
            3 => rules.modern_roam = !rules.modern_roam,
            4 => rules.potions = !rules.potions,
            _ => return,
        }
        loadout::request(rules);
    } else if let Some(&policy) = index("swap").and_then(|i| SWAPS.get(i)) {
        if supported { shop_mode::request_swaps(policy); }
    } else if let Some(&(choice,_)) = index("boots").and_then(|i| BOOTS.get(i)) {
        if supported && shop_mode::swaps() != Swaps::Off {
            rules.boots = choice;
            loadout::request(rules);
        }
    } else if let Some(i) = index("stats") {
        if let Some(&(balance,_)) = STATS.get(i) {
            rules.stats.balance = balance;
        } else if (3..6).contains(&i) && rules.stats.balance == Balance::Custom {
            rules.cycle(i-3);
        } else { return; }
        loadout::request(rules);
    }
}

pub(super) fn sync(ctx: &mut StableClient<'_>, parent: &str, visible: bool) {
    type Paint = (Mode, Swaps, Rules, bool, bool, bool, display_prefs::Quality);
    static PAINTED: Mutex<Option<Paint>> = Mutex::new(None);
    let row = format!("{parent}.{NODE}");
    let fresh = !ctx.ui_exists(&row);
    if fresh {
        if !visible || !ctx.ui_spawn_source(parent, &source()) { return; }
        for (name, count) in [("buy",5),("swap",3),("boots",4),("stats",6),("fx",3)] {
            for i in 0..count {
                ctx.ui_register_path_events(&format!("{row}.{name}{i}"), event);
            }
        }
    }
    ctx.ui_set_visible(&row, visible);
    if !visible { return; }
    let multiplayer = crate::multiplayer::active();
    let locked = !shop_mode::editable(ctx) || super::options_row::locked_now(ctx);
    let mode = shop_mode::selected();
    let supported = crate::tactics::shop::swaps_available() && !multiplayer;
    let policy = if supported { shop_mode::swaps() } else { Swaps::Off };
    let choice = loadout::selected();
    let quality=display_prefs::quality();
    let look = (mode, policy, choice, locked, supported, multiplayer, quality);
    if PAINTED.lock().is_ok_and(|mut prev| prev.replace(look) == Some(look)) && !fresh { return; }
    let mut paint = |node:&str,i:usize,title:&str,selected:bool,disabled:bool| {
        let style = if locked || disabled { toggle_off_style_sized(selected,16) }
            else { toggle_style_sized(selected,16) };
        ctx.ui_set_properties(&format!("{row}.{node}{i}"), &format!(r#"{style} text:"{title}";"#));
    };
    for (i,title) in ["Low","Medium","High"].into_iter().enumerate(){paint("fx",i,title,i==quality as usize,multiplayer);}
    for (i, m) in MODES.into_iter().enumerate() { paint("buy",i,m.label(),mode==m,false); }
    for (i,(label,on)) in [("Modern boots",choice.modern_boots),("Modern roam",choice.modern_roam),("Potions",choice.potions)].into_iter().enumerate() {
        paint("buy", i+2, &format!("{label} {}", if on {"On"} else {"Off"}), on, multiplayer);
    }
    for (i, p) in SWAPS.into_iter().enumerate() { paint("swap",i,p.label(),policy==p,!supported); }
    for (i, (b,label)) in BOOTS.into_iter().enumerate() {
        paint("boots",i,label,choice.frozen(policy).boots==b,policy==Swaps::Off);
    }
    for (i, (p,label)) in STATS.into_iter().enumerate() {
        paint("stats",i,label,choice.stats.balance==p,false);
    }
    let custom = choice.stats.balance == Balance::Custom;
    for (i, label) in ["Power","HP","Def"].into_iter().enumerate() {
        let value = choice.stats.scales[i];
        paint("stats",i+3,&format!("{label} {value}%"),false,!custom);
    }
    for i in 3..6 { ctx.ui_set_visible(&format!("{row}.stats{i}"),custom); }
    let note = if multiplayer {
        "Multiplayer uses TFM2 Balanced. Equipment swaps are disabled."
    } else if locked {
        "Open a career between matches to change these rules."
    } else if choice.stats.balance == Balance::Custom {
        "Click to cycle 50–200%. Power scales attack and magic. HP includes regen. Def covers armor and MR."
    } else if choice.stats.balance == Balance::Original {
        "MLBB base stats. Mythicals gain 15% on supported combat stats and 5 haste. Prices stay the same."
    } else if !supported {
        "Equipment swaps are unavailable for this game build."
    } else if policy == Swaps::Off {
        "Enable late-game swaps to replace boots. Pinned and role equipment stays protected."
    } else if policy == Swaps::Adaptive && mode == Mode::Anywhere {
        "Six finished items. One regular swap plus one optional boots swap anywhere. Each refunds 50%."
    } else {
        "Six finished items. One regular swap plus one optional boots swap at base. Each refunds 50%."
    };
    ctx.ui_set_properties(&format!("{row}.summary"), &format!(r#"text:"{note}";"#));
}
