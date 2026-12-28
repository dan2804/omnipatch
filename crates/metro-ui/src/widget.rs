use serde::{Deserialize, Serialize};

/// Type of visual Metro widget to display
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WidgetType {
    /// A horizontal range slider with filled accent track and value pill
    Slider {
        min: i64,
        max: i64,
        #[serde(default = "default_step")]
        step: i64,
        #[serde(default)]
        unit: Option<String>,
        #[serde(default)]
        bipolar: bool,
    },
    /// A Windows 8 WinRT-style flat toggle switch
    Toggle {
        #[serde(default = "default_on_label")]
        on_label: String,
        #[serde(default = "default_off_label")]
        off_label: String,
    },
    /// A horizontal segmented button group for discrete values
    SegmentGroup {
        options: Vec<String>,
    },
    /// Interactive ADSR / multi-stage envelope canvas with synced sliders
    Envelope {
        attack_id: String,
        decay_id: String,
        sustain_id: String,
        release_id: String,
        #[serde(default)]
        curve_type: String,
    },
    /// 16 or 32-step rhythmic gate / velocity sequencer for arpeggiators
    StepSequencer {
        steps: usize,
        #[serde(default = "default_tracks")]
        tracks: Vec<String>,
    },
    /// Large Segoe UI Light hero digit readout (e.g. 48px live meter)
    ValueTile {
        #[serde(default)]
        unit: Option<String>,
        #[serde(default)]
        caption: Option<String>,
    },
    /// Vertical channel fader strip with dB meter, pan, mute, and solo (for digital mixers)
    FaderStrip {
        channel_num: u8,
        min_db: i64,
        max_db: i64,
        pan_id: String,
        mute_id: String,
        solo_id: String,
        #[serde(default = "default_meter")]
        meter_level: u8,
    },
    /// Tactile guitar pedal stomp footswitch with bright LED status indicator
    Footswitch {
        #[serde(default = "default_led_color")]
        led_color: String,
        #[serde(default)]
        momentary: bool,
        #[serde(default)]
        caption: String,
    },
    /// Interactive 4-band Parametric EQ frequency response curve (for mixers & rack FX)
    ParametricEq {
        low_gain_id: String,
        low_mid_gain_id: String,
        high_mid_gain_id: String,
        high_gain_id: String,
    },
    /// Signal routing block diagram & topology selector (Series / Parallel / Dual-Stereo)
    RoutingMatrix {
        topologies: Vec<String>,
    },
    /// Interactive subtractive / digital filter frequency response curve (cutoff + resonance)
    FilterCurve {
        cutoff_id: String,
        resonance_id: String,
        #[serde(default = "default_filter_type")]
        filter_type: String,
        #[serde(default = "default_slope_db")]
        slope_db: u8,
    },
    /// Interactive FM carrier / modulator algorithm diagram (e.g. Yamaha DX7 32 algorithms / 6-Op)
    FmAlgorithm {
        algorithm_id: String,
        feedback_id: String,
        #[serde(default = "default_op_count")]
        operator_count: u8,
    },
    /// Interactive 9-bar vertical harmonic drawbar console (Hammond / B-3 / VK / Nord Electro)
    DrawbarBank {
        drawbar_ids: Vec<String>,
        drawbar_labels: Vec<String>,
        drawbar_colors: Vec<String>,
    },
    /// Interactive 2D XY vector / morph / Kaoss / trackball surface
    XyPad {
        x_id: String,
        y_id: String,
        x_label: String,
        y_label: String,
    },
}

fn default_step() -> i64 { 1 }
fn default_on_label() -> String { "ON".to_string() }
fn default_off_label() -> String { "OFF".to_string() }
fn default_tracks() -> Vec<String> { vec!["gate".to_string(), "velocity".to_string()] }
fn default_meter() -> u8 { 72 }
fn default_led_color() -> String { "#22c55e".to_string() }
fn default_filter_type() -> String { "LOWPASS".to_string() }
fn default_slope_db() -> u8 { 24 }
fn default_op_count() -> u8 { 6 }

/// Definition of an editable parameter in a Metro UI view
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    pub widget: WidgetType,
    #[serde(default)]
    pub default_value: serde_json::Value,
    /// Optional SysEx address, CC, or NRPN binding metadata
    #[serde(default)]
    pub midi_binding: Option<serde_json::Value>,
}

impl ParameterDef {
    pub fn new_slider(id: &str, name: &str, min: i64, max: i64, default: i64, unit: Option<&str>) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: None,
            widget: WidgetType::Slider {
                min,
                max,
                step: 1,
                unit: unit.map(|s| s.to_string()),
                bipolar: min < 0,
            },
            default_value: serde_json::json!(default),
            midi_binding: None,
        }
    }

    pub fn new_toggle(id: &str, name: &str, default: bool) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: None,
            widget: WidgetType::Toggle {
                on_label: "ON".to_string(),
                off_label: "OFF".to_string(),
            },
            default_value: serde_json::json!(default),
            midi_binding: None,
        }
    }

    pub fn new_segment(id: &str, name: &str, options: &[&str], default_idx: usize) -> Self {
        let opts: Vec<String> = options.iter().map(|s| s.to_string()).collect();
        let default_val = opts.get(default_idx).cloned().unwrap_or_default();
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: None,
            widget: WidgetType::SegmentGroup { options: opts },
            default_value: serde_json::json!(default_val),
            midi_binding: None,
        }
    }

    pub fn new_envelope(id: &str, name: &str, att: &str, dec: &str, sus: &str, rel: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: Some("ADSR TRANSIENT".to_string()),
            widget: WidgetType::Envelope {
                attack_id: att.to_string(),
                decay_id: dec.to_string(),
                sustain_id: sus.to_string(),
                release_id: rel.to_string(),
                curve_type: "analog_exponential".to_string(),
            },
            default_value: serde_json::json!({}),
            midi_binding: None,
        }
    }

    pub fn new_arpeggiator(id: &str, name: &str, steps: usize) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: Some("16-STEP VELOCITY / GATE".to_string()),
            widget: WidgetType::StepSequencer {
                steps,
                tracks: vec!["gate".to_string(), "velocity".to_string()],
            },
            default_value: serde_json::json!({
                "gates": vec![true; steps],
                "velocities": vec![100; steps]
            }),
            midi_binding: None,
        }
    }

    pub fn new_fader_strip(
        id: &str,
        channel_name: &str,
        channel_num: u8,
        default_db: i64,
        meter_level: u8,
    ) -> Self {
        Self {
            id: id.to_string(),
            name: channel_name.to_string(),
            subtitle: Some(format!("CH {:02}", channel_num)),
            widget: WidgetType::FaderStrip {
                channel_num,
                min_db: -60,
                max_db: 10,
                pan_id: format!("{}_pan", id),
                mute_id: format!("{}_mute", id),
                solo_id: format!("{}_solo", id),
                meter_level,
            },
            default_value: serde_json::json!(default_db),
            midi_binding: None,
        }
    }

    pub fn new_footswitch(id: &str, name: &str, led_color: &str, default_active: bool, caption: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: Some(caption.to_string()),
            widget: WidgetType::Footswitch {
                led_color: led_color.to_string(),
                momentary: false,
                caption: caption.to_string(),
            },
            default_value: serde_json::json!(default_active),
            midi_binding: None,
        }
    }

    pub fn new_parametric_eq(
        id: &str,
        name: &str,
        low_id: &str,
        low_mid_id: &str,
        high_mid_id: &str,
        high_id: &str,
    ) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: Some("4-BAND PARAMETRIC EQ".to_string()),
            widget: WidgetType::ParametricEq {
                low_gain_id: low_id.to_string(),
                low_mid_gain_id: low_mid_id.to_string(),
                high_mid_gain_id: high_mid_id.to_string(),
                high_gain_id: high_id.to_string(),
            },
            default_value: serde_json::json!({}),
            midi_binding: None,
        }
    }

    pub fn new_routing_matrix(id: &str, name: &str, topologies: &[&str], default_idx: usize) -> Self {
        let opts: Vec<String> = topologies.iter().map(|s| s.to_string()).collect();
        let default_val = opts.get(default_idx).cloned().unwrap_or_default();
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: Some("SIGNAL TOPOLOGY".to_string()),
            widget: WidgetType::RoutingMatrix { topologies: opts },
            default_value: serde_json::json!(default_val),
            midi_binding: None,
        }
    }

    pub fn new_filter_curve(
        id: &str,
        name: &str,
        cutoff_id: &str,
        resonance_id: &str,
        filter_type: &str,
        slope_db: u8,
    ) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: Some(format!("{filter_type} {slope_db} dB/OCT")),
            widget: WidgetType::FilterCurve {
                cutoff_id: cutoff_id.to_string(),
                resonance_id: resonance_id.to_string(),
                filter_type: filter_type.to_string(),
                slope_db,
            },
            default_value: serde_json::json!({}),
            midi_binding: None,
        }
    }

    pub fn new_fm_algorithm(
        id: &str,
        name: &str,
        algorithm_id: &str,
        feedback_id: &str,
        operator_count: u8,
    ) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: Some(format!("{operator_count}-OP FM ROUTING")),
            widget: WidgetType::FmAlgorithm {
                algorithm_id: algorithm_id.to_string(),
                feedback_id: feedback_id.to_string(),
                operator_count,
            },
            default_value: serde_json::json!(1),
            midi_binding: None,
        }
    }

    pub fn new_drawbar_bank(id: &str, name: &str, drawbar_ids: Vec<String>) -> Self {
        let labels = ["16'", "5⅓'", "8'", "4'", "2⅔'", "2'", "1⅗'", "1⅓'", "1'"];
        let colors = [
            "#8B5A2B", "#8B5A2B", "#F2F0E6", "#F2F0E6", "#2B2F36", "#F2F0E6", "#2B2F36",
            "#2B2F36", "#F2F0E6",
        ];
        let count = drawbar_ids.len().clamp(1, 9);
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: Some("HARMONIC DRAWBARS 0–8".to_string()),
            widget: WidgetType::DrawbarBank {
                drawbar_ids: drawbar_ids.into_iter().take(count).collect(),
                drawbar_labels: labels[..count].iter().map(|s| s.to_string()).collect(),
                drawbar_colors: colors[..count].iter().map(|s| s.to_string()).collect(),
            },
            default_value: serde_json::json!([8, 8, 8, 0, 0, 0, 0, 0, 0]),
            midi_binding: None,
        }
    }

    pub fn new_xy_pad(id: &str, name: &str, x_id: &str, y_id: &str, x_label: &str, y_label: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            subtitle: Some(format!("{x_label} × {y_label}")),
            widget: WidgetType::XyPad {
                x_id: x_id.to_string(),
                y_id: y_id.to_string(),
                x_label: x_label.to_string(),
                y_label: y_label.to_string(),
            },
            default_value: serde_json::json!([64, 64]),
            midi_binding: None,
        }
    }

    pub fn with_midi_cc(mut self, cc: u8) -> Self {
        self.midi_binding = Some(serde_json::json!({ "type": "cc", "cc": cc }));
        self
    }

    pub fn with_midi_nrpn(mut self, nrpn: u16) -> Self {
        self.midi_binding = Some(serde_json::json!({ "type": "nrpn", "nrpn": nrpn }));
        self
    }

    pub fn with_sysex_addr(mut self, addr: &str) -> Self {
        self.midi_binding = Some(serde_json::json!({ "type": "sysex", "addr": addr }));
        self
    }

    /// Formats a compact human-readable MIDI binding badge (e.g. `CC 74`, `NRPN 12`, `SYX 04 12`).
    pub fn midi_badge(&self) -> Option<String> {
        let b = self.midi_binding.as_ref()?;
        match b.get("type").and_then(|v| v.as_str()) {
            Some("cc") => b.get("cc").and_then(|v| v.as_u64()).map(|cc| format!("CC {cc}")),
            Some("nrpn") => b.get("nrpn").and_then(|v| v.as_u64()).map(|n| format!("NRPN {n}")),
            Some("sysex") => b.get("addr").and_then(|v| v.as_str()).map(|a| format!("SYX {a}")),
            _ => None,
        }
    }

    pub fn midi_cc(&self) -> Option<u8> {
        let b = self.midi_binding.as_ref()?;
        if b.get("type").and_then(|v| v.as_str()) == Some("cc") {
            b.get("cc").and_then(|v| v.as_u64()).map(|v| v as u8)
        } else {
            None
        }
    }

    pub fn midi_nrpn(&self) -> Option<u16> {
        let b = self.midi_binding.as_ref()?;
        if b.get("type").and_then(|v| v.as_str()) == Some("nrpn") {
            b.get("nrpn").and_then(|v| v.as_u64()).map(|v| v as u16)
        } else {
            None
        }
    }

    pub fn sysex_addr(&self) -> Option<&str> {
        let b = self.midi_binding.as_ref()?;
        if b.get("type").and_then(|v| v.as_str()) == Some("sysex") {
            b.get("addr").and_then(|v| v.as_str())
        } else {
            None
        }
    }
}
