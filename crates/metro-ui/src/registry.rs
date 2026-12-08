use std::sync::OnceLock;
use serde::{Deserialize, Serialize};

use crate::icon::{SynthGlyph, SynthHardwareGraphic};
use crate::layout::DeviceClass;

/// Declarative matching rule loaded from `assets/hardware_registry.json`.
///
/// Serves as the single source of truth mapping a device's manufacturer,
/// model name, and category to its `DeviceClass`, `SynthGlyph`,
/// real-life `SynthHardwareGraphic`, and `MetroTheme` ID.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareRule {
    pub id: String,
    #[serde(default)]
    pub mfg_must_match: Vec<String>,
    #[serde(default)]
    pub any_mfg: Vec<String>,
    #[serde(default)]
    pub any_model: Vec<String>,
    #[serde(default)]
    pub any_category: Vec<String>,
    #[serde(default)]
    pub exclude_model: Vec<String>,
    pub device_class: DeviceClass,
    pub glyph: SynthGlyph,
    pub graphic: SynthHardwareGraphic,
    pub theme_id: String,
}

impl HardwareRule {
    fn matches(&self, mfg: &str, mdl: &str, cat: &str) -> bool {
        if self.exclude_model.iter().any(|ex| mdl.contains(ex.as_str())) {
            return false;
        }
        if !self.mfg_must_match.is_empty()
            && !self.mfg_must_match.iter().any(|m| mfg.contains(m.as_str()))
        {
            return false;
        }
        if self.any_mfg.is_empty() && self.any_model.is_empty() && self.any_category.is_empty() {
            return !self.mfg_must_match.is_empty();
        }
        self.any_mfg.iter().any(|m| mfg.contains(m.as_str()))
            || self.any_model.iter().any(|m| mdl.contains(m.as_str()))
            || self.any_category.iter().any(|c| cat.contains(c.as_str()))
    }
}

/// Complete resolved UI identity for a hardware device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedHardware {
    pub rule_id: &'static str,
    pub device_class: DeviceClass,
    pub glyph: SynthGlyph,
    pub graphic: SynthHardwareGraphic,
    pub theme_id: &'static str,
}

static REGISTRY_RULES: OnceLock<Vec<HardwareRule>> = OnceLock::new();

/// Single unified declarative hardware registry backed by `assets/hardware_registry.json`.
pub struct HardwareRegistry;

impl HardwareRegistry {
    /// Returns the ordered compile-time rule table (parsed once and cached).
    pub fn rules() -> &'static [HardwareRule] {
        REGISTRY_RULES
            .get_or_init(|| {
                serde_json::from_str(include_str!("../assets/hardware_registry.json"))
                    .expect("Invalid assets/hardware_registry.json")
            })
            .as_slice()
    }

    /// Resolves a device's class, glyph, real-life graphic, and theme ID in one pass.
    pub fn resolve(manufacturer: &str, model: &str, category: &str) -> ResolvedHardware {
        let mfg = manufacturer.to_lowercase();
        let mdl = model.to_lowercase();
        let cat = category.to_lowercase();

        for rule in Self::rules() {
            if rule.matches(&mfg, &mdl, &cat) {
                return ResolvedHardware {
                    rule_id: rule.id.as_str(),
                    device_class: rule.device_class,
                    glyph: rule.glyph,
                    graphic: rule.graphic,
                    theme_id: rule.theme_id.as_str(),
                };
            }
        }

        ResolvedHardware {
            rule_id: "default_fallback",
            device_class: DeviceClass::Synthesizer,
            glyph: SynthGlyph::Keyboard,
            graphic: SynthHardwareGraphic::GenericKeyboard,
            theme_id: "win8_cobalt",
        }
    }
}
