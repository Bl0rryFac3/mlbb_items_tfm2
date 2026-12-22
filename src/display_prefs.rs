//! Machine-local display settings. These never enter a career or affect a sim.
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicU8, Ordering},
    Mutex, OnceLock,
};

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Preferences {
    quality: Quality,
}
#[derive(Debug, Default, Copy, Clone, Eq, PartialEq, Deserialize, Serialize)]
pub(crate) enum Quality {
    Low,
    Medium,
    #[default]
    High,
}
pub(crate) const CHOICES: [Quality; 3] = [Quality::Low, Quality::Medium, Quality::High];
static QUALITY: AtomicU8 = AtomicU8::new(2);
fn path() -> std::path::PathBuf {
    crate::config::mod_dir().join("display-preferences.json")
}
fn prefs() -> &'static Mutex<Preferences> {
    static PREFS: OnceLock<Mutex<Preferences>> = OnceLock::new();
    PREFS.get_or_init(|| {
        let p: Preferences = std::fs::read(path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        QUALITY.store(p.quality as u8, Ordering::Relaxed);
        Mutex::new(p)
    })
}
pub(crate) fn initialize() {
    let _ = prefs();
}
pub(crate) fn quality() -> Quality {
    CHOICES[QUALITY.load(Ordering::Relaxed) as usize]
}
fn save(p: &Preferences) {
    if let Ok(data) = serde_json::to_vec_pretty(p) {
        if let Err(e) = std::fs::write(path(), data) {
            crate::purchase_timeline::trace(|| {
                format!("local display preferences only apply this session: {e}")
            });
        }
    }
}
pub(crate) fn select(q: Quality) {
    if let Ok(mut p) = prefs().lock() {
        if p.quality != q {
            p.quality = q;
            QUALITY.store(q as u8, Ordering::Relaxed);
            save(&p);
        }
    }
}
impl Quality {
    pub fn shows(self, name: &str) -> bool {
        match name {
            // Never hide a rescue or execution cue.
            "mlbb_sky_piercer_execute"
            | "mlbb_lifeline_formation"
            | "mlbb_flask_blessing"
            | "mlbb_queens_wings_activate"
            | "mlbb_blood_wings_formation"
            | "mlbb_twilight_guard" => true,
            "mlbb_windtalker_typhoon" | "mlbb_arcane_weapon_hit" | "mlbb_wishing_lantern_burst" => {
                self == Self::High
            }
            _ => self != Self::Low,
        }
    }
}
#[test]
fn quality_preserves_critical_cues() {
    for v in CHOICES {
        assert!(v.shows("mlbb_sky_piercer_execute"));
    }
    assert!(!Quality::Low.shows("mlbb_magic_start"));
    assert!(Quality::Medium.shows("mlbb_magic_start"));
    assert!(!Quality::Medium.shows("mlbb_windtalker_typhoon"));
    assert!(Quality::High.shows("mlbb_windtalker_typhoon"));
}
