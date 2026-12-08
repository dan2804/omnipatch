use std::collections::{BTreeMap, HashMap};
use omnipatch_profile::model::{DeviceProfile, ParameterDef as ProfileParam};

use crate::layout::{DeviceClass, MetroColumn, MetroHub, MetroPivotItem, SynthCapabilities};
use crate::registry::HardwareRegistry;
use crate::theme::{HardwarePaletteResolver, MetroTheme};
use crate::widget::ParameterDef;

impl MetroHub {
    /// Builds a complete, capability-driven `(MetroHub, MetroTheme)` automatically
    /// from any declarative `omnipatch_profile::DeviceProfile` (`profile.yaml`).
    ///
    /// - Resolves hardware class, glyph, real-life graphic, and colorway via `HardwareRegistry`.
    /// - Applies any custom `ui_theme` overrides declared directly inside `profile.yaml`.
    /// - Synthesizes purpose-built Metro columns (`FaderStrip` banks, 4-band `ParametricEq`
    ///   curves, `Footswitch` stomp controls, `RoutingMatrix`, `StepSequencer`, or paged
    ///   synth parameters) using the real MIDI CC maps and SysEx headers from the profile.
    pub fn from_profile(profile: &DeviceProfile) -> (MetroHub, MetroTheme) {
        let resolved =
            HardwareRegistry::resolve(&profile.manufacturer, &profile.name, &profile.category);
        let overrides = extract_ui_theme_overrides(profile);
        let theme = HardwarePaletteResolver::resolve_with_custom(
            &profile.manufacturer,
            &profile.name,
            overrides.as_ref(),
        );

        let caps = SynthCapabilities::for_device(&profile.category, &profile.name);
        let title = if profile
            .name
            .to_lowercase()
            .starts_with(&profile.manufacturer.to_lowercase())
        {
            profile.name.to_lowercase()
        } else {
            format!(
                "{} {}",
                profile.manufacturer.to_lowercase(),
                profile.name.to_lowercase()
            )
        };
        let subtitle = if profile.category.is_empty() {
            resolved.device_class.label().to_lowercase()
        } else {
            profile.category.to_lowercase()
        };

        let mut hub = MetroHub::new(&title, &subtitle, &profile.manufacturer.to_uppercase())
            .with_device_class(resolved.device_class)
            .with_capabilities(caps);
        hub.active_patch_name = default_patch_banner(profile, resolved.device_class);

        let sysex_footer = extract_sysex_footer(profile);
        let hw_footer = extract_hw_footer(profile, resolved.device_class);

        match resolved.device_class {
            DeviceClass::DigitalMixer => {
                build_mixer_columns(&mut hub, &theme, profile, &hw_footer, &sysex_footer);
            }
            DeviceClass::GuitarPedal => {
                build_pedal_columns(&mut hub, &theme, profile, &hw_footer, &sysex_footer);
            }
            DeviceClass::RackEffects => {
                build_rack_fx_columns(&mut hub, &theme, profile, &hw_footer, &sysex_footer);
            }
            DeviceClass::DrumMachine => {
                build_drum_columns(&mut hub, &theme, profile, &hw_footer, &sysex_footer);
            }
            DeviceClass::Synthesizer | DeviceClass::MidiUtility => {
                build_synth_columns(&mut hub, &theme, profile, &hw_footer, &sysex_footer);
            }
        }

        (hub, theme)
    }
}

fn extract_ui_theme_overrides(
    profile: &DeviceProfile,
) -> Option<HashMap<String, serde_json::Value>> {
    let raw = profile.ui_theme.as_ref()?;
    let mut out = HashMap::new();
    for (k, v) in raw {
        if let Ok(json_val) = serde_json::to_value(v) {
            out.insert(k.clone(), json_val);
        }
    }
    Some(out)
}

fn extract_sysex_footer(profile: &DeviceProfile) -> String {
    if let Some(sysex) = profile.sysex.as_ref() {
        if let Some(hdr) = sysex.get("header").and_then(|v| v.as_str()) {
            return format!("SYSEX {hdr}");
        }
    }
    if let Some(proto) = profile.control_protocol.as_deref() {
        return proto.to_uppercase().replace('_', " ");
    }
    "MIDI CC / SYSEX".to_string()
}

fn extract_hw_footer(profile: &DeviceProfile, class: DeviceClass) -> String {
    if let Some(hw) = profile.hardware.as_ref() {
        if let Some(inputs) = hw.get("inputs").and_then(|v| v.as_u64()) {
            let buses = hw.get("buses").and_then(|v| v.as_u64()).unwrap_or(0);
            if buses > 0 {
                return format!("{inputs} INPUTS · {buses} BUS");
            }
            return format!("{inputs} INPUTS");
        }
        if let Some(sr) = hw.get("sample_rate").and_then(|v| v.as_str()) {
            return sr.to_uppercase();
        }
    }
    if let Some(year) = profile.release_year {
        return format!("{} · {}", class.short_badge(), year);
    }
    class.short_badge().to_string()
}

fn default_patch_banner(profile: &DeviceProfile, class: DeviceClass) -> String {
    match class {
        DeviceClass::DigitalMixer => format!("SCENE 01 · {} MIX", profile.name.to_uppercase()),
        DeviceClass::GuitarPedal => format!("00A · {} PRESET", profile.name.to_uppercase()),
        DeviceClass::RackEffects => format!("001 · {} PROGRAM", profile.name.to_uppercase()),
        DeviceClass::DrumMachine => format!("PTN A1 · {} KIT", profile.name.to_uppercase()),
        _ => format!("INIT · {}", profile.name.to_uppercase()),
    }
}

fn convert_profile_param(p: &ProfileParam) -> ParameterDef {
    let min = p.range.as_ref().and_then(|r| r.first().copied()).unwrap_or(0);
    let max = p.range.as_ref().and_then(|r| r.get(1).copied()).unwrap_or(127);
    let default_val = p
        .default
        .as_ref()
        .and_then(|v| v.as_i64())
        .map(|v| v as i32)
        .unwrap_or_else(|| (min + max) / 2);

    // Enum / discrete options -> Metro SegmentGroup
    if let Some(opts_val) = p.options.as_ref() {
        if let Some(seq) = opts_val.as_sequence() {
            let labels: Vec<String> = seq
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect();
            if !labels.is_empty() {
                let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
                let mut def = ParameterDef::new_segment(
                    &p.id,
                    &p.name,
                    &refs,
                    default_val.clamp(0, (refs.len() - 1) as i32) as usize,
                );
                if let Some(cc) = p.cc {
                    def = def.with_midi_cc(cc);
                }
                return def;
            }
        }
    }

    // Boolean 0..1 range -> ToggleSwitch
    if min == 0 && max == 1 {
        let mut def = ParameterDef::new_toggle(&p.id, &p.name, default_val != 0);
        if let Some(cc) = p.cc {
            def = def.with_midi_cc(cc);
        }
        return def;
    }

    let unit_str = p.unit.as_deref().map(|u| {
        if u.starts_with(' ') || u == "%" || u == "°" {
            u.to_string()
        } else {
            format!(" {u}")
        }
    });
    let mut def = ParameterDef::new_slider(
        &p.id,
        &p.name,
        min as i64,
        max as i64,
        default_val.clamp(min, max) as i64,
        unit_str.as_deref(),
    );
    if let Some(cc) = p.cc {
        def = def.with_midi_cc(cc);
    }
    def
}

fn cc_map_fallback_params(profile: &DeviceProfile) -> Vec<ParameterDef> {
    let Some(map) = profile.midi.cc_map.as_ref() else {
        return Vec::new();
    };
    let sorted: BTreeMap<&String, &u8> = map.iter().collect();
    sorted
        .into_iter()
        .map(|(key, &cc)| {
            let label = key
                .split('_')
                .map(|w| {
                    let mut chars = w.chars();
                    match chars.next() {
                        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            ParameterDef::new_slider(key, &label, 0, 127, 64, None).with_midi_cc(cc)
        })
        .collect()
}

fn build_mixer_columns(
    hub: &mut MetroHub,
    theme: &MetroTheme,
    profile: &DeviceProfile,
    hw_footer: &str,
    sysex_footer: &str,
) {
    let mut fader_params: Vec<&ProfileParam> = Vec::new();
    let mut eq_dyn_params: Vec<&ProfileParam> = Vec::new();
    let mut aux_master_params: Vec<&ProfileParam> = Vec::new();

    for p in &profile.parameters {
        let id = p.id.to_lowercase();
        let page = p.page.as_deref().unwrap_or("").to_lowercase();
        if (id.contains("fader") && !id.contains("master") && !id.contains("main"))
            || (id.contains("_ch") && !id.contains("pan"))
        {
            fader_params.push(p);
        } else if page.contains("eq")
            || page.contains("dyn")
            || id.contains("eq")
            || id.contains("comp")
            || id.contains("gate")
            || id.contains("vcm")
            || id.contains("cosm")
            || id.contains("antares")
        {
            eq_dyn_params.push(p);
        } else {
            aux_master_params.push(p);
        }
    }

    // Column 1: Motorized Channel Strips
    let mut col1 = MetroColumn::new(
        "profile_faders",
        "channel strips",
        &theme.palette.col1,
        &theme.palette.col1_text,
    )
    .with_pivot(MetroPivotItem::MixerChannels)
    .with_width(690)
    .with_subtitle("MOTORIZED FADER BAY");

    if fader_params.is_empty() {
        for idx in 1u8..=7 {
            col1 = col1.add_param(
                ParameterDef::new_fader_strip(
                    &format!("ch{idx:02}"),
                    &format!("CH {idx:02}"),
                    idx,
                    -3,
                    78,
                )
                .with_midi_cc(idx),
            );
        }
        col1 = col1.add_param(
            ParameterDef::new_fader_strip("stereo_master", "MASTER", 8, 0, 92).with_midi_cc(7),
        );
    } else {
        for (idx, p) in fader_params.iter().take(7).enumerate() {
            let ch_num = (idx + 1) as u8;
            let short = format!("CH {ch_num:02}");
            let mut strip = ParameterDef::new_fader_strip(&p.id, &short, ch_num, -3, 82);
            if let Some(cc) = p.cc {
                strip = strip.with_midi_cc(cc);
            }
            col1 = col1.add_param(strip);
        }
        let master_cc = profile
            .parameters
            .iter()
            .find(|p| p.id.contains("master") || p.id.contains("main"))
            .and_then(|p| p.cc)
            .unwrap_or(7);
        col1 = col1.add_param(
            ParameterDef::new_fader_strip("master_strip", "MASTER", 8, 0, 94)
                .with_midi_cc(master_cc),
        );
    }
    col1 = col1.with_footer(hw_footer, sysex_footer);
    hub.add_column(col1);

    // Column 2: 4-Band Parametric EQ & Dynamics
    let mut col2 = MetroColumn::new(
        "profile_eq_dyn",
        "eq & dynamics",
        &theme.palette.col3,
        &theme.palette.col3_text,
    )
    .with_pivot(MetroPivotItem::EqDynamics)
    .with_width(360)
    .with_subtitle("SELECTED CHANNEL DSP");

    let eq_ids: Vec<&str> = eq_dyn_params
        .iter()
        .filter(|p| p.id.to_lowercase().contains("eq"))
        .map(|p| p.id.as_str())
        .collect();
    if eq_ids.len() >= 4 {
        col2 = col2.add_param(ParameterDef::new_parametric_eq(
            "profile_eq_curve",
            "4-Band Parametric EQ",
            eq_ids[0],
            eq_ids[1],
            eq_ids[2],
            eq_ids[3],
        ));
    }
    if eq_dyn_params.is_empty() {
        col2 = col2
            .add_param(ParameterDef::new_parametric_eq(
                "profile_eq_curve",
                "4-Band Parametric EQ",
                "eq_l",
                "eq_lm",
                "eq_hm",
                "eq_h",
            ))
            .add_param(ParameterDef::new_slider("eq_l", "Low (80 Hz)", -15, 15, 0, Some(" dB")))
            .add_param(ParameterDef::new_slider("eq_lm", "Low-Mid (350 Hz)", -15, 15, 0, Some(" dB")))
            .add_param(ParameterDef::new_slider("eq_hm", "High-Mid (2.8 kHz)", -15, 15, 0, Some(" dB")))
            .add_param(ParameterDef::new_slider("eq_h", "High (10 kHz)", -15, 15, 0, Some(" dB")));
    } else {
        for p in eq_dyn_params.iter().take(7) {
            col2 = col2.add_param(convert_profile_param(p));
        }
    }
    col2 = col2.with_footer("PARAMETRIC EQ & DYN", hw_footer);
    hub.add_column(col2);

    // Column 3: Aux Sends, Surround & Master
    let mut col3 = MetroColumn::new(
        "profile_aux_master",
        "aux & master bus",
        &theme.palette.col4,
        &theme.palette.col4_text,
    )
    .with_pivot(MetroPivotItem::AuxMaster)
    .with_width(340)
    .with_subtitle("ROUTING & MASTER");

    if aux_master_params.is_empty() {
        for p in cc_map_fallback_params(profile).into_iter().take(6) {
            col3 = col3.add_param(p);
        }
    } else {
        for p in aux_master_params.iter().take(7) {
            col3 = col3.add_param(convert_profile_param(p));
        }
    }
    col3 = col3.with_footer("SCENE AUTOMATION", sysex_footer);
    hub.add_column(col3);
}

fn build_pedal_columns(
    hub: &mut MetroHub,
    theme: &MetroTheme,
    profile: &DeviceProfile,
    hw_footer: &str,
    sysex_footer: &str,
) {
    let mut col1 = MetroColumn::new(
        "pedal_tone",
        "tone & engine",
        &theme.palette.col1,
        &theme.palette.col1_text,
    )
    .with_pivot(MetroPivotItem::PedalEngine)
    .with_subtitle("DSP ENGINE");

    let params: Vec<ParameterDef> = if !profile.parameters.is_empty() {
        profile.parameters.iter().map(convert_profile_param).collect()
    } else {
        cc_map_fallback_params(profile)
    };
    for p in params.into_iter().take(6) {
        col1 = col1.add_param(p);
    }
    col1 = col1.with_footer(hw_footer, sysex_footer);
    hub.add_column(col1);

    let col2 = MetroColumn::new(
        "pedal_stomp",
        "footswitches & exp",
        &theme.palette.col4,
        &theme.palette.col4_text,
    )
    .with_pivot(MetroPivotItem::FootswitchExp)
    .with_width(340)
    .with_subtitle("STOMP CONTROL")
    .add_param(
        ParameterDef::new_footswitch(
            "pedal_bypass",
            "Active / Bypass",
            "#22c55e",
            true,
            "MIDI BYPASS",
        )
        .with_midi_cc(102),
    )
    .add_param(
        ParameterDef::new_footswitch(
            "pedal_tap",
            "Tap Tempo / Hold",
            "#38bdf8",
            false,
            "MIDI TAP / HOLD",
        )
        .with_midi_cc(93),
    )
    .add_param(
        ParameterDef::new_slider("pedal_exp", "Expression Pedal", 0, 127, 64, Some("%"))
            .with_midi_cc(100),
    )
    .with_footer("STOMPBOX MIDI", sysex_footer);
    hub.add_column(col2);
}

fn build_rack_fx_columns(
    hub: &mut MetroHub,
    theme: &MetroTheme,
    profile: &DeviceProfile,
    hw_footer: &str,
    sysex_footer: &str,
) {
    let col1 = MetroColumn::new(
        "fx_routing",
        "signal routing",
        &theme.palette.col1,
        &theme.palette.col1_text,
    )
    .with_pivot(MetroPivotItem::SignalRouting)
    .with_width(360)
    .with_subtitle("STUDIO RACK I/O")
    .add_param(ParameterDef::new_routing_matrix(
        "fx_topo",
        "DSP Signal Topology",
        &["SERIES A→B", "PARALLEL A‖B", "DUAL STEREO", "FEEDBACK"],
        0,
    ))
    .add_param(ParameterDef::new_slider("fx_wet_dry", "Global Wet / Dry", 0, 100, 50, Some("%")))
    .with_footer(hw_footer, sysex_footer);
    hub.add_column(col1);

    let mut col2 = MetroColumn::new(
        "fx_params",
        "effects engine",
        &theme.palette.col3,
        &theme.palette.col3_text,
    )
    .with_pivot(MetroPivotItem::Effects)
    .with_subtitle("ALGORITHM PARAMS");

    let params: Vec<ParameterDef> = if !profile.parameters.is_empty() {
        profile.parameters.iter().map(convert_profile_param).collect()
    } else {
        cc_map_fallback_params(profile)
    };
    for p in params.into_iter().take(6) {
        col2 = col2.add_param(p);
    }
    col2 = col2.with_footer("RACK DSP", sysex_footer);
    hub.add_column(col2);
}

fn build_drum_columns(
    hub: &mut MetroHub,
    theme: &MetroTheme,
    profile: &DeviceProfile,
    hw_footer: &str,
    sysex_footer: &str,
) {
    let col1 = MetroColumn::new(
        "drum_seq",
        "16-step sequencer",
        &theme.palette.col1,
        &theme.palette.col1_text,
    )
    .with_pivot(MetroPivotItem::Arpeggiator)
    .with_width(360)
    .with_subtitle("PATTERN MATRIX")
    .add_param(ParameterDef::new_arpeggiator("drum_steps", "16-Step Rhythm Grid", 16))
    .with_footer(hw_footer, sysex_footer);
    hub.add_column(col1);

    let mut col2 = MetroColumn::new(
        "drum_kit",
        "drum voice mix",
        &theme.palette.col2,
        &theme.palette.col2_text,
    )
    .with_pivot(MetroPivotItem::DrumKit)
    .with_subtitle("KIT VOICES");

    let params: Vec<ParameterDef> = if !profile.parameters.is_empty() {
        profile.parameters.iter().map(convert_profile_param).collect()
    } else {
        cc_map_fallback_params(profile)
    };
    for p in params.into_iter().take(6) {
        col2 = col2.add_param(p);
    }
    col2 = col2.with_footer("RHYTHM COMPOSER", sysex_footer);
    hub.add_column(col2);
}

fn build_synth_columns(
    hub: &mut MetroHub,
    theme: &MetroTheme,
    profile: &DeviceProfile,
    hw_footer: &str,
    sysex_footer: &str,
) {
    let palette_slots = [
        (&theme.palette.col1, &theme.palette.col1_text),
        (&theme.palette.col2, &theme.palette.col2_text),
        (&theme.palette.col3, &theme.palette.col3_text),
        (&theme.palette.col4, &theme.palette.col4_text),
        (&theme.palette.col5, &theme.palette.col5_text),
    ];

    let mut grouped: BTreeMap<String, Vec<ParameterDef>> = BTreeMap::new();
    if !profile.parameters.is_empty() {
        for p in &profile.parameters {
            let page = p
                .page
                .clone()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Voice Edit".to_string());
            grouped.entry(page).or_default().push(convert_profile_param(p));
        }
    } else {
        let cc_params = cc_map_fallback_params(profile);
        if !cc_params.is_empty() {
            grouped.insert("MIDI Controls".to_string(), cc_params);
        }
    }

    if grouped.is_empty() {
        let col = MetroColumn::new(
            "synth_voice",
            "voice parameters",
            &theme.palette.col1,
            &theme.palette.col1_text,
        )
        .with_pivot(MetroPivotItem::Voice)
        .add_param(ParameterDef::new_slider("cutoff", "Filter Cutoff", 0, 127, 84, None).with_midi_cc(74))
        .add_param(ParameterDef::new_slider("resonance", "Resonance", 0, 127, 36, None).with_midi_cc(71))
        .add_param(ParameterDef::new_slider("level", "Master Volume", 0, 127, 100, None).with_midi_cc(7))
        .with_footer(hw_footer, sysex_footer);
        hub.add_column(col);
        return;
    }

    for (idx, (page_name, params)) in grouped.into_iter().take(5).enumerate() {
        let (bg, fg) = palette_slots[idx % palette_slots.len()];
        let pivot = if page_name.to_lowercase().contains("fx")
            || page_name.to_lowercase().contains("effect")
        {
            MetroPivotItem::Effects
        } else if hub.device_class == DeviceClass::MidiUtility {
            MetroPivotItem::SignalRouting
        } else {
            MetroPivotItem::Voice
        };
        let mut col = MetroColumn::new(
            &format!("page_{idx}"),
            &page_name.to_lowercase(),
            bg,
            fg,
        )
        .with_pivot(pivot)
        .with_subtitle(&profile.name.to_uppercase());
        for p in params.into_iter().take(8) {
            col = col.add_param(p);
        }
        col = col.with_footer(hw_footer, sysex_footer);
        hub.add_column(col);
    }
}
