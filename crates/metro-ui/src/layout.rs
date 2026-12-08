use serde::{Deserialize, Serialize};
use crate::widget::ParameterDef;

/// Discrete module classes a synthesizer hardware model may or may not support
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetroPivotItem {
    Voice,
    MultiPerformance,
    Arpeggiator,
    Effects,
    DrumKit,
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
            MetroPivotItem::Global => "global",
        }
    }
}

/// Explicit hardware feature flags determining what is shown in the UI
/// If a synth lacks a capability (e.g. no arpeggiator or no multi-mode),
/// it is completely hidden to keep the UI clean and authentic.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynthCapabilities {
    pub has_voice_edit: bool,
    pub has_multi_performance: bool,
    pub has_arpeggiator: bool,
    pub has_effects: bool,
    pub has_drum_kits: bool,
    pub has_global: bool,
}

impl Default for SynthCapabilities {
    fn default() -> Self {
        Self {
            has_voice_edit: true,
            has_multi_performance: false,
            has_arpeggiator: false,
            has_effects: false,
            has_drum_kits: false,
            has_global: true,
        }
    }
}

impl SynthCapabilities {
    /// Pure analog synth with no arp or multi (e.g. Minimoog, Pro-One)
    pub fn pure_analog() -> Self {
        Self {
            has_voice_edit: true,
            has_multi_performance: false,
            has_arpeggiator: false,
            has_effects: false,
            has_drum_kits: false,
            has_global: true,
        }
    }

    /// Analog poly with on-board effects only (e.g. Roland Juno-106)
    pub fn analog_with_effects() -> Self {
        Self {
            has_voice_edit: true,
            has_multi_performance: false,
            has_arpeggiator: false,
            has_effects: true,
            has_drum_kits: false,
            has_global: true,
        }
    }

    /// Synth with arpeggiator/sequencer (e.g. Roland Jupiter-8, Novation Bass Station, Subsequent 37)
    pub fn with_arpeggiator() -> Self {
        Self {
            has_voice_edit: true,
            has_multi_performance: false,
            has_arpeggiator: true,
            has_effects: true,
            has_drum_kits: false,
            has_global: true,
        }
    }

    /// Full-featured workstation with all subsystems (e.g. Korg Triton, Roland JV-1080, Yamaha Motif)
    pub fn full_workstation() -> Self {
        Self {
            has_voice_edit: true,
            has_multi_performance: true,
            has_arpeggiator: true,
            has_effects: true,
            has_drum_kits: true,
            has_global: true,
        }
    }

    /// Dedicated drum machine / rhythm composer (e.g. TR-808, TR-909, Casio RZ-1)
    pub fn drum_machine() -> Self {
        Self {
            has_voice_edit: false,
            has_multi_performance: false,
            has_arpeggiator: true, // Step Sequencer
            has_effects: false,
            has_drum_kits: true,
            has_global: true,
        }
    }

    /// Automatically resolves capabilities from the instrument model
    pub fn for_model(model: &str) -> Self {
        let mdl = model.to_lowercase();
        if mdl.contains("808") || mdl.contains("909") || mdl.contains("rz-1") || mdl.contains("drum") || mdl.contains("mpc") {
            Self::drum_machine()
        } else if mdl.contains("triton") || mdl.contains("motif") || mdl.contains("fantom") || mdl.contains("workstation") {
            Self::full_workstation()
        } else if mdl.contains("juno") {
            Self::analog_with_effects()
        } else if mdl.contains("sub 37") || mdl.contains("subsequent") || mdl.contains("prophet") || mdl.contains("jupiter") {
            Self::with_arpeggiator()
        } else {
            Self::pure_analog()
        }
    }

    /// Returns the active pivot items in canonical display order
    pub fn active_pivots(&self) -> Vec<MetroPivotItem> {
        let mut list = Vec::new();
        if self.has_voice_edit { list.push(MetroPivotItem::Voice); }
        if self.has_multi_performance { list.push(MetroPivotItem::MultiPerformance); }
        if self.has_arpeggiator { list.push(MetroPivotItem::Arpeggiator); }
        if self.has_effects { list.push(MetroPivotItem::Effects); }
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
            capabilities: SynthCapabilities::default(),
            active_pivot: MetroPivotItem::Voice,
            columns: Vec::new(),
            tiles: Vec::new(),
            app_bar_actions: vec![
                AppBarAction { id: "audition".into(), label: "audition".into(), icon_glyph: "▶".into() },
                AppBarAction { id: "save".into(), label: "save".into(), icon_glyph: "💾".into() },
                AppBarAction { id: "export".into(), label: "export .syx".into(), icon_glyph: "⤓".into() },
                AppBarAction { id: "compare".into(), label: "compare a/b".into(), icon_glyph: "⇄".into() },
            ],
        }
    }

    pub fn with_capabilities(mut self, caps: SynthCapabilities) -> Self {
        if !caps.has_voice_edit && caps.has_drum_kits {
            self.active_pivot = MetroPivotItem::DrumKit;
        } else if !caps.has_voice_edit && caps.has_arpeggiator {
            self.active_pivot = MetroPivotItem::Arpeggiator;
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
