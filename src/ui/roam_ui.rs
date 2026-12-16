//! Per-champion boot blessings in match item grids and tooltips.
use super::{item_counts, item_spend, match_builds};
use crate::role_gear::{self, Retribution, Roam, RoamStatus};
use mod_api_stable::StableClient;
use std::sync::{
    atomic::{AtomicU32, Ordering},
    Mutex,
};
const TIP: &str = "ingame.item_tooltip";
const DESC: &str = "ingame.item_tooltip.data.desc";
const BADGE: &str = "mlbb_boot_blessing";
static SHOWN: Mutex<Vec<String>> = Mutex::new(Vec::new());
static HAD_TIP: Mutex<bool> = Mutex::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BootBadge {
    Roam(Roam),
    Ice,
    Flame,
    Bloody,
}

impl BootBadge {
    fn icon(self) -> &'static str {
        match self {
            Self::Roam(_) => "roam",
            Self::Ice => "ice",
            Self::Flame => "flame",
            Self::Bloody => "bloody",
        }
    }
}

pub(super) fn has_boot_context(key: &str, status: Option<&RoamStatus>) -> bool {
    role_gear::is_completed_boot(key)
        || (key == "boots" && status.is_some_and(|s| s.retribution.is_some()))
}

pub(super) fn badge_for_boot(status: &RoamStatus, key: &str) -> Option<BootBadge> {
    if !has_boot_context(key, Some(status)) {
        return None;
    }
    if let Some(retribution) = status.retribution {
        return match retribution.blessing() {
            Retribution::Ice => Some(BootBadge::Ice),
            Retribution::Flame => Some(BootBadge::Flame),
            Retribution::Bloody => Some(BootBadge::Bloody),
            Retribution::Auto | Retribution::None => None,
        };
    }
    role_gear::badge_colour(status.roam).map(|_| BootBadge::Roam(status.roam))
}

fn badge_source(badge: BootBadge, size: usize) -> Option<String> {
    let glyph = size.saturating_sub(4);
    let icon = badge.icon();
    let artwork = match badge {
        BootBadge::Roam(roam) => {
            let color = role_gear::badge_colour(roam)?;
            format!(
                r##"#{icon}:image {{ ignore_event: true; x: 2px; y: 2px;
                    width: {glyph}px; height: {glyph}px;
                    source: "asset/base/ui/banpick/champion_stat_icon#sheet";
                    rect_tag: "speed_0"; color: {color};
                }}"##
            )
        }
        _ => pixel_glyph(badge, glyph),
    };
    Some(format!(
        r##"{BADGE}:color {{
      palette: false; ignore_event: true;
      anchor_x: 1; pivot_x: 1; x: 0px; y: 0px;
      width: {size}px; height: {size}px; color: #141722ff;
      rounding: Uniform {{ rounding: 3; }}
      {artwork}
    }}"##
    ))
}

fn pixel_glyph(badge: BootBadge, size: usize) -> String {
    use std::fmt::Write as _;

    let (rows, tint, highlight) = match badge {
        BootBadge::Ice => (
            ["...#...", ".#.#.#.", "..#+#..", "##+++##", "..#+#..", ".#.#.#.", "...#..."],
            "#58c9ffff",
            "#d6f6ffff",
        ),
        BootBadge::Flame => (
            ["...#...", "...##..", "..####.", ".#####.", ".##+##.", ".#++##.", "..###.."],
            "#ff923fff",
            "#ffe39cff",
        ),
        BootBadge::Bloody => (
            ["...#...", "..###..", "..###..", ".#+###.", ".#+###.", ".#####.", "..###.."],
            "#f05b9eff",
            "#ffc1dfff",
        ),
        BootBadge::Roam(_) => unreachable!("Roam uses its existing sprite"),
    };
    let icon = badge.icon();
    let mut source = format!(
        "#{icon}:color {{ palette: false; ignore_event: true; x: 2px; y: 2px; \
         width: {size}px; height: {size}px; color: #00000000;"
    );
    // Snap the original seven-pixel silhouettes to the two native tile sizes.
    for (y, row) in rows.iter().enumerate() {
        for (x, pixel) in row.bytes().enumerate() {
            let color = match pixel {
                b'#' => tint,
                b'+' => highlight,
                _ => continue,
            };
            let left = x * size / 7;
            let top = y * size / 7;
            let width = (x + 1) * size / 7 - left;
            let height = (y + 1) * size / 7 - top;
            let _ = write!(
                source,
                "#p{x}_{y}:color {{ palette: false; ignore_event: true; x: {left}px; y: {top}px; \
                 width: {width}px; height: {height}px; color: {color}; }}"
            );
        }
    }
    source.push('}');
    source
}

fn ensure_badge(
    ctx: &mut StableClient<'_>,
    parent: &str,
    badge: BootBadge,
    size: usize,
) -> Option<String> {
    let path = format!("{parent}.{BADGE}");
    let icon = format!("{path}.{}", badge.icon());
    if !ctx.ui_exists(&icon) {
        let source = badge_source(badge, size)?;
        if ctx.ui_exists(&path) {
            ctx.ui_remove_node(&path);
        }
        if !ctx.ui_spawn_source(parent, &source) {
            static FAILED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
            if FAILED.set(()).is_ok() {
                crate::hook::build_status(
                    "roaming/badge-spawn",
                    format!("could not spawn badge under {parent}; effect={badge:?}"),
                );
            }
            return None;
        }
    }
    if let BootBadge::Roam(roam) = badge {
        if let Some(color) = role_gear::badge_colour(roam) {
            ctx.ui_set_properties(&icon, &format!("color: {color};"));
        }
    }
    ctx.ui_set_visible(&path, true);
    Some(path)
}
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in text.chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            _ if !tag => out.push(c),
            _ => {}
        }
    }
    out
}
pub(super) fn context_option(base: &str, status: Option<&RoamStatus>, tick: usize) -> String {
    // Drop the shared catalogue note or last frame's contextual block, retaining
    // the boot's own stats/passive prefix. This is idempotent across hover frames.
    let mut prefix = base
        .lines()
        .take_while(|l| {
            let line = plain(l);
            let line = line.trim_start();
            !line.starts_with("Roaming") && !line.starts_with("Jungle ·")
        })
        .collect::<Vec<_>>()
        .join("\n");
    // The shared note can precede a penetration line on Arcane Boots.
    if !prefix.contains("Magic Penetration") {
        if let Some(pen)=base.lines().find(|l|l.contains("Magic Penetration")) {
            if !prefix.is_empty() {prefix.push('\n');}
            prefix.push_str(pen);
        }
    }
    let effect = status
        .map(|s| {
            s.retribution.map_or_else(|| role_gear::selected_roam_description(s, tick), |retribution| {
                format!("Jungle · {}", retribution.display(tick).0)
            })
        })
        .unwrap_or_else(|| "Roaming: Selection unavailable.".into());
    if prefix.trim().is_empty() {
        effect
    } else {
        format!("{}\n{effect}", prefix.trim_end())
    }
}
fn grid_targets(
    ctx: &StableClient<'_>,
    seed: Option<u64>,
    tick: Option<usize>,
) -> Vec<(String, BootBadge, usize)> {
    let mut wanted = Vec::new();
    for (view, host) in item_spend::ROW_HOSTS {
        if ctx.ui_visible(view) != Some(true) {
            continue;
        }
        let rows = ctx.ui_child_names(host);
        for (place, row) in rows.iter().enumerate() {
            let Some(lane) = item_spend::row_lane(&rows, place) else {
                continue;
            };
            for (side, half) in item_spend::HALVES.iter().enumerate() {
                let Some(status) = role_gear::shown_roam_status(seed, side, lane, tick) else {
                    continue;
                };
                if status.boot_slots.is_empty()
                    || (status.retribution.is_none() && role_gear::badge_colour(status.roam).is_none())
                {
                    continue;
                }
                let nodes = item_spend::slot_nodes(ctx, &format!("{host}.{row}.{half}.items"));
                for (slot, key) in &status.boot_slots {
                    if let (Some(node), Some(badge)) =
                        (nodes.get(*slot), badge_for_boot(&status, key))
                    {
                        wanted.push((node.clone(), badge, 16));
                    }
                }
            }
        }
    }
    wanted
}
fn sync_badges(ctx: &mut StableClient<'_>) {
    static FRAME: AtomicU32 = AtomicU32::new(0);
    if FRAME.fetch_add(1, Ordering::Relaxed) % 6 != 0 {
        return;
    }
    let seed = match_builds::shown_seed();
    let tick = item_counts::shown_tick(ctx);
    let mut paths = Vec::new();
    if let (Some(seed),Some(tick))=(seed,tick) {
        for (view,host) in item_spend::ROW_HOSTS {
            if ctx.ui_visible(view)!=Some(true) {continue}
            let rows=ctx.ui_child_names(host);
            for (place,row) in rows.iter().enumerate() {
                let Some(lane)=item_spend::row_lane(&rows,place) else {continue};
                for (side,half) in item_spend::HALVES.iter().enumerate() {
                    let Some((key,seconds))=crate::potions::shown(seed,side*5+lane,tick) else {continue};
                    let nodes=item_spend::slot_nodes(ctx,&format!("{host}.{row}.{half}.items"));
                    let Some(parent)=nodes.get(5) else {continue};
                    let path=format!("{parent}.mlbb_potion");
                    if !ctx.ui_exists(&path) {
                        let src=format!(r##"mlbb_potion:color {{
                            palette:false;ignore_event:true;anchor_x:1;pivot_x:1;anchor_y:1;pivot_y:1;
                            width:36px;height:14px;color:#141722ed;
                            #flask:image {{ignore_event:true;width:14px;height:14px;
                                source:"asset/mlbb_items/aseprite_resources/ingame/item_icons_640X640";rect_tag:"{key}";}}
                            #time:label {{@"asset/base/style/main#label";x:14px;width:21px;height:14px;size:11;
                                fit_width:true;align_y:Center;color:#fff6bcff;ignore_event:true;}}
                        }}"##);
                        if !ctx.ui_spawn_source(parent,&src) {continue}
                    }
                    ctx.ui_set_properties(&format!("{path}.flask"),&format!("rect_tag: \"{key}\";"));
                    ctx.ui_set_text(&format!("{path}.time"),&format!("{seconds}s"));
                    paths.push(path);
                }
            }
        }
    }
    let mut wanted = grid_targets(ctx, seed, tick);
    wanted.extend(
        match_builds::planned_boot_badges(ctx)
            .into_iter()
            .map(|(path, badge)| (path, badge, 13)),
    );
    for (host, badge, size) in wanted {
        if let Some(path) = ensure_badge(ctx, &host, badge, size) {
            paths.push(path);
        }
    }
    let previous = SHOWN
        .lock()
        .map(|mut s| std::mem::replace(&mut *s, paths.clone()))
        .unwrap_or_default();
    for old in previous {
        if !paths.contains(&old) {
            ctx.ui_remove_node(&old);
        }
    }
}
fn restore_desc_anchor(ctx: &mut StableClient<'_>) {
    if HAD_TIP
        .lock()
        .map(|mut b| std::mem::replace(&mut *b, false))
        .unwrap_or(false)
    {
        ctx.ui_set_properties(DESC, "anchor_y: 1; pivot_y: 1; y: 0px;");
    }
    ctx.ui_remove_node(&format!("{TIP}.data.slot.{BADGE}"));
}
fn sync_native_tip(ctx: &mut StableClient<'_>) {
    if ctx.ui_visible(TIP) != Some(true) {
        restore_desc_anchor(ctx);
        return;
    }
    let Some(key) = ctx.ui_text("ingame.item_tooltip.data.name").and_then(|n| {
        crate::patches::text::texts()
            .key_of_name(&n)
            .map(str::to_string)
    }) else {
        restore_desc_anchor(ctx);
        return;
    };
    if key != "boots" && !role_gear::is_completed_boot(&key) {
        restore_desc_anchor(ctx);
        return;
    }
    let tick = item_counts::shown_tick(ctx);
    let seed = match_builds::shown_seed();
    let status = item_spend::hovered(ctx).and_then(|(side, lane, slot)| {
        let status = role_gear::shown_roam_status(seed, side, lane?, tick)?;
        (!status.progress_known
            || status
                .boot_slots
                .iter()
                .any(|(s, k)| *s == slot && k == &key))
        .then_some(status)
    });
    if !has_boot_context(&key, status.as_ref()) {
        restore_desc_anchor(ctx);
        return;
    }
    let Some(base) = ctx.ui_text(DESC) else {
        return;
    };
    let text = context_option(&base, status.as_ref(), tick.unwrap_or(0));
    ctx.ui_set_text(DESC, &text);
    let lines = plain(&text)
        .lines()
        .map(|l| l.chars().count().div_ceil(30).max(1))
        .sum::<usize>();
    let body = (lines * 20).max(40);
    let height = (body + 72).min(950);
    ctx.ui_set_properties(
        DESC,
        &format!("anchor_y: 0; pivot_y: 0; y: 52px; height: {body}px;"),
    );
    ctx.ui_set_properties(TIP, &format!("height: {height}px;"));
    ctx.ui_set_properties(&format!("{TIP}.bg"), &format!("height: {}px;", height - 2));
    ctx.ui_set_properties(
        &format!("{TIP}.data"),
        &format!("height: {}px;", height - 14),
    );
    if let (Some((_, top, _, _)), Some((_, root_top, _, root_h))) =
        (ctx.ui_node_rect(TIP), ctx.ui_node_rect("ingame"))
    {
        let y = (top - root_top)
            .min((root_h - height as f32 - 8.).max(0.))
            .max(0.);
        ctx.ui_set_properties(TIP, &format!("y: {y}px;"));
    }
    if let Ok(mut b) = HAD_TIP.lock() {
        *b = true;
    }
    if status
        .as_ref()
        .and_then(|s| badge_for_boot(s, &key))
        .and_then(|badge| ensure_badge(ctx, &format!("{TIP}.data.slot"), badge, 16))
        .is_none()
    {
        ctx.ui_remove_node(&format!("{TIP}.data.slot.{BADGE}"));
    }
}
pub(crate) fn sync(ctx: &mut StableClient<'_>) {
    sync_badges(ctx);
    sync_native_tip(ctx);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn status(roam: Roam) -> RoamStatus {
        RoamStatus {
            roam,
            retribution: None,
            progress_known: true,
            boots: true,
            boot_slots: vec![(0, "magic_shoes".into())],
            alive: true,
            earned: 192,
            unlock: 192, modern: false, force: 0,
            full_power: 480,
            ready_at: 0,
            concealed_until: 0,
        }
    }
    #[test]
    fn shared_boot_gets_only_its_holders_blessing_and_repeated_frames_are_idempotent() {
        let base = "75 HP\nRoaming: generic note.";
        let favor = context_option(base, Some(&status(Roam::Favor)), 0);
        assert!(favor.contains("Favor"));
        assert!(!favor.contains("Conceal"));
        assert!(favor.starts_with("75 HP"));
        assert_eq!(context_option(&favor, Some(&status(Roam::Favor)), 0), favor);
        let conceal = context_option(&favor, Some(&status(Roam::Conceal)), 0);
        assert!(conceal.contains("Conceal"));
        assert!(!conceal.contains("Favor"));
        assert!(conceal.starts_with("75 HP"));
    }
    #[test]
    fn badge_uses_existing_boot_glyph_and_exact_owner_requested_colours() {
        for (r, c) in [
            (Roam::Conceal, "#aa75ffff"),
            (Roam::Favor, "#65db8fff"),
            (Roam::Encourage, "#ed5c6bff"),
            (Roam::DireHit, "#65baffff"),
        ] {
            let source = badge_source(BootBadge::Roam(r), 16).unwrap();
            assert!(source.contains(c));
            assert!(source.contains("speed_0"));
            assert!(source.contains("ignore_event: true"));
        }
        assert!(badge_source(BootBadge::Roam(Roam::None), 16).is_none());
        assert!(badge_source(BootBadge::Roam(Roam::Auto), 16).is_none());
    }

    #[test]
    fn retribution_badges_follow_the_junglers_boots_and_keep_distinct_icons() {
        let mut holder = status(Roam::None);
        for (blessing, badge, tint) in [
            (Retribution::Ice, BootBadge::Ice, "#58c9ffff"),
            (Retribution::Flame, BootBadge::Flame, "#ff923fff"),
            (Retribution::Bloody, BootBadge::Bloody, "#f05b9eff"),
        ] {
            holder.retribution = Some(
                crate::retribution::State {
                    blessing,
                    equipped: true,
                    ..Default::default()
                }
                .into(),
            );
            assert_eq!(badge_for_boot(&holder, "boots"), Some(badge));
            assert_eq!(badge_for_boot(&holder, "demon_shoes"), Some(badge));
            assert_eq!(badge_for_boot(&holder, "raptor_machete"), None);
            assert_eq!(badge_for_boot(&holder, "blade_of_despair"), None);
            for size in [13, 16] {
                let source = badge_source(badge, size).unwrap();
                assert!(source.contains(&format!("#{}:color", badge.icon())));
                assert!(source.contains(tint));
                assert!(source.contains("anchor_x: 1; pivot_x: 1;"));
            }
        }
        let text = context_option("Movement Speed", Some(&holder), 0);
        assert!(text.starts_with("Movement Speed\nJungle · Bloody Retribution"));
        assert_eq!(context_option(&text, Some(&holder), 0), text);

        for blessing in [Retribution::None, Retribution::Auto] {
            holder.retribution = Some(
                crate::retribution::State { blessing, ..Default::default() }.into(),
            );
            assert_eq!(badge_for_boot(&holder, "boots"), None);
            assert_eq!(badge_for_boot(&holder, "demon_shoes"), None);
        }
        assert_eq!(badge_for_boot(&status(Roam::Favor), "boots"), None);
        assert_eq!(
            badge_for_boot(&status(Roam::Favor), "demon_shoes"),
            Some(BootBadge::Roam(Roam::Favor))
        );
    }
}
