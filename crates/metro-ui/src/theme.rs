use std::collections::HashMap;
use std::sync::OnceLock;
use serde::{Deserialize, Serialize};

use crate::registry::HardwareRegistry;

/// Vibrancy modes for Windows 8 Metro UI styling.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VibrancyMode {
    /// Full solid color blocks across entire module panels (authentic saturated Metro)
    #[default]
    SolidColor,
    /// Pure white canvas with vivid neon accent headers and controls (Surface RT style)
    SurfaceLight,
    /// Deep dark studio background with fluorescent glowing tracks and accents
    NeonDark,
}

/// A comprehensive color palette for Metro UI layouts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetroPalette {
    pub page_bg: String,
    pub card_bg: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub accent_primary: String,
    pub col1: String,
    pub col1_text: String,
    pub col2: String,
    pub col2_text: String,
    pub col3: String,
    pub col3_text: String,
    pub col4: String,
    pub col4_text: String,
    pub col5: String,
    pub col5_text: String,
    pub stripes: Vec<String>,
}

/// High-level hardware category for organizing built-in Metro themes in UI dropdowns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeGroup {
    SynthsAndDrums,
    PedalsAndRackFx,
    DigitalMixers,
}

impl ThemeGroup {
    /// All built-in theme groups in deterministic display order.
    pub const ALL: [Self; 3] = [
        Self::SynthsAndDrums,
        Self::PedalsAndRackFx,
        Self::DigitalMixers,
    ];

    /// Full Metro uppercase section heading.
    pub fn label(&self) -> &'static str {
        match self {
            Self::SynthsAndDrums => "SYNTHS & DRUMS",
            Self::PedalsAndRackFx => "PEDALS & RACK FX",
            Self::DigitalMixers => "DIGITAL MIXERS",
        }
    }

    /// Compact filter tab label.
    pub fn short_label(&self) -> &'static str {
        match self {
            Self::SynthsAndDrums => "SYNTHS",
            Self::PedalsAndRackFx => "PEDALS / FX",
            Self::DigitalMixers => "MIXERS",
        }
    }
}

/// Complete theme definition for a Metro UI view.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetroTheme {
    pub id: String,
    pub name: String,
    pub manufacturer_badge: String,
    pub mode: VibrancyMode,
    pub palette: MetroPalette,
}

static BUILTIN_THEMES_GROUPED: OnceLock<Vec<(ThemeGroup, Vec<MetroTheme>)>> = OnceLock::new();
static BUILTIN_THEMES: OnceLock<HashMap<String, MetroTheme>> = OnceLock::new();

impl MetroTheme {
    /// Returns all built-in hardware palettes organized into deterministic categories
    /// matching `assets/themes/{synths,pedals_fx,mixers}.json` (cached once).
    pub fn grouped_builtin() -> &'static [(ThemeGroup, Vec<MetroTheme>)] {
        BUILTIN_THEMES_GROUPED.get_or_init(|| {
            let sources = [
                (ThemeGroup::SynthsAndDrums, include_str!("../assets/themes/synths.json")),
                (ThemeGroup::PedalsAndRackFx, include_str!("../assets/themes/pedals_fx.json")),
                (ThemeGroup::DigitalMixers, include_str!("../assets/themes/mixers.json")),
            ];
            sources
                .into_iter()
                .map(|(group, src)| {
                    let batch: Vec<MetroTheme> =
                        serde_json::from_str(src).expect("Invalid built-in MetroTheme JSON table");
                    (group, batch)
                })
                .collect()
        })
    }

    /// Returns all built-in hardware palettes indexed by canonical theme ID (cached once).
    pub fn all_builtin() -> &'static HashMap<String, MetroTheme> {
        BUILTIN_THEMES.get_or_init(|| {
            let mut map = HashMap::new();
            for (_, batch) in Self::grouped_builtin() {
                for theme in batch {
                    map.insert(theme.id.clone(), theme.clone());
                }
            }
            map
        })
    }

    /// Looks up a built-in hardware palette by its canonical theme ID.
    pub fn by_id(id: &str) -> Option<Self> {
        Self::all_builtin().get(id).cloned()
    }

    fn require(id: &str) -> Self {
        Self::by_id(id).unwrap_or_else(|| panic!("Missing built-in MetroTheme '{id}'"))
    }

    // =========================================================================
    // CONVENIENCE CONSTRUCTORS (Backed by assets/themes/*.json)
    // =========================================================================

    // Roland Synths & Drums
    pub fn juno_106() -> Self { Self::require("roland_juno_106") }
    pub fn tb_303() -> Self { Self::require("roland_tb_303") }
    pub fn tr_808() -> Self { Self::require("roland_tr_808") }
    pub fn tr_909() -> Self { Self::require("roland_tr_909") }
    pub fn jupiter_8() -> Self { Self::require("roland_jupiter_8") }
    pub fn jd_800() -> Self { Self::require("roland_jd_800") }
    pub fn d_50() -> Self { Self::require("roland_d_50") }

    // Yamaha Synths
    pub fn yamaha_dx7() -> Self { Self::require("yamaha_dx7") }
    pub fn yamaha_an1x() -> Self { Self::require("yamaha_an1x") }
    pub fn yamaha_cs80() -> Self { Self::require("yamaha_cs80") }
    pub fn yamaha_sy77() -> Self { Self::require("yamaha_sy77") }

    // Korg Synths
    pub fn korg_ms20() -> Self { Self::require("korg_ms20") }
    pub fn korg_wavestation() -> Self { Self::require("korg_wavestation") }
    pub fn korg_triton() -> Self { Self::require("korg_triton") }
    pub fn korg_m1() -> Self { Self::require("korg_m1") }
    pub fn korg_microkorg() -> Self { Self::require("korg_microkorg") }

    // Moog, Sequential, Waldorf, Clavia, Access, E-MU, Casio, Ensoniq, Novation, Akai, Oberheim
    pub fn moog_minimoog() -> Self { Self::require("moog_minimoog") }
    pub fn moog_subsequent_37() -> Self { Self::require("moog_subsequent_37") }
    pub fn sequential_prophet_5() -> Self { Self::require("sequential_prophet_5") }
    pub fn sequential_pro_one() -> Self { Self::require("sequential_pro_one") }
    pub fn waldorf_microwave() -> Self { Self::require("waldorf_microwave") }
    pub fn waldorf_blofeld() -> Self { Self::require("waldorf_blofeld") }
    pub fn access_virus() -> Self { Self::require("access_virus_ti") }
    pub fn nord_lead() -> Self { Self::require("nord_lead") }
    pub fn emu_orbit() -> Self { Self::require("emu_orbit_3") }
    pub fn emu_planet_phatt() -> Self { Self::require("emu_planet_phatt") }
    pub fn casio_cz() -> Self { Self::require("casio_cz_101") }
    pub fn casio_rz_1() -> Self { Self::require("casio_rz_1") }
    pub fn ensoniq_fizmo() -> Self { Self::require("ensoniq_fizmo") }
    pub fn novation_bass_station() -> Self { Self::require("novation_bass_station") }
    pub fn akai_mpc3000() -> Self { Self::require("akai_mpc3000") }
    pub fn oberheim_ob_xa() -> Self { Self::require("oberheim_ob_xa") }

    // Guitar Pedals & Rack FX
    pub fn strymon_bigsky() -> Self { Self::require("strymon_bigsky") }
    pub fn chase_bliss_cxm1978() -> Self { Self::require("chase_bliss_cxm1978") }
    pub fn eventide_h3000() -> Self { Self::require("eventide_h3000") }
    pub fn lexicon_pcm90() -> Self { Self::require("lexicon_pcm90") }
    pub fn tc_2290() -> Self { Self::require("tc_2290") }

    // Yamaha Digital Mixers
    pub fn yamaha_03d() -> Self { Self::require("yamaha_03d") }
    pub fn yamaha_01v96() -> Self { Self::require("yamaha_01v96") }
    pub fn yamaha_02r() -> Self { Self::require("yamaha_02r") }
    pub fn yamaha_02r96() -> Self { Self::require("yamaha_02r96") }
    pub fn yamaha_dm1000() -> Self { Self::require("yamaha_dm1000") }
    pub fn yamaha_dm2000() -> Self { Self::require("yamaha_dm2000") }

    // Tascam Digital Mixers
    pub fn tascam_tmd1000() -> Self { Self::require("tascam_tmd1000") }
    pub fn tascam_tmd4000() -> Self { Self::require("tascam_tmd4000") }
    pub fn tascam_dm24() -> Self { Self::require("tascam_dm24") }
    pub fn tascam_dm3200() -> Self { Self::require("tascam_dm3200") }
    pub fn tascam_dm4800() -> Self { Self::require("tascam_dm4800") }
    pub fn tascam_tmd8000() -> Self { Self::require("tascam_tmd8000") }

    // Roland Digital Mixers
    pub fn roland_vm3100() -> Self { Self::require("roland_vm3100") }
    pub fn roland_vmc7100() -> Self { Self::require("roland_vmc7100") }
    pub fn roland_vmc7200() -> Self { Self::require("roland_vmc7200") }
    pub fn roland_vs1680() -> Self { Self::require("roland_vs1680") }
    pub fn roland_vs2480() -> Self { Self::require("roland_vs2480") }
    pub fn roland_m480() -> Self { Self::require("roland_m480") }

    // Mackie, Panasonic & Behringer Digital Mixers
    pub fn mackie_d8b() -> Self { Self::require("mackie_d8b") }
    pub fn mackie_dxb() -> Self { Self::require("mackie_dxb") }
    pub fn mackie_tt24() -> Self { Self::require("mackie_tt24") }
    pub fn panasonic_wrda7() -> Self { Self::require("panasonic_wrda7") }
    pub fn behringer_x32() -> Self { Self::require("behringer_x32") }

    // Fallback Modern Windows 8 Cobalt
    pub fn windows_8_cobalt() -> Self { Self::require("win8_cobalt") }
}

/// Intelligent chromatic resolver backed by the unified declarative `HardwareRegistry`.
pub struct HardwarePaletteResolver;

impl HardwarePaletteResolver {
    /// Resolves the tailored physical hardware palette for a given manufacturer and model.
    pub fn resolve(manufacturer: &str, model: &str) -> MetroTheme {
        let resolved = HardwareRegistry::resolve(manufacturer, model, "");
        if let Some(mut theme) = MetroTheme::by_id(resolved.theme_id) {
            if resolved.rule_id == "default_fallback" && !manufacturer.is_empty() {
                theme.manufacturer_badge = manufacturer.to_uppercase();
            }
            return theme;
        }
        let mut fallback = MetroTheme::windows_8_cobalt();
        if !manufacturer.is_empty() {
            fallback.manufacturer_badge = manufacturer.to_uppercase();
        }
        fallback
    }

    /// Resolves a theme and applies any `ui_theme` overrides declared in a device's `profile.yaml`.
    pub fn resolve_with_custom(
        manufacturer: &str,
        model: &str,
        custom_overrides: Option<&HashMap<String, serde_json::Value>>,
    ) -> MetroTheme {
        let mut theme = Self::resolve(manufacturer, model);

        if let Some(map) = custom_overrides {
            if let Some(val) = map.get("col1").and_then(|v| v.as_str()) {
                theme.palette.col1 = val.to_string();
            }
            if let Some(val) = map.get("col2").and_then(|v| v.as_str()) {
                theme.palette.col2 = val.to_string();
            }
            if let Some(val) = map.get("col3").and_then(|v| v.as_str()) {
                theme.palette.col3 = val.to_string();
            }
            if let Some(val) = map.get("col4").and_then(|v| v.as_str()) {
                theme.palette.col4 = val.to_string();
            }
            if let Some(val) = map.get("col5").and_then(|v| v.as_str()) {
                theme.palette.col5 = val.to_string();
            }
            if let Some(val) = map.get("page_bg").and_then(|v| v.as_str()) {
                theme.palette.page_bg = val.to_string();
            }
            if let Some(val) = map.get("accent_primary").and_then(|v| v.as_str()) {
                theme.palette.accent_primary = val.to_string();
            }
        }

        theme
    }
}
