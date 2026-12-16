//! Career options added after v1.11. The original purchase mode and policy
//! records remain readable independently by old clients.
use mod_api_stable::{StableClient, StableServerCtx};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

const KEY: &str = "mlbb_equipment_rules_v1";
pub(crate) const HISTORY: &str = "mlbb_equipment_sets_v1";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Boots {
    #[default]
    Off,
    Marksmen,
    Damage,
    Everyone,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Balance {
    #[default]
    Balanced,
    Original,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Profile {
    pub balance: Balance,
    // Flat attack and magic power, health and regeneration, both defenses.
    pub scales: [u16; 3],
}
impl Default for Profile {
    fn default() -> Self {
        Self { balance: Balance::Balanced, scales: [100; 3] }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Rules {
    pub boots: Boots,
    pub stats: Profile,
    pub modern_boots: bool,
    pub modern_roam: bool,
    pub potions: bool,
}

impl Rules {
    pub fn checked(mut self) -> Self {
        for value in &mut self.stats.scales {
            if ![50,75,100,125,150,175,200].contains(value) { *value = 100; }
        }
        self
    }

    pub fn frozen(mut self, swaps: super::shop_mode::Swaps) -> Self {
        if swaps == super::shop_mode::Swaps::Off { self.boots = Boots::Off; }
        if self.stats.balance != Balance::Custom { self.stats.scales = [100; 3]; }
        self
    }

    pub fn cycle(&mut self, i: usize) {
        let value = &mut self.stats.scales[i];
        *value = if *value >= 200 { 50 } else { *value + 25 };
    }
}

#[derive(Default)]
struct Choices {
    selected: Rules,
    request: Option<Rules>,
    pending: Option<Rules>,
}

static CHOICES: Mutex<Choices> = Mutex::new(Choices {
    selected: Rules { modern_boots: false, modern_roam: false, potions: false, boots: Boots::Off, stats: Profile { balance: Balance::Balanced, scales: [100;3] } },
    request: None, pending: None,
});

pub(crate) fn selected() -> Rules {
    if crate::multiplayer::active() { return Rules::default(); }
    CHOICES.lock().map(|c| c.selected).unwrap_or_default()
}

pub(crate) fn request(value: Rules) {
    if let Ok(mut c) = CHOICES.lock() { c.request = Some(value.checked()); }
}

fn decode(s: Option<String>) -> Rules {
    s.and_then(|s| serde_json::from_str::<Rules>(&s).ok()).unwrap_or_default().checked()
}

pub(crate) fn reset() {
    if let Ok(mut c) = CHOICES.lock() { *c = Choices::default(); }
}

pub(crate) fn restore(ctx: &StableServerCtx<'_>) {
    let selected = decode(ctx.save_get_string(KEY));
    if let Ok(mut c) = CHOICES.lock() {
        *c = Choices { selected, ..Choices::default() };
    }
}

pub(crate) fn client(ctx: &mut StableClient<'_>, fresh: bool, command: &str) {
    if fresh {
        let selected = decode(ctx.save_get_string(KEY));
        if let Ok(mut c) = CHOICES.lock() {
            c.selected = selected;
            c.request = None;
        }
    }
    let Some(choice) = CHOICES.lock().ok().and_then(|mut c| c.request.take()) else { return };
    if !crate::shop_mode::editable(ctx) || choice == selected() { return; }
    if serde_json::to_string(&choice).is_ok_and(|text| ctx.save_set_string(KEY, &text)) {
        if let Ok(mut c) = CHOICES.lock() {
            c.selected = choice;
            c.pending = Some(choice);
        }
        crate::purchase_timeline::trace(|| format!("equipment saved {choice:?}"));
        ctx.send_command(command, &[]);
    }
}

pub(crate) fn server(ctx: &mut StableServerCtx<'_>) {
    if crate::multiplayer::active() { return; }
    let Some(choice) = CHOICES.lock().ok().and_then(|c| c.pending) else { return };
    if serde_json::to_string(&choice).is_ok_and(|text| ctx.save_set_string(KEY, &text)) {
        if let Ok(mut c) = CHOICES.lock() {
            if c.pending == Some(choice) { c.pending = None; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_and_invalid_profiles_keep_v111_defaults() {
        for text in [None,Some("{}".into()),Some("invalid".into()),Some(r#"{"boots":"typo"}"#.into())] {
            assert_eq!(decode(text), Rules::default());
        }
        let mut rules = Rules { boots: Boots::Marksmen, stats: Profile {
            balance: Balance::Custom, scales: [0,200,65535] }, ..Default::default() }.checked();
        assert_eq!(rules.stats.scales, [100,200,100]);
        rules.cycle(1);
        assert_eq!(rules.stats.scales[1],50);
        assert_eq!(decode(serde_json::to_string(&rules).ok()),rules);
        assert_eq!(rules.frozen(crate::shop_mode::Swaps::Off).boots,Boots::Off);
    }
}
