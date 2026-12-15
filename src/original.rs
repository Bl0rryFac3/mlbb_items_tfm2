//! Numeric equipment bonuses from the bundled import, not an online data feed.
//! Read the original labels. The import's preconverted "stats" sometimes
//! folds mana into HP or treats flat movement as a percentage.
use std::{collections::HashMap, sync::OnceLock};
use crate::loadout::{Balance, Profile};

type Values = HashMap<&'static str, i64>;
type Table = HashMap<String, Values>;

fn fields(text: &str) -> Values {
    let mut out = Values::new();
    for part in text.split(',') {
        let Some((number, label)) = part.trim().split_once(' ') else { continue };
        let Ok(n) = number.trim_start_matches('+').trim_end_matches('%').parse::<i64>() else {continue};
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
        let rows: HashMap<String, serde_json::Value> = serde_json::from_str(
            include_str!("../catalog/arena-import.json")).expect("validated equipment import");
        rows.into_iter().map(|(key, v)| {
            let name = if key == "dagger" { "mlbb_dagger".to_owned() } else { key };
            (name, fields(v["bonus_text"].as_str().unwrap_or_default()))
        }).collect()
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
            let Some(row) = table().get(name) else { return current };
            // Mythicals are a TFM2 extension. Use the base item's original
            // numbers for supported stats, without a second 35% multiplier.
            if let Some(&value) = row.get(field) { return value; }
            if name != key && matches!(field,"skill_cooldown_mult" | "ult_cooldown_mult") {
                return (current - 5).max(0);
            }
            current
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_uses_source_labels_without_fake_mana_or_flat_speed_conversion() {
        let p = Profile { balance: Balance::Original, ..Default::default() };
        for (key, stat, before, after) in [
            ("blade_of_despair", "attack",72,160),
            ("mythical_blade_of_despair","attack",97,160),
            ("mythical_blade_of_despair","skill_cooldown_mult",5,0),
            ("mlbb_dagger","attack",6,15),
            ("holy_crystal","magic_power",91,165),
            ("guardian_helmet","hp",900,1800),
            ("guardian_helmet","hp_regen",10,20),
            ("warrior_boots","defence",13,18),
            ("clock_of_destiny","hp",200,400),
            ("arcane_boots","flat_magic_penetration",7,10),
            ("war_axe","ult_cooldown_mult",10,10),
            ("enchanted_talisman","skill_cooldown_mult",20,15),
            ("sky_piercer","adaptive_force",33,60),
            ("power_crystal","hp",0,0),
            ("demon_shoes","hp_regen",0,0),
            ("windtalker","move_speed_mult",5,5),
            ("shadow_twinblades","vamp",4,15),
            ("wizard_boots","hp",115,115),
        ] {
            assert_eq!(value(p,key,stat,before),after,"{key} {stat}");
            assert_eq!(value(Profile::default(),key,stat,before),before);
        }
        assert_eq!(crate::mlbb::catalog_rows().filter(|r| table().contains_key(r.0)).count(),94);
    }
    #[test]
    fn custom_groups_change_only_the_requested_flats() {
        let p = Profile { balance: Balance::Custom, scales: [125,50,200] };
        for (field, original, result) in [("attack",72,90),("hp",900,450),("defence",80,160),
            ("magic_resistance",17,34),("attack_speed_mult",30,30),("crit_chance",20,20)] {
            assert_eq!(value(p,"item",field,original),result);
        }
    }
}
