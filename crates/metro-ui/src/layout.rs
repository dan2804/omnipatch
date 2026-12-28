use serde::{Deserialize, Serialize};
use crate::widget::ParameterDef;

/// High-level studio hardware classification so Synths, Guitar Pedals,
/// MIDI Rack FX units, and Digital Mixers are all first-class citizens.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceClass {
    #[default]
    Synthesizer,
    DrumMachine,
    GuitarPedal,
    RackEffects,
    DigitalMixer,
    MidiUtility,
}

impl DeviceClass {
    pub fn label(&self) -> &'static str {
        match self {
            DeviceClass::Synthesizer => "Synthesizer",
            DeviceClass::DrumMachine => "Drum Machine",
            DeviceClass::GuitarPedal => "Guitar Pedal",
            DeviceClass::RackEffects => "Rack Effects",
            DeviceClass::DigitalMixer => "Digital Mixer",
            DeviceClass::MidiUtility => "MIDI Utility",
        }
    }

    pub fn short_badge(&self) -> &'static str {
        match self {
            DeviceClass::Synthesizer => "SYNTH",
            DeviceClass::DrumMachine => "DRUM",
            DeviceClass::GuitarPedal => "PEDAL",
            DeviceClass::RackEffects => "RACK FX",
            DeviceClass::DigitalMixer => "MIXER",
            DeviceClass::MidiUtility => "MIDI",
        }
    }

    /// Infer the hardware class from a device model name and optional category string
    /// via the unified declarative `HardwareRegistry`.
    pub fn for_device(category: &str, model: &str) -> Self {
        crate::registry::HardwareRegistry::resolve("", model, category).device_class
    }

    pub fn for_model(model: &str) -> Self {
        Self::for_device("", model)
    }
}

/// Discrete module classes a hardware device may or may not support
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetroPivotItem {
    // Synthesizer & Drum Machine pivots
    Voice,
    MultiPerformance,
    Arpeggiator,
    Effects,
    DrumKit,
    // Guitar Pedal pivots
    PedalEngine,
    FootswitchExp,
    // Rack FX pivots
    SignalRouting,
    // Digital Mixer & Studio Processor pivots
    MixerChannels,
    EqDynamics,
    AuxMaster,
    // Universal system / MIDI pivot
    Global,
}

impl MetroPivotItem {
    pub fn label(&self) -> &'static str {
        match self {
            MetroPivotItem::Voice => "voice edit",
            MetroPivotItem::MultiPerformance => "multi / performance",
            MetroPivotItem::Arpeggiator => "arpeggiator / seq",
            MetroPivotItem::Effects => "effects routing",
            MetroPivotItem::DrumKit => "drum matrix",
            MetroPivotItem::PedalEngine => "tone / engine",
            MetroPivotItem::FootswitchExp => "switches & exp",
            MetroPivotItem::SignalRouting => "routing / i/o",
            MetroPivotItem::MixerChannels => "channel strips",
            MetroPivotItem::EqDynamics => "eq & dynamics",
            MetroPivotItem::AuxMaster => "aux & master",
            MetroPivotItem::Global => "system / global",
        }
    }

    pub fn id_str(&self) -> &'static str {
        match self {
            MetroPivotItem::Voice => "voice",
            MetroPivotItem::MultiPerformance => "multi",
            MetroPivotItem::Arpeggiator => "arp",
            MetroPivotItem::Effects => "fx",
            MetroPivotItem::DrumKit => "drum",
            MetroPivotItem::PedalEngine => "pedal_engine",
            MetroPivotItem::FootswitchExp => "footswitch_exp",
            MetroPivotItem::SignalRouting => "routing",
            MetroPivotItem::MixerChannels => "mixer_ch",
            MetroPivotItem::EqDynamics => "eq_dyn",
            MetroPivotItem::AuxMaster => "aux_master",
            MetroPivotItem::Global => "global",
        }
    }
}

/// Explicit hardware feature flags determining what is shown in the UI.
/// If a device lacks a capability (e.g. no arpeggiator on a Juno-106, or no oscillators
/// on a Strymon BigSky or Yamaha 02R), it is completely hidden to keep the UI authentic.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynthCapabilities {
    pub has_voice_edit: bool,
    pub has_multi_performance: bool,
    pub has_arpeggiator: bool,
    pub has_effects: bool,
    pub has_drum_kits: bool,
    #[serde(default)]
    pub has_pedal_engine: bool,
    #[serde(default)]
    pub has_footswitch_exp: bool,
    #[serde(default)]
    pub has_signal_routing: bool,
    #[serde(default)]
    pub has_mixer_channels: bool,
    #[serde(default)]
    pub has_eq_dynamics: bool,
    #[serde(default)]
    pub has_aux_master: bool,
    pub has_global: bool,
}

/// Alias emphasizing support across synths, pedals, rack FX, and mixers
pub type DeviceCapabilities = SynthCapabilities;

impl Default for SynthCapabilities {
    fn default() -> Self {
        Self {
            has_voice_edit: true,
            has_multi_performance: false,
            has_arpeggiator: false,
            has_effects: false,
            has_drum_kits: false,
            has_pedal_engine: false,
            has_footswitch_exp: false,
            has_signal_routing: false,
            has_mixer_channels: false,
            has_eq_dynamics: false,
            has_aux_master: false,
            has_global: true,
        }
    }
}

impl SynthCapabilities {
    /// Pure analog synth with no arp or multi (e.g. Minimoog, Pro-One)
    pub fn pure_analog() -> Self {
        Self::default()
    }

    /// Analog poly with on-board effects only (e.g. Roland Juno-106)
    pub fn analog_with_effects() -> Self {
        Self {
            has_effects: true,
            ..Self::default()
        }
    }

    /// Synth with arpeggiator/sequencer (e.g. Roland Jupiter-8, Novation Bass Station, Subsequent 37)
    pub fn with_arpeggiator() -> Self {
        Self {
            has_arpeggiator: true,
            has_effects: true,
            ..Self::default()
        }
    }

    /// Full-featured workstation with all synth subsystems (e.g. Korg Triton, Roland JV-1080, Yamaha Motif)
    pub fn full_workstation() -> Self {
        Self {
            has_voice_edit: true,
            has_multi_performance: true,
            has_arpeggiator: true,
            has_effects: true,
            has_drum_kits: true,
            has_global: true,
            ..Self::default()
        }
    }

    /// Dedicated drum machine / rhythm composer (e.g. TR-808, TR-909, Casio RZ-1)
    pub fn drum_machine() -> Self {
        Self {
            has_voice_edit: false,
            has_arpeggiator: true, // Step Sequencer
            has_drum_kits: true,
            has_global: true,
            ..Self::default()
        }
    }

    /// MIDI Guitar Pedal / Stompbox (e.g. Strymon BigSky, Chase Bliss CXM 1978, Eventide H90, Boss DD-500)
    pub fn guitar_pedal() -> Self {
        Self {
            has_voice_edit: false,
            has_pedal_engine: true,
            has_footswitch_exp: true,
            has_global: true,
            ..Self::default()
        }
    }

    /// Studio MIDI Rack Effects Processor (e.g. Eventide H3000, Lexicon PCM90, TC 2290, Ensoniq DP/4)
    pub fn rack_effects() -> Self {
        Self {
            has_voice_edit: false,
            has_signal_routing: true,
            has_effects: true,
            has_eq_dynamics: true,
            has_global: true,
            ..Self::default()
        }
    }

    /// Digital Mixing Console (e.g. Yamaha 02R, 01V, Behringer X32, Allen & Heath SQ-5)
    pub fn digital_mixer() -> Self {
        Self {
            has_voice_edit: false,
            has_mixer_channels: true,
            has_eq_dynamics: true,
            has_aux_master: true,
            has_global: true,
            ..Self::default()
        }
    }

    /// Automatically resolves capabilities from device category and model name
    pub fn for_device(category: &str, model: &str) -> Self {
        match DeviceClass::for_device(category, model) {
            DeviceClass::GuitarPedal => Self::guitar_pedal(),
            DeviceClass::RackEffects => Self::rack_effects(),
            DeviceClass::DigitalMixer => Self::digital_mixer(),
            DeviceClass::DrumMachine => Self::drum_machine(),
            DeviceClass::MidiUtility => Self {
                has_voice_edit: false,
                has_signal_routing: true,
                has_global: true,
                ..Self::default()
            },
            DeviceClass::Synthesizer => {
                let mdl = model.to_lowercase();
                if mdl.contains("triton") || mdl.contains("motif") || mdl.contains("fantom") || mdl.contains("workstation") {
                    Self::full_workstation()
                } else if mdl.contains("juno") {
                    Self::analog_with_effects()
                } else if mdl.contains("sub 37") || mdl.contains("subsequent") || mdl.contains("prophet") || mdl.contains("jupiter") {
                    Self::with_arpeggiator()
                } else {
                    Self::pure_analog()
                }
            }
        }
    }

    /// Automatically resolves capabilities from the instrument model
    pub fn for_model(model: &str) -> Self {
        Self::for_device("", model)
    }

    /// Returns the active pivot items in canonical display order
    pub fn active_pivots(&self) -> Vec<MetroPivotItem> {
        let mut list = Vec::new();
        if self.has_voice_edit { list.push(MetroPivotItem::Voice); }
        if self.has_multi_performance { list.push(MetroPivotItem::MultiPerformance); }
        if self.has_arpeggiator { list.push(MetroPivotItem::Arpeggiator); }
        if self.has_pedal_engine { list.push(MetroPivotItem::PedalEngine); }
        if self.has_footswitch_exp { list.push(MetroPivotItem::FootswitchExp); }
        if self.has_signal_routing { list.push(MetroPivotItem::SignalRouting); }
        if self.has_mixer_channels { list.push(MetroPivotItem::MixerChannels); }
        if self.has_effects { list.push(MetroPivotItem::Effects); }
        if self.has_eq_dynamics { list.push(MetroPivotItem::EqDynamics); }
        if self.has_aux_master { list.push(MetroPivotItem::AuxMaster); }
        if self.has_drum_kits { list.push(MetroPivotItem::DrumKit); }
        if self.has_global { list.push(MetroPivotItem::Global); }
        list
    }
}

/// A vertical column within the Metro horizontal panoramic hub
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetroColumn {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    pub color: String,
    pub text_color: String,
    pub width_px: u32,
    #[serde(default)]
    pub pivot_class: Option<MetroPivotItem>,
    pub parameters: Vec<ParameterDef>,
    #[serde(default)]
    pub footer_labels: Vec<String>,
}

impl MetroColumn {
    pub fn new(id: &str, title: &str, color: &str, text_color: &str) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            subtitle: None,
            color: color.to_string(),
            text_color: text_color.to_string(),
            width_px: 320,
            pivot_class: Some(MetroPivotItem::Voice),
            parameters: Vec::new(),
            footer_labels: Vec::new(),
        }
    }

    pub fn with_pivot(mut self, pivot: MetroPivotItem) -> Self {
        self.pivot_class = Some(pivot);
        self
    }

    pub fn with_width(mut self, width: u32) -> Self {
        self.width_px = width;
        self
    }

    pub fn with_subtitle(mut self, sub: &str) -> Self {
        self.subtitle = Some(sub.to_string());
        self
    }

    pub fn add_param(mut self, param: ParameterDef) -> Self {
        self.parameters.push(param);
        self
    }

    pub fn with_footer(mut self, left: &str, right: &str) -> Self {
        self.footer_labels = vec![left.to_string(), right.to_string()];
        self
    }
}

/// Windows 8 Live Tile size specifications
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TileSize {
    #[default]
    Square1x1,
    Wide2x1,
    Large2x2,
}

/// A Windows 8 Live Tile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetroTile {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub badge: Option<String>,
    #[serde(default)]
    pub glyph: Option<crate::icon::SynthGlyph>,
    #[serde(default)]
    pub hardware_graphic: Option<crate::icon::SynthHardwareGraphic>,
    pub size: TileSize,
    pub bg_color: String,
    pub text_color: String,
    #[serde(default)]
    pub live_value: Option<String>,
    #[serde(default)]
    pub action: Option<String>,
}

impl MetroTile {
    pub fn new(id: &str, title: &str, bg_color: &str, text_color: &str) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            subtitle: None,
            badge: None,
            glyph: None,
            hardware_graphic: None,
            size: TileSize::Square1x1,
            bg_color: bg_color.to_string(),
            text_color: text_color.to_string(),
            live_value: None,
            action: None,
        }
    }

    pub fn wide(mut self) -> Self {
        self.size = TileSize::Wide2x1;
        self
    }

    pub fn large(mut self) -> Self {
        self.size = TileSize::Large2x2;
        self
    }

    pub fn with_glyph(mut self, glyph: crate::icon::SynthGlyph) -> Self {
        self.glyph = Some(glyph);
        self
    }

    pub fn with_hardware_graphic(mut self, graphic: crate::icon::SynthHardwareGraphic) -> Self {
        self.hardware_graphic = Some(graphic);
        self
    }

    pub fn with_badge(mut self, badge: &str) -> Self {
        self.badge = Some(badge.to_string());
        self
    }

    pub fn with_subtitle(mut self, sub: &str) -> Self {
        self.subtitle = Some(sub.to_string());
        self
    }

    pub fn with_value(mut self, val: &str) -> Self {
        self.live_value = Some(val.to_string());
        self
    }

    pub fn with_action(mut self, action: &str) -> Self {
        self.action = Some(action.to_string());
        self
    }
}

/// Action button in the circular Windows 8 App Bar
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppBarAction {
    pub id: String,
    pub label: String,
    pub icon_glyph: String,
}

/// Complete Metro Hub layout representing a full application view
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetroHub {
    pub title: String,
    pub subtitle: String,
    pub manufacturer_badge: String,
    pub active_patch_name: String,
    #[serde(default)]
    pub device_manufacturer: String,
    #[serde(default)]
    pub device_model: String,
    #[serde(default)]
    pub hardware_specs: Vec<String>,
    #[serde(default)]
    pub patch_banks: Vec<String>,
    #[serde(default)]
    pub preset_names: Vec<String>,
    #[serde(default)]
    pub sysex_summary: String,
    #[serde(default)]
    pub device_class: DeviceClass,
    pub capabilities: SynthCapabilities,
    pub active_pivot: MetroPivotItem,
    pub columns: Vec<MetroColumn>,
    pub tiles: Vec<MetroTile>,
    pub app_bar_actions: Vec<AppBarAction>,
}

impl MetroHub {
    pub fn new(title: &str, subtitle: &str, badge: &str) -> Self {
        Self {
            title: title.to_string(),
            subtitle: subtitle.to_string(),
            manufacturer_badge: badge.to_string(),
            active_patch_name: "DEFAULT PRESET".to_string(),
            device_manufacturer: badge.to_string(),
            device_model: title.to_string(),
            hardware_specs: Vec::new(),
            patch_banks: Vec::new(),
            preset_names: Vec::new(),
            sysex_summary: String::new(),
            device_class: DeviceClass::Synthesizer,
            capabilities: SynthCapabilities::default(),
            active_pivot: MetroPivotItem::Voice,
            columns: Vec::new(),
            tiles: Vec::new(),
            app_bar_actions: vec![
                AppBarAction { id: "audition".into(), label: "audition".into(), icon_glyph: "▶".into() },
                AppBarAction { id: "init".into(), label: "init patch".into(), icon_glyph: "↺".into() },
                AppBarAction { id: "randomize".into(), label: "randomize".into(), icon_glyph: "⚄".into() },
                AppBarAction { id: "compare".into(), label: "compare a/b".into(), icon_glyph: "⇄".into() },
                AppBarAction { id: "send".into(), label: "send dump".into(), icon_glyph: "⤒".into() },
                AppBarAction { id: "fetch".into(), label: "fetch dump".into(), icon_glyph: "⤓".into() },
            ],
        }
    }

    pub fn with_device_identity(mut self, manufacturer: &str, model: &str) -> Self {
        self.device_manufacturer = manufacturer.to_string();
        self.device_model = model.to_string();
        self
    }

    pub fn with_hardware_specs(mut self, specs: Vec<String>) -> Self {
        self.hardware_specs = specs;
        self
    }

    pub fn with_patch_banks(mut self, banks: Vec<String>) -> Self {
        self.patch_banks = banks;
        self
    }

    pub fn with_preset_names(mut self, presets: Vec<String>) -> Self {
        self.preset_names = presets;
        self
    }

    pub fn with_sysex_summary(mut self, summary: &str) -> Self {
        self.sysex_summary = summary.to_string();
        self
    }

    pub fn with_device_class(mut self, class: DeviceClass) -> Self {
        self.device_class = class;
        self
    }

    pub fn with_capabilities(mut self, caps: SynthCapabilities) -> Self {
        if let Some(first_pivot) = caps.active_pivots().first().copied() {
            self.active_pivot = first_pivot;
        }
        self.capabilities = caps;
        self
    }

    pub fn add_column(&mut self, col: MetroColumn) {
        self.columns.push(col);
    }

    pub fn add_tile(&mut self, tile: MetroTile) {
        self.tiles.push(tile);
    }

    /// Re-applies a `MetroTheme`'s column palette to all columns in this hub
    pub fn apply_theme(&mut self, theme: &crate::theme::MetroTheme) {
        let palette_slots = [
            (&theme.palette.col1, &theme.palette.col1_text),
            (&theme.palette.col2, &theme.palette.col2_text),
            (&theme.palette.col3, &theme.palette.col3_text),
            (&theme.palette.col4, &theme.palette.col4_text),
            (&theme.palette.col5, &theme.palette.col5_text),
        ];
        for (idx, col) in self.columns.iter_mut().enumerate() {
            let (bg, fg) = palette_slots[idx % palette_slots.len()];
            col.color = bg.clone();
            col.text_color = fg.clone();
        }
    }
}
