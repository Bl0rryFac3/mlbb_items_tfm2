//! Numeric equipment bonuses from the bundled import, not an online data feed.
//! Read the original labels. The import's preconverted "stats" sometimes
//! folds mana into HP or treats flat movement as a percentage.
use crate::loadout::{Balance, Profile};
use std::{collections::HashMap, sync::OnceLock};

type Values = HashMap<&'static str, i64>;
type Table = HashMap<String, Values>;

fn fields(text: &str) -> Values {
    let mut out = Values::new();
    for part in text.split(',') {
        let Some((number, label)) = part.trim().split_once(' ') else {
            continue;
        };
        let Ok(n) = number
            .trim_start_matches('+')
            .trim_end_matches('%')
            .parse::<i64>()
        else {
            continue;
        };
        let field = match label.trim() {
            "Physical Attack" => "attack",
            "Magic Power" => "magic_power",
            "Adaptive Attack" => "adaptive_force",
            "Physical Defense" => "defence",
            "Magic Defense" => "magic_resistance",
            "HP" => "hp",
            "HP Regen" => "hp_regen",
            "Attack Speed" => "attack_speed_mult",
            "Crit Chance" => "crit_chance",
            "Movement Speed" if number.ends_with('%') => "move_speed_mult",
            "Cooldown Reduction" => {
                out.insert("ult_cooldown_mult", n);
                "skill_cooldown_mult"
            }
            "Physical Penetration" if !number.ends_with('%') => "flat_physical_penetration",
            "Magic Penetration" if !number.ends_with('%') => "flat_magic_penetration",
            "Lifesteal" | "Hybrid Lifesteal" | "Magic Lifesteal" | "Spell Vamp" => "vamp",
            // TFM2 has neither mana nor flat movement from equipment. Slow
            // reduction and toughness are distinct. Preserve the adaptations.
            _ => continue,
        };
        out.insert(field, n);
    }
    out
}

fn table() -> &'static Table {
    static DATA: OnceLock<Table> = OnceLock::new();
    DATA.get_or_init(|| {
        let rows: HashMap<String, serde_json::Value> =
            serde_json::from_str(include_str!("../catalog/arena-import.json"))
                .expect("validated equipment import");
        rows.into_iter()
            .map(|(key, v)| {
                let name = if key == "dagger" {
                    "mlbb_dagger".to_owned()
                } else {
                    key
                };
                let mut values = fields(v["bonus_text"].as_str().unwrap_or_default());
                // Only unique stats handled through the penetration and sustain callbacks.
                for (field, n) in fields(v["unique_text"].as_str().unwrap_or_default()) {
                    if matches!(
                        field,
                        "flat_physical_penetration" | "flat_magic_penetration" | "vamp"
                    ) {
                        values.insert(field, n);
                    }
                }
                (name, values)
            })
            .collect()
    })
}

pub(crate) fn value(profile: Profile, key: &str, field: &str, current: i64) -> i64 {
    match profile.balance {
        Balance::Balanced => current,
        Balance::Custom => {
            let scale = match field {
                "attack" | "magic_power" | "adaptive_force" => profile.scales[0],
                "hp" | "hp_regen" => profile.scales[1],
                "defence" | "magic_resistance" => profile.scales[2],
                _ => return current,
            };
            (current * i64::from(scale) + 50) / 100
        }
        Balance::Original => {
            let name = key.strip_prefix("mythical_").unwrap_or(key);
            let Some(row) = table().get(name) else {
                return current;
            };
            let Some(&n) = row.get(field) else {
                // Missing haste is already the registered +5. Keep other TFM2 adaptations.
                return current;
            };
            if key == name {
                return n;
            }
            match field {
                "attack" | "magic_power" | "hp" | "hp_regen" | "defence" | "magic_resistance"
                | "attack_speed_mult" | "adaptive_force" => (n * 115 + 50) / 100,
                "skill_cooldown_mult" | "ult_cooldown_mult" => n + 5,
                _ => n,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_uses_source_labels_without_fake_mana_or_flat_speed_conversion() {
        let p = Profile {
            balance: Balance::Original,
            ..Default::default()
        };
        for (key, stat, before, after) in [
            ("blade_of_despair", "attack", 72, 160),
            ("mythical_blade_of_despair", "attack", 97, 184),
            ("mythical_blade_of_despair", "skill_cooldown_mult", 5, 5),
            ("mlbb_dagger", "attack", 6, 15),
            ("holy_crystal", "magic_power", 91, 165),
            ("guardian_helmet", "hp", 900, 1800),
            ("guardian_helmet", "hp_regen", 10, 20),
            ("warrior_boots", "defence", 13, 18),
            ("clock_of_destiny", "hp", 200, 400),
            ("arcane_boots", "flat_magic_penetration", 7, 10),
            ("war_axe", "ult_cooldown_mult", 10, 10),
            ("enchanted_talisman", "skill_cooldown_mult", 20, 15),
            ("sky_piercer", "adaptive_force", 33, 60),
            ("power_crystal", "hp", 0, 0),
            ("demon_shoes", "hp_regen", 0, 0),
            ("windtalker", "move_speed_mult", 5, 5),
            ("shadow_twinblades", "vamp", 4, 15),
            ("wizard_boots", "hp", 115, 115),
        ] {
            assert_eq!(value(p, key, stat, before), after, "{key} {stat}");
            assert_eq!(value(Profile::default(), key, stat, before), before);
        }
        assert_eq!(
            crate::mlbb::catalog_rows()
                .filter(|r| table().contains_key(r.0))
                .count(),
            95
        );
    }
    #[test]
    fn custom_groups_change_only_the_requested_flats() {
        let p = Profile {
            balance: Balance::Custom,
            scales: [125, 50, 200],
        };
        for (field, original, result) in [
            ("attack", 72, 90),
            ("hp", 900, 450),
            ("defence", 80, 160),
            ("magic_resistance", 17, 34),
            ("attack_speed_mult", 30, 30),
            ("crit_chance", 20, 20),
        ] {
            assert_eq!(value(p, "item", field, original), result);
        }
    }
}

// Resolve the same non-native bonuses used by the combat callbacks. The base copy is
// generated with Balanced numbers so native tooltips can also replace the text.
pub(crate) fn option(key: &str, text: &str, rules: crate::loadout::Rules) -> Option<String> {
    let base = key.strip_prefix("mythical_").unwrap_or(key);
    let p = rules.stats;
    let mut out = text.to_owned();
    if base == "rapid_boots" && rules.modern_boots {
        out = format!(
            "\nSteady movement in and out of combat.{}",
            text.find("\n<#ff7a3eff>Roaming").map_or("", |i| &text[i..])
        );
    } else if base == "ancient_ghostatue" && rules.modern_boots {
        out = out.split(" When worn with Rapid Boots").next()?.to_owned();
    }
    if let Some(n) = crate::mlbb::adaptive_value(base) {
        let effective = value(p, key, "adaptive_force", n);
        let tail = text
            .trim_start()
            .split_once('\n')
            .map(|(_, s)| s)
            .unwrap_or("");
        let mut line = format!("\n<#ff7a3eff>Adaptive Attack<> grants <#a974ffff>{effective} Ability Power<> if power exceeds attack, otherwise <#ff9356ff>{} Attack Damage<>.",(effective*6+5)/10);
        if !tail.is_empty() {
            line.push('\n');
            line.push_str(tail);
        }
        return Some(line);
    }
    if p.balance == Balance::Original {
        let pen = match base {
            "arcane_boots" | "genius_wand" => Some(("flat_magic_penetration", 7)),
            "hunter_strike" | "blade_of_the_heptaseas" => Some(("flat_physical_penetration", 10)),
            "fury_hammer" => Some(("flat_physical_penetration", 8)),
            _ => None,
        };
        if let Some((field, old)) = pen {
            let n = value(p, key, field, old);
            out = out.replace(&format!(">+{old}<> "), &format!(">+{n}<> "));
        }
        if matches!(
            base,
            "bloodlust_axe" | "haas_claws" | "concentrated_energy" | "shadow_twinblades"
        ) {
            let n = value(p, key, "vamp", 12);
            let n = if base != key && base != "shadow_twinblades" {
                (n * 125 + 50) / 100
            } else {
                n
            };
            if let Some(i) = out.rfind("Restore ") {
                if let Some(j) = out[i..].find("%") {
                    let end = i + j;
                    let start = out[..end]
                        .trim_end_matches(|c: char| c.is_ascii_digit())
                        .len();
                    if end > start {
                        out.replace_range(start..end, &n.to_string());
                    }
                }
            }
        }
    }
    (out != text).then_some(out)
}

#[cfg(test)]
mod upgrade_tests {
    use super::*;
    #[test]
    fn tier_and_unique_fields_are_separate() {
        let p = Profile {
            balance: Balance::Original,
            ..Default::default()
        };
        for (key, field, before, after) in [
            ("mythical_genius_wand", "magic_power", 55, 86),
            ("mythical_genius_wand", "flat_magic_penetration", 7, 10),
            ("hunter_strike", "flat_physical_penetration", 10, 15),
            ("mythical_enchanted_talisman", "skill_cooldown_mult", 25, 20),
            ("mythical_sky_piercer", "adaptive_force", 33, 69),
            ("concentrated_energy", "vamp", 12, 20),
            ("mythical_necklace_of_durance", "hp", 203, 345),
        ] {
            assert_eq!(value(p, key, field, before), after, "{key}.{field}");
        }
        let r = crate::loadout::Rules {
            stats: p,
            ..Default::default()
        };
        for (key, expected) in [
            ("arcane_boots", "+10"),
            ("genius_wand", "+10"),
            ("expert_gloves", "30 Ability Power"),
            ("mythical_haas_claws", "25%"),
            ("concentrated_energy", "20%"),
            ("shadow_twinblades", "15%"),
        ] {
            let data: serde_json::Value =
                serde_json::from_str(include_str!("../text/item.i18n")).unwrap();
            let text = data["en"][key]["option"].as_str().unwrap();
            assert!(
                option(key, text, r).unwrap_or_default().contains(expected),
                "{key}"
            );
        }
    }
}
