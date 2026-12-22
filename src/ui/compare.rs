//! A pinned reference in the existing Item Info pane. Values come from
//! the same career-aware fields as the normal item card.
use super::{match_builds::catalog_numbers, options_dialog::escape};
use std::fmt::Write;

pub(super) fn shared(a: &str, b: &str) -> Option<&'static str> {
    fn base(s: &str) -> &str {
        s.strip_prefix("mythical_").unwrap_or(s)
    }
    let (a, b) = (base(a), base(b));
    let anti = |s: &str| {
        matches!(
            s,
            "sea_halberd"
                | "deadly_blade"
                | "glowing_wand"
                | "evil_hunter"
                | "dominance_ice"
                | "necklace_of_durance"
        )
    };
    if anti(a) && anti(b) {
        return Some("Lifebane reduces healing and shields only once.");
    }
    match (a, b) {
        ("malefic_roar", "malefic_gun") | ("malefic_gun", "malefic_roar") => {
            Some("Armor Buster applies once.")
        }
        ("wind_of_nature", "winter_crown") | ("winter_crown", "wind_of_nature") => {
            Some("These two defensive effects take turns.")
        }
        ("starlium_scythe", "calamity_reaper") | ("calamity_reaper", "starlium_scythe") => {
            Some("One bonus hit and one shared cooldown.")
        }
        _ => None,
    }
}

fn name(id: &str) -> String {
    let lang = crate::patches::text::game_language();
    crate::patches::text::item_name_in(&lang, id)
        .or_else(|| crate::game_text::item_name(&lang, id))
        .unwrap_or(id)
        .to_owned()
}
fn delta(n: i64) -> (&'static str, String) {
    match n.cmp(&0) {
        std::cmp::Ordering::Less => ("ff969fff", n.to_string()),
        std::cmp::Ordering::Greater => ("70e3baff", format!("+{n}")),
        std::cmp::Ordering::Equal => ("99a6baff", "=".into()),
    }
}
fn label(out: &mut String, id: &str, x: u32, y: u32, w: u32, t: &str, c: &str) {
    let t = escape(t);
    let _ = write!(
        out,
        r#"#{id}:label {{ @"asset/base/style/main#label"; x:{x}px; y:{y}px; width:{w}px; height:27px; size:15; fit_width:true; align_y:Center; color:#{c}; ignore_event:true; text:"{t}"; }}"#
    );
}
pub(super) fn table(out: &mut String, first: &str, second: &str, w: u32) -> u32 {
    // Do not subtract column padding from an unmeasured panel.
    if w < 12 { return 0; }
    let mut y = 48;
    let white = "e5ecf6ff";
    let gold = "efc679ff";
    if first == second {
        label(
            out,
            "pick",
            0,
            y,
            w,
            "Hover another item to compare. Click Unpin to finish.",
            gold,
        );
        return 34;
    }
    let x = (w * 42 / 100).max(6).min(w);
    let col = ((w - x) / 3).max(3);
    let left = catalog_numbers(first);
    let right = catalog_numbers(second);
    label(out, "first", 0, y, w / 2 - 4, &name(first), "a8c6ffff");
    label(out, "second", w / 2, y, w / 2, &name(second), "75e4c4ff");
    y += 31;
    for (i, t) in ["Pinned", "Now", "Change"].iter().enumerate() {
        label(
            out,
            &format!("h{i}"),
            x + col * i as u32,
            y,
            col - 2,
            t,
            ["a8c6ffff", "75e4c4ff", white][i],
        );
    }
    label(out, "att", 0, y, x - 6, "Stat", white);
    y += 28;
    let mut fields = Vec::new();
    for &(key, _, _, _) in left.iter().chain(&right) {
        if !fields.contains(&key) {
            fields.push(key);
        }
    }
    for (i, key) in fields.iter().enumerate() {
        let l = left.iter().find(|s| s.0 == *key);
        let r = right.iter().find(|s| s.0 == *key);
        let a = l.map_or(0, |s| s.3);
        let b = r.map_or(0, |s| s.3);
        let unit = if l.or(r).is_some_and(|s| s.2) {
            "%"
        } else {
            ""
        };
        let (mut title, _) =
            crate::patches::text::field_label(if r.is_some() { second } else { first }, key);
        if title.is_empty() {
            title = key.replace('_', " ");
        }
        let (color, mut change) = delta(b - a);
        if !unit.is_empty() && a != b {
            change.push_str(" pp");
        }
        label(out, &format!("att{i}"), 0, y, x - 5, &title, white);
        for (j, t) in [format!("{a}{unit}"), format!("{b}{unit}"), change]
            .iter()
            .enumerate()
        {
            label(
                out,
                &format!("val{i}_{j}"),
                x + col * j as u32,
                y,
                col - 2,
                t,
                if j == 2 { color } else { white },
            );
        }
        y += 27;
    }
    if let (Some(a), Some(b)) = (
        super::item_spend::step_price(first),
        super::item_spend::step_price(second),
    ) {
        label(out, "step", 0, y, x - 5, "Buy step (G)", gold);
        label(out, "p0", x, y, col - 2, &a.to_string(), white);
        label(out, "p1", x + col, y, col - 2, &b.to_string(), white);
        let (c, n) = delta(b as i64 - a as i64);
        label(
            out,
            "p2",
            x + col * 2,
            y,
            col - 2,
            &n,
            if a == b { c } else { gold },
        );
        y += 28;
    }
    if let Some(note) = shared(first, second) {
        label(out, "rule", 0, y, w, note, gold);
        y += 30;
    }
    y + 9 - 48
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direction_is_current_minus_pinned() {
        assert_eq!(delta(86 - 75).1, "+11");
        assert_eq!(delta(75 - 86).1, "-11");
        assert_eq!(delta(0).1, "=");
    }
    #[test]
    fn warnings_are_symmetric_and_include_mythicals() {
        assert_eq!(
            shared("mythical_glowing_wand", "sea_halberd"),
            shared("sea_halberd", "glowing_wand")
        );
        assert!(shared("starlium_scythe", "calamity_reaper").is_some());
        assert!(shared("malefic_gun", "malefic_roar").is_some());
        assert!(shared("rapid_boots", "ancient_ghostatue").is_none());
        assert!(shared("endless_battle", "calamity_reaper").is_none());
    }
}
