use std::collections::{BTreeMap, HashMap};
use omnipatch_profile::model::{DeviceProfile, ParameterDef as ProfileParam};

use crate::layout::{DeviceClass, MetroColumn, MetroHub, MetroPivotItem, SynthCapabilities};
use crate::registry::HardwareRegistry;
use crate::theme::{HardwarePaletteResolver, MetroTheme};
use crate::widget::ParameterDef;

impl MetroHub {
    /// Builds a complete, architecture-aware `(MetroHub, MetroTheme)` automatically
    /// from any declarative `omnipatch_profile::DeviceProfile` (`profile.yaml`).
    ///
    /// - Resolves hardware class, colorway, and custom photo-verified SVG icon identity.
    /// - Parses both `min`/`max` and `range: [min, max]` formats, enum string defaults,
    ///   MIDI CCs, NRPNs, SysEx addresses, hardware specs, banks, and factory presets.
    /// - Automatically groups parameters by hardware subsystem and attaches interactive
    ///   Metro visual widgets (`FilterCurve`, `Envelope`, `FmAlgorithm`, `DrawbarBank`,
    ///   `XyPad`, `FaderStrip`, `ParametricEq`, `Footswitch`, `RoutingMatrix`, `StepSequencer`).
    pub fn from_profile(profile: &DeviceProfile) -> (MetroHub, MetroTheme) {
        let resolved =
            HardwareRegistry::resolve(&profile.manufacturer, &profile.name, &profile.category);
        let overrides = extract_ui_theme_overrides(profile);
        let theme = HardwarePaletteResolver::resolve_with_custom(
            &profile.manufacturer,
            &profile.name,
            overrides.as_ref(),
        );

        let mut caps = SynthCapabilities::for_device(&profile.category, &profile.name);
        let mfg_short = profile
            .manufacturer
            .split_whitespace()
            .next()
            .unwrap_or(&profile.manufacturer)
            .to_lowercase();
        let name_low = profile.name.to_lowercase();
        let title = if name_low.starts_with(&mfg_short) || name_low.starts_with(&profile.manufacturer.to_lowercase()) {
            name_low
        } else {
            format!("{} {}", mfg_short, name_low)
        };
        let subtitle = if profile.category.is_empty() {
            resolved.device_class.label().to_lowercase()
        } else {
            profile.category.to_lowercase()
        };

        let sysex_footer = extract_sysex_footer(profile);
        let hw_footer = extract_hw_footer(profile, resolved.device_class);
        let specs = extract_hardware_specs(profile, resolved.device_class);
        let patch_banks = extract_patch_banks(profile);
        let preset_names = extract_preset_names(profile);

        let mut hub = MetroHub::new(&title, &subtitle, &profile.manufacturer.to_uppercase())
            .with_device_identity(&profile.manufacturer, &profile.name)
            .with_device_class(resolved.device_class)
            .with_hardware_specs(specs)
            .with_patch_banks(patch_banks)
            .with_preset_names(preset_names.clone())
            .with_sysex_summary(&sysex_footer)
            .with_capabilities(caps.clone());

        hub.active_patch_name = preset_names
            .first()
            .cloned()
            .unwrap_or_else(|| default_patch_banner(profile, resolved.device_class));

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

        // Ensure every column's pivot is enabled in capabilities so nothing is ever hidden
        for col in &hub.columns {
            if let Some(pivot) = col.pivot_class {
                match pivot {
                    MetroPivotItem::Voice => caps.has_voice_edit = true,
                    MetroPivotItem::MultiPerformance => caps.has_multi_performance = true,
                    MetroPivotItem::Arpeggiator => caps.has_arpeggiator = true,
                    MetroPivotItem::Effects => caps.has_effects = true,
                    MetroPivotItem::DrumKit => caps.has_drum_kits = true,
                    MetroPivotItem::PedalEngine => caps.has_pedal_engine = true,
                    MetroPivotItem::FootswitchExp => caps.has_footswitch_exp = true,
                    MetroPivotItem::SignalRouting => caps.has_signal_routing = true,
                    MetroPivotItem::MixerChannels => caps.has_mixer_channels = true,
                    MetroPivotItem::EqDynamics => caps.has_eq_dynamics = true,
                    MetroPivotItem::AuxMaster => caps.has_aux_master = true,
                    MetroPivotItem::Global => caps.has_global = true,
                }
            }
        }
        // Always provide a real System / MIDI Global column for every editor
        add_global_midi_column(&mut hub, &theme, profile, &hw_footer, &sysex_footer);
        hub.capabilities = caps;
        if let Some(first_pivot) = hub.capabilities.active_pivots().first().copied() {
            hub.active_pivot = first_pivot;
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
    if let Some(specs) = profile.midi_specs.as_ref() {
        let mfg_id = specs
            .get("sysex_id")
            .or_else(|| specs.get("manufacturer_id"))
            .and_then(|v| v.as_str());
        let mdl_id = specs
            .get("model_id")
            .or_else(|| specs.get("format_id"))
            .and_then(|v| v.as_str());
        if let (Some(m), Some(id)) = (mfg_id, mdl_id) {
            return format!("SYSEX {m} / {id}");
        }
        if let Some(m) = mfg_id {
            return format!("SYSEX MFG {m}");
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
    if let Some(va) = profile.voice_architecture.as_ref() {
        if let Some(voices) = va.get("voices").and_then(|v| v.as_u64()) {
            if let Some(ops) = va.get("operators").and_then(|v| v.as_u64()) {
                return format!("{voices} VOICES · {ops}-OP FM");
            }
            return format!("{voices} VOICES");
        }
    }
    if let Some(year) = profile.release_year {
        return format!("{} · {}", class.short_badge(), year);
    }
    class.short_badge().to_string()
}

fn extract_hardware_specs(profile: &DeviceProfile, class: DeviceClass) -> Vec<String> {
    let mut specs = Vec::new();
    specs.push(class.short_badge().to_string());
    if let Some(year) = profile.release_year {
        specs.push(year.to_string());
    }
    if let Some(va) = profile.voice_architecture.as_ref() {
        if let Some(v) = va.get("voices").and_then(|v| v.as_u64()) {
            specs.push(format!("{v} VOICES"));
        }
        if let Some(ops) = va.get("operators").and_then(|v| v.as_u64()) {
            specs.push(format!("{ops}-OP FM"));
        }
        if let Some(algs) = va.get("algorithms").and_then(|v| v.as_u64()) {
            specs.push(format!("{algs} ALGORITHMS"));
        }
    }
    if let Some(hw) = profile.hardware.as_ref() {
        if let Some(inputs) = hw.get("inputs").and_then(|v| v.as_u64()) {
            specs.push(format!("{inputs} CH"));
        }
        if let Some(sr) = hw.get("sample_rate").and_then(|v| v.as_str()) {
            specs.push(sr.to_uppercase());
        }
    }
    if !profile.parameters.is_empty() {
        specs.push(format!("{} PARAMS", profile.parameters.len()));
    } else if let Some(cc) = profile.midi.cc_map.as_ref() {
        if !cc.is_empty() {
            specs.push(format!("{} CC MAPS", cc.len()));
        }
    }
    specs
}

fn extract_patch_banks(profile: &DeviceProfile) -> Vec<String> {
    if !profile.banks.is_empty() {
        return profile.banks.iter().map(|b| b.display_label()).collect();
    }
    if let Some(fp) = profile.factory_presets.as_ref() {
        let mut names: Vec<String> = fp.keys().cloned().collect();
        names.sort();
        if !names.is_empty() {
            return names;
        }
    }
    vec!["User Bank A (128)".to_string()]
}

fn extract_preset_names(profile: &DeviceProfile) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(fp) = profile.factory_presets.as_ref() {
        let mut keys: Vec<&String> = fp.keys().collect();
        keys.sort();
        for k in keys {
            if let Some(entries) = fp.get(k) {
                for (idx, e) in entries.iter().take(32).enumerate() {
                    out.push(format!("{k} {:02} · {}", idx + 1, e.display_name()));
                }
            }
        }
    }
    if out.is_empty() {
        out.push(default_patch_banner(
            profile,
            HardwareRegistry::resolve(&profile.manufacturer, &profile.name, &profile.category)
                .device_class,
        ));
    }
    out
}

fn default_patch_banner(profile: &DeviceProfile, class: DeviceClass) -> String {
    match class {
        DeviceClass::DigitalMixer => format!("SCENE 01 · {} MIX", profile.name.to_uppercase()),
        DeviceClass::GuitarPedal => format!("00A · {} PRESET", profile.name.to_uppercase()),
        DeviceClass::RackEffects => format!("001 · {} PROGRAM", profile.name.to_uppercase()),
        DeviceClass::DrumMachine => format!("PTN A1 · {} KIT", profile.name.to_uppercase()),
        _ => format!("A-01 · {} INIT", profile.name.to_uppercase()),
    }
}

fn apply_midi_binding(mut def: ParameterDef, p: &ProfileParam) -> ParameterDef {
    if let Some(cc) = p.cc {
        def = def.with_midi_cc(cc);
    } else if let Some(nrpn) = p.nrpn {
        def = def.with_midi_nrpn(nrpn);
    } else if let Some(addr) = p.sysex_addr.as_deref() {
        def = def.with_sysex_addr(addr);
    }
    def
}

fn convert_profile_param(p: &ProfileParam) -> ParameterDef {
    let min = p.effective_min();
    let max = p.effective_max();
    let labels = p.option_labels();

    // Explicit YAML `type: boolean` / `bool` -> crisp WinRT ToggleSwitch
    if p.param_type
        .as_deref()
        .is_some_and(|t| t.eq_ignore_ascii_case("boolean") || t.eq_ignore_ascii_case("bool"))
    {
        let is_on = p
            .default
            .as_ref()
            .and_then(|v| v.as_bool())
            .or_else(|| p.default_i32().map(|v| v != 0))
            .unwrap_or(false);
        return apply_midi_binding(ParameterDef::new_toggle(&p.id, &p.name, is_on), p);
    }

    // 2-option Off/On enums -> crisp WinRT ToggleSwitch
    if labels.len() == 2
        && labels[0].eq_ignore_ascii_case("off")
        && labels[1].eq_ignore_ascii_case("on")
    {
        let is_on = p
            .default_str()
            .map(|s| s.eq_ignore_ascii_case("on"))
            .or_else(|| p.default_i32().map(|v| v != 0))
            .unwrap_or(false);
        return apply_midi_binding(ParameterDef::new_toggle(&p.id, &p.name, is_on), p);
    }

    // Enum / discrete options -> Metro SegmentGroup
    if !labels.is_empty() {
        let default_idx = p
            .default_str()
            .and_then(|ds| labels.iter().position(|l| l.eq_ignore_ascii_case(ds)))
            .or_else(|| {
                p.default_i32()
                    .map(|v| v.clamp(0, (labels.len() - 1) as i32) as usize)
            })
            .unwrap_or(0);
        let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
        return apply_midi_binding(
            ParameterDef::new_segment(&p.id, &p.name, &refs, default_idx),
            p,
        );
    }

    // Boolean 0..1 range -> ToggleSwitch
    if min == 0 && max == 1 {
        let is_on = p.default_i32().unwrap_or(0) != 0;
        return apply_midi_binding(ParameterDef::new_toggle(&p.id, &p.name, is_on), p);
    }

    let default_val = p
        .default_i32()
        .unwrap_or_else(|| (min + max) / 2)
        .clamp(min, max);

    let unit_str = p.unit.as_deref().map(|u| {
        if u.starts_with(' ') || u == "%" || u == "°" {
            u.to_string()
        } else {
            format!(" {u}")
        }
    });

    let def = ParameterDef::new_slider(
        &p.id,
        &p.name,
        min as i64,
        max as i64,
        default_val as i64,
        unit_str.as_deref(),
    );
    apply_midi_binding(def, p)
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

fn add_global_midi_column(
    hub: &mut MetroHub,
    theme: &MetroTheme,
    profile: &DeviceProfile,
    hw_footer: &str,
    sysex_footer: &str,
) {
    let ch = profile.midi.channel.unwrap_or(1) as i64;
    let dev_id = profile.default_device_id() as i64;
    let pacing = profile
        .midi_specs
        .as_ref()
        .and_then(|s| s.get("pacing_delay_ms"))
        .and_then(|v| v.as_i64())
        .unwrap_or(30);

    let col = MetroColumn::new(
        "global_midi",
        "midi & sysex setup",
        &theme.palette.col5,
        &theme.palette.col5_text,
    )
    .with_pivot(MetroPivotItem::Global)
    .with_width(360)
    .with_subtitle("HARDWARE LINK")
    .add_param(ParameterDef::new_slider("midi_rx_ch", "MIDI Receive Channel", 1, 16, ch, None))
    .add_param(ParameterDef::new_slider("midi_tx_ch", "MIDI Transmit Channel", 1, 16, ch, None))
    .add_param(ParameterDef::new_slider("sysex_dev_id", "SysEx Device ID", 0, 127, dev_id, None))
    .add_param(ParameterDef::new_slider("sysex_pacing", "SysEx Pacing Delay", 0, 150, pacing, Some(" ms")))
    .add_param(ParameterDef::new_toggle("midi_local_ctrl", "Local Keyboard Control", true).with_midi_cc(122))
    .add_param(ParameterDef::new_toggle("midi_sysex_echo", "Live Parameter Transmit", true))
    .with_footer(hw_footer, sysex_footer);
    hub.add_column(col);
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
    .with_width(370)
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
        for p in eq_dyn_params.iter().take(9) {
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
    .with_width(350)
    .with_subtitle("ROUTING & MASTER");

    if aux_master_params.is_empty() {
        for p in cc_map_fallback_params(profile).into_iter().take(8) {
            col3 = col3.add_param(p);
        }
    } else {
        for p in aux_master_params.iter().take(9) {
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
    let lower_name = profile.name.to_lowercase();
    let is_dual_engine = lower_name.contains("vg-")
        || lower_name.contains("vb-")
        || lower_name.contains("sy-1000")
        || lower_name.contains("gt-1000")
        || lower_name.contains("helix")
        || lower_name.contains("h90")
        || lower_name.contains("ventris")
        || lower_name.contains("mood");

    let all_params: Vec<ParameterDef> = if !profile.parameters.is_empty() {
        profile.parameters.iter().map(convert_profile_param).collect()
    } else {
        let cc = cc_map_fallback_params(profile);
        if !cc.is_empty() {
            cc
        } else {
            vec![
                ParameterDef::new_slider("mix", "Wet / Dry Mix", 0, 127, 64, Some("%")).with_midi_cc(15),
                ParameterDef::new_slider("decay", "Time / Decay", 0, 127, 72, None).with_midi_cc(17),
                ParameterDef::new_slider("tone", "Tone / Filter", 0, 127, 68, None).with_midi_cc(3),
                ParameterDef::new_slider("mod_depth", "Modulation Depth", 0, 127, 44, None).with_midi_cc(14),
            ]
        }
    };

    // Split tone parameters cleanly across 1 or 2 PedalEngine columns (zero dropped params!)
    let chunk_size = if all_params.len() > 6 { all_params.len().div_ceil(2) } else { all_params.len() };
    let palette_slots = [
        (&theme.palette.col1, &theme.palette.col1_text),
        (&theme.palette.col2, &theme.palette.col2_text),
        (&theme.palette.col3, &theme.palette.col3_text),
    ];

    if is_dual_engine {
        let routing_col = MetroColumn::new(
            "pedal_routing",
            "signal chain",
            &theme.palette.col3,
            &theme.palette.col3_text,
        )
        .with_pivot(MetroPivotItem::PedalEngine)
        .with_width(350)
        .with_subtitle("DUAL DSP PATH")
        .add_param(ParameterDef::new_routing_matrix(
            "pedal_topo",
            "Engine A/B Signal Topology",
            &["SERIES A→B", "PARALLEL A‖B", "SPLIT STEREO", "A/B MORPH"],
            1,
        ))
        .with_footer(hw_footer, sysex_footer);
        hub.add_column(routing_col);
    }

    for (idx, chunk) in all_params.chunks(chunk_size.max(1)).enumerate() {
        let (bg, fg) = palette_slots[idx % palette_slots.len()];
        let col_title = if idx == 0 {
            if is_dual_engine { "cosm / engine a" } else { "tone & engine" }
        } else if is_dual_engine {
            "amp, mod & fx"
        } else {
            "shaping & mod"
        };
        let mut col = MetroColumn::new(&format!("pedal_tone_{idx}"), col_title, bg, fg)
            .with_pivot(MetroPivotItem::PedalEngine)
            .with_width(350)
            .with_subtitle(if idx == 0 { "DSP ENGINE" } else { "EXTENDED PARAMS" });
        for p in chunk {
            col = col.add_param(p.clone());
        }
        col = col.with_footer(hw_footer, sysex_footer);
        hub.add_column(col);
    }

    let col_stomp = MetroColumn::new(
        "pedal_stomp",
        "footswitches & exp",
        &theme.palette.col4,
        &theme.palette.col4_text,
    )
    .with_pivot(MetroPivotItem::FootswitchExp)
    .with_width(350)
    .with_subtitle("STOMP CONTROL")
    .add_param(
        ParameterDef::new_footswitch(
            "pedal_bypass",
            "Active / Bypass",
            "#22c55e",
            true,
            "CC #102 · BYPASS",
        )
        .with_midi_cc(102),
    )
    .add_param(
        ParameterDef::new_footswitch(
            "pedal_tap",
            "Tap Tempo / Freeze",
            "#38bdf8",
            false,
            "CC #93 · TAP / HOLD",
        )
        .with_midi_cc(93),
    )
    .add_param(
        ParameterDef::new_slider("pedal_exp", "Expression Pedal", 0, 127, 64, Some("%"))
            .with_midi_cc(11),
    )
    .with_footer("STOMPBOX MIDI", sysex_footer);
    hub.add_column(col_stomp);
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
    .add_param(ParameterDef::new_slider("fx_wet_dry", "Global Wet / Dry", 0, 100, 50, Some("%")).with_midi_cc(91))
    .with_footer(hw_footer, sysex_footer);
    hub.add_column(col1);

    let params: Vec<ParameterDef> = if !profile.parameters.is_empty() {
        profile.parameters.iter().map(convert_profile_param).collect()
    } else {
        let cc = cc_map_fallback_params(profile);
        if !cc.is_empty() {
            cc
        } else {
            vec![
                ParameterDef::new_slider("decay", "Reverb / Delay Time", 0, 127, 74, None).with_midi_cc(17),
                ParameterDef::new_slider("predelay", "Pre-Delay", 0, 127, 28, Some(" ms")).with_midi_cc(18),
                ParameterDef::new_slider("feedback", "Feedback / Regeneration", 0, 127, 48, Some("%")).with_midi_cc(19),
                ParameterDef::new_slider("damping", "High-Frequency Damping", 0, 127, 62, None).with_midi_cc(74),
            ]
        }
    };

    let mut col2 = MetroColumn::new(
        "fx_params",
        "effects engine",
        &theme.palette.col3,
        &theme.palette.col3_text,
    )
    .with_pivot(MetroPivotItem::Effects)
    .with_width(360)
    .with_subtitle("ALGORITHM PARAMS");
    for p in params {
        col2 = col2.add_param(p);
    }
    col2 = col2.with_footer("RACK DSP", sysex_footer);
    hub.add_column(col2);

    let col_eq = MetroColumn::new(
        "fx_eq",
        "output eq",
        &theme.palette.col2,
        &theme.palette.col2_text,
    )
    .with_pivot(MetroPivotItem::EqDynamics)
    .with_width(360)
    .with_subtitle("4-BAND CONTOUR")
    .add_param(ParameterDef::new_parametric_eq("fx_eq_curve", "Output EQ Response", "fx_eq_l", "fx_eq_lm", "fx_eq_hm", "fx_eq_h"))
    .add_param(ParameterDef::new_slider("fx_eq_l", "Low Shelf", -12, 12, 0, Some(" dB")))
    .add_param(ParameterDef::new_slider("fx_eq_lm", "Low-Mid", -12, 12, 0, Some(" dB")))
    .add_param(ParameterDef::new_slider("fx_eq_hm", "High-Mid", -12, 12, 0, Some(" dB")))
    .add_param(ParameterDef::new_slider("fx_eq_h", "High Shelf", -12, 12, 0, Some(" dB")))
    .with_footer("TONE SHAPING", hw_footer);
    hub.add_column(col_eq);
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
    .with_width(380)
    .with_subtitle("PATTERN MATRIX")
    .add_param(ParameterDef::new_arpeggiator("drum_steps", "16-Step Rhythm Grid", 16))
    .add_param(ParameterDef::new_slider("drum_swing", "Swing / Shuffle", 50, 75, 50, Some("%")))
    .add_param(ParameterDef::new_slider("drum_accent", "Global Accent Level", 0, 127, 96, None))
    .with_footer(hw_footer, sysex_footer);
    hub.add_column(col1);

    let params: Vec<ParameterDef> = if !profile.parameters.is_empty() {
        profile.parameters.iter().map(convert_profile_param).collect()
    } else {
        let cc = cc_map_fallback_params(profile);
        if !cc.is_empty() {
            cc
        } else {
            vec![
                ParameterDef::new_slider("bd_level", "Bass Drum Level", 0, 127, 110, None),
                ParameterDef::new_slider("bd_decay", "Bass Drum Decay", 0, 127, 72, None),
                ParameterDef::new_slider("sd_level", "Snare Drum Level", 0, 127, 98, None),
                ParameterDef::new_slider("sd_snappy", "Snare Tone / Snappy", 0, 127, 68, None),
                ParameterDef::new_slider("ch_level", "Closed Hi-Hat Level", 0, 127, 82, None),
                ParameterDef::new_slider("oh_decay", "Open Hi-Hat Decay", 0, 127, 64, None),
            ]
        }
    };

    let mut col2 = MetroColumn::new(
        "drum_kit",
        "drum voice mix",
        &theme.palette.col2,
        &theme.palette.col2_text,
    )
    .with_pivot(MetroPivotItem::DrumKit)
    .with_width(360)
    .with_subtitle("KIT VOICES");
    for p in params {
        col2 = col2.add_param(p);
    }
    col2 = col2.with_footer("RHYTHM COMPOSER", sysex_footer);
    hub.add_column(col2);
}

/// Classifies an unpaged synth parameter into a musical hardware subsystem bucket
/// so even flat `profile.yaml` lists produce authentic multi-column Metro editors.
fn classify_synth_bucket(p: &ProfileParam, is_fm: bool) -> (usize, &'static str, MetroPivotItem) {
    let id = p.id.to_lowercase();
    let name = p.name.to_lowercase();

    if is_fm {
        if id.contains("algorithm") || id.contains("feedback") || id.contains("transpose") {
            return (0, "fm algorithm & global", MetroPivotItem::Voice);
        }
        if id.starts_with("op1_") || id.starts_with("op2_") || id.starts_with("op3_") {
            return (1, "operators 1–3", MetroPivotItem::Voice);
        }
        if id.starts_with("op4_") || id.starts_with("op5_") || id.starts_with("op6_") {
            return (2, "operators 4–6", MetroPivotItem::Voice);
        }
        if id.contains("lfo") || id.contains("pitch_eg") || id.contains("mod") {
            return (3, "lfo & pitch eg", MetroPivotItem::Voice);
        }
    }

    if id.contains("effect")
        || id.contains("chorus")
        || id.contains("reverb")
        || id.contains("delay")
        || id.contains("fx")
        || id.contains("flanger")
        || id.contains("phaser")
        || id.contains("drive")
        || id.contains("dist")
        || id.contains("rotary")
        || id.contains("leslie")
    {
        return (5, "effects & chorus", MetroPivotItem::Effects);
    }
    if id.contains("arp") || id.contains("seq") || id.contains("step") {
        return (6, "arpeggiator & seq", MetroPivotItem::Arpeggiator);
    }
    if id.contains("dco")
        || id.contains("vco")
        || id.contains("osc")
        || id.contains("sub")
        || id.contains("noise")
        || id.contains("wave")
        || id.contains("pwm")
        || id.contains("detune")
        || id.contains("pitch")
        || id.contains("partial")
        || id.contains("tone")
        || id.contains("drawbar")
    {
        return (0, "oscillators & source", MetroPivotItem::Voice);
    }
    if id.contains("vcf")
        || id.contains("vdf")
        || id.contains("tvf")
        || id.contains("hpf")
        || id.contains("lpf")
        || id.contains("filter")
        || id.contains("cutoff")
        || id.contains("res")
        || id.contains("dcw")
        || name.contains("filter")
    {
        return (1, "filter & resonance", MetroPivotItem::Voice);
    }
    if id.contains("env")
        || id.contains("adsr")
        || id.contains("attack")
        || id.contains("decay")
        || id.contains("sustain")
        || id.contains("release")
        || id.contains("vca")
        || id.contains("vda")
        || id.contains("tva")
        || id.contains("eg_")
        || id.contains("dca")
    {
        return (2, "envelopes & amp", MetroPivotItem::Voice);
    }
    if id.contains("lfo") || id.contains("mod") || id.contains("vib") || id.contains("portamento") || id.contains("glide") {
        return (3, "lfo & modulation", MetroPivotItem::Voice);
    }
    (4, "voice & performance", MetroPivotItem::Voice)
}

fn find_adsr_ids(params: &[ParameterDef]) -> Option<(String, String, String, String)> {
    let att = params.iter().find(|p| p.id.to_lowercase().contains("attack"))?.id.clone();
    let dec = params.iter().find(|p| p.id.to_lowercase().contains("decay"))?.id.clone();
    let rel = params.iter().find(|p| p.id.to_lowercase().contains("release"))?.id.clone();
    let sus = params
        .iter()
        .find(|p| p.id.to_lowercase().contains("sustain"))
        .map(|p| p.id.clone())
        .unwrap_or_else(|| dec.clone());
    Some((att, dec, sus, rel))
}

fn find_filter_ids(params: &[ParameterDef]) -> Option<(String, String)> {
    let cutoff = params
        .iter()
        .find(|p| {
            let id = p.id.to_lowercase();
            id.contains("cutoff") || id.contains("freq") || id.contains("filter")
        })?
        .id
        .clone();
    let res = params
        .iter()
        .find(|p| {
            let id = p.id.to_lowercase();
            id.contains("res") || id.contains("emph") || id.contains("q_")
        })
        .map(|p| p.id.clone())
        .unwrap_or_else(|| "resonance".to_string());
    Some((cutoff, res))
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

    let lower_name = profile.name.to_lowercase();
    let lower_cat = profile.category.to_lowercase();

    let is_fm = lower_cat.contains("fm")
        || profile.parameters.iter().any(|p| p.id.eq_ignore_ascii_case("algorithm") || p.id.starts_with("op1_"))
        || lower_name.contains("dx7")
        || lower_name.contains("tx81")
        || lower_name.contains("opsix");

    let is_organ = lower_name.contains("xb-2")
        || lower_name.contains("b-3")
        || lower_name.contains("cx-3")
        || lower_name.contains("vk-")
        || lower_cat.contains("organ");

    let is_xy_vector = lower_name.contains("wavestation")
        || lower_name.contains("prophet vs")
        || lower_name.contains("sy22")
        || lower_name.contains("sy35")
        || lower_name.contains("tg33")
        || lower_name.contains("kaoss")
        || lower_name.contains("wsa1");

    let has_drawbar_params = profile
        .parameters
        .iter()
        .filter(|p| p.id.to_lowercase().starts_with("drawbar_"))
        .count()
        >= 5;

    let has_xy_params = profile
        .parameters
        .iter()
        .any(|p| matches!(p.id.as_str(), "vector_x" | "touch_x" | "xy_x"))
        && profile
            .parameters
            .iter()
            .any(|p| matches!(p.id.as_str(), "vector_y" | "touch_y" | "xy_y"));

    // Special flagship Organ Drawbars column only if organ instrument doesn't already provide explicit drawbar_* params
    if is_organ && !has_drawbar_params {
        let drawbar_ids: Vec<String> = (1..=9).map(|i| format!("drawbar_{i}")).collect();
        let drawbar_col = MetroColumn::new(
            "organ_drawbars",
            "harmonic drawbars",
            &theme.palette.col1,
            &theme.palette.col1_text,
        )
        .with_pivot(MetroPivotItem::Voice)
        .with_width(430)
        .with_subtitle("9-BAR TONEWHEEL")
        .add_param(ParameterDef::new_drawbar_bank("drawbars_main", "Upper Manual Drawbars", drawbar_ids))
        .add_param(ParameterDef::new_segment("rotary_speed", "Rotary Speaker", &["STOP", "CHORALE", "TREMOLO"], 1).with_midi_cc(1))
        .add_param(ParameterDef::new_slider("overdrive", "Tube Overdrive", 0, 127, 42, None).with_midi_cc(76))
        .with_footer(hw_footer, sysex_footer);
        hub.add_column(drawbar_col);
    }

    // Special XY Vector / Morph Pad column only if vector synth doesn't already provide explicit XY params
    if is_xy_vector && !has_xy_params {
        let xy_col = MetroColumn::new(
            "vector_xy",
            "vector / xy morph",
            &theme.palette.col4,
            &theme.palette.col4_text,
        )
        .with_pivot(MetroPivotItem::Voice)
        .with_width(340)
        .with_subtitle("2D REAL-TIME CONTROL")
        .add_param(ParameterDef::new_xy_pad("xy_morph", "Vector Mix A/B/C/D", "vec_x", "vec_y", "OSC A ↔ C", "OSC B ↔ D"))
        .add_param(ParameterDef::new_slider("vec_x", "Vector X Axis", 0, 127, 64, None).with_midi_cc(16))
        .add_param(ParameterDef::new_slider("vec_y", "Vector Y Axis", 0, 127, 64, None).with_midi_cc(17))
        .with_footer("VECTOR ENGINE", sysex_footer);
        hub.add_column(xy_col);
    }

    // Group parameters either by explicit YAML `page:` or smart musical hardware subsystem
    let has_explicit_pages = profile
        .parameters
        .iter()
        .any(|p| p.page.as_deref().is_some_and(|s| !s.is_empty()));

    let mut ordered_buckets: BTreeMap<(usize, String, u8), Vec<ParameterDef>> = BTreeMap::new();

    if !profile.parameters.is_empty() {
        if has_explicit_pages {
            let mut page_order: HashMap<String, usize> = HashMap::new();
            for p in &profile.parameters {
                let page_name = p
                    .page
                    .clone()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "Voice Edit".to_string());
                let next_ord = page_order.len();
                let ord = *page_order.entry(page_name.clone()).or_insert(next_ord);
                let low = page_name.to_lowercase();
                let pivot_code = if low.contains("fx") || low.contains("effect") || low.contains("chorus") {
                    1
                } else if low.contains("arp") || low.contains("seq") {
                    2
                } else {
                    0
                };
                ordered_buckets
                    .entry((ord, page_name.to_lowercase(), pivot_code))
                    .or_default()
                    .push(convert_profile_param(p));
            }
        } else {
            for p in &profile.parameters {
                let (ord, bucket_title, pivot) = classify_synth_bucket(p, is_fm);
                let pivot_code = match pivot {
                    MetroPivotItem::Effects => 1,
                    MetroPivotItem::Arpeggiator => 2,
                    _ => 0,
                };
                ordered_buckets
                    .entry((ord, bucket_title.to_string(), pivot_code))
                    .or_default()
                    .push(convert_profile_param(p));
            }
        }
    } else {
        let cc_params = cc_map_fallback_params(profile);
        if !cc_params.is_empty() {
            ordered_buckets.insert((0, "midi cc surface".to_string(), 0), cc_params);
        }
    }

    // If profile has no parameters or CC map yet, synthesize an authentic starter CC control surface
    if ordered_buckets.is_empty() && hub.columns.is_empty() {
        let osc_col = MetroColumn::new(
            "synth_osc",
            if is_fm { "fm core & ratio" } else { "oscillators & pitch" },
            &theme.palette.col1,
            &theme.palette.col1_text,
        )
        .with_pivot(MetroPivotItem::Voice)
        .with_width(340)
        .with_subtitle("CORE CC MAP")
        .add_param(ParameterDef::new_slider("mod_wheel", "Modulation Wheel", 0, 127, 0, None).with_midi_cc(1))
        .add_param(ParameterDef::new_slider("portamento", "Portamento Time", 0, 127, 0, None).with_midi_cc(5))
        .add_param(ParameterDef::new_toggle("portamento_sw", "Portamento Switch", false).with_midi_cc(65))
        .add_param(ParameterDef::new_slider("pan", "Stereo Pan", -64, 63, 0, None).with_midi_cc(10))
        .add_param(ParameterDef::new_slider("level", "Master Volume", 0, 127, 100, None).with_midi_cc(7))
        .with_footer(hw_footer, sysex_footer);
        hub.add_column(osc_col);

        let vcf_col = MetroColumn::new(
            "synth_vcf",
            "filter & tone",
            &theme.palette.col2,
            &theme.palette.col2_text,
        )
        .with_pivot(MetroPivotItem::Voice)
        .with_width(350)
        .with_subtitle("SOUND CONTROLLER CC")
        .add_param(ParameterDef::new_filter_curve("vcf_curve", "Filter Response", "cutoff", "resonance", "LOWPASS", 24))
        .add_param(ParameterDef::new_slider("cutoff", "Filter Cutoff (Brightness)", 0, 127, 84, None).with_midi_cc(74))
        .add_param(ParameterDef::new_slider("resonance", "Filter Resonance (Timbre)", 0, 127, 36, None).with_midi_cc(71))
        .add_param(ParameterDef::new_slider("reverb_send", "Reverb Send Depth", 0, 127, 32, None).with_midi_cc(91))
        .add_param(ParameterDef::new_slider("chorus_send", "Chorus Send Depth", 0, 127, 24, None).with_midi_cc(93))
        .with_footer("EXPANDABLE PROFILE", sysex_footer);
        hub.add_column(vcf_col);

        let env_col = MetroColumn::new(
            "synth_env",
            "envelope adsr",
            &theme.palette.col3,
            &theme.palette.col3_text,
        )
        .with_pivot(MetroPivotItem::Voice)
        .with_width(350)
        .with_subtitle("ENVELOPE CC")
        .add_param(ParameterDef::new_envelope("env_curve", "Amp / Filter Envelope", "attack", "decay", "sustain", "release"))
        .add_param(ParameterDef::new_slider("attack", "Attack Time", 0, 127, 12, None).with_midi_cc(73))
        .add_param(ParameterDef::new_slider("decay", "Decay Time", 0, 127, 58, None).with_midi_cc(75))
        .add_param(ParameterDef::new_slider("sustain", "Sustain Level", 0, 127, 92, None).with_midi_cc(79))
        .add_param(ParameterDef::new_slider("release", "Release Time", 0, 127, 44, None).with_midi_cc(72))
        .with_footer("GM / GS / XG CC", sysex_footer);
        hub.add_column(env_col);
        return;
    }

    let mut col_idx = hub.columns.len();
    for ((_ord, bucket_name, pivot_code), params) in ordered_buckets {
        let pivot = match pivot_code {
            1 => MetroPivotItem::Effects,
            2 => MetroPivotItem::Arpeggiator,
            _ if hub.device_class == DeviceClass::MidiUtility => MetroPivotItem::SignalRouting,
            _ => MetroPivotItem::Voice,
        };

        // Split oversized buckets (>9 params) into clean side-by-side Metro columns so ZERO params are dropped!
        let max_per_col = 9usize;
        let total_chunks = params.len().div_ceil(max_per_col);

        for (chunk_i, chunk) in params.chunks(max_per_col).enumerate() {
            let (bg, fg) = palette_slots[col_idx % palette_slots.len()];
            let col_title = if total_chunks > 1 {
                format!("{bucket_name} {}", chunk_i + 1)
            } else {
                bucket_name.clone()
            };
            let mut col = MetroColumn::new(&format!("page_{col_idx}"), &col_title, bg, fg)
                .with_pivot(pivot)
                .with_width(350)
                .with_subtitle(&profile.name.to_uppercase());

            // Auto-attach specialized Metro visualizers to the matching bucket!
            let is_drawbar_bucket = bucket_name.contains("drawbar")
                || chunk.iter().filter(|p| p.id.to_lowercase().starts_with("drawbar_")).count() >= 5;

            if is_drawbar_bucket && chunk_i == 0 {
                let ids: Vec<String> = chunk
                    .iter()
                    .filter(|p| p.id.to_lowercase().starts_with("drawbar_"))
                    .take(9)
                    .map(|p| p.id.clone())
                    .collect();
                col = col
                    .with_width(430)
                    .with_subtitle("9-BAR TONEWHEEL")
                    .add_param(ParameterDef::new_drawbar_bank(
                        &format!("drawbars_bank_{col_idx}"),
                        "Harmonic Drawbars",
                        ids,
                    ));
                for p in chunk {
                    if !p.id.to_lowercase().starts_with("drawbar_") {
                        col = col.add_param(p.clone());
                    }
                }
                col = col.with_footer(hw_footer, sysex_footer);
                hub.add_column(col);
                col_idx += 1;
                continue;
            }

            if chunk_i == 0 {
                if is_fm && bucket_name.contains("algorithm") {
                    let alg_id = chunk
                        .iter()
                        .find(|p| p.id.to_lowercase().contains("algorithm"))
                        .map(|p| p.id.as_str())
                        .unwrap_or("algorithm");
                    let fb_id = chunk
                        .iter()
                        .find(|p| p.id.to_lowercase().contains("feedback"))
                        .map(|p| p.id.as_str())
                        .unwrap_or("feedback");
                    let op_count = profile
                        .voice_architecture
                        .as_ref()
                        .and_then(|va| va.get("operators"))
                        .and_then(|v| v.as_u64())
                        .unwrap_or(6) as u8;
                    col = col.with_width(370).add_param(ParameterDef::new_fm_algorithm(
                        "fm_alg_diagram",
                        "FM Carrier / Modulator Routing",
                        alg_id,
                        fb_id,
                        op_count,
                    ));
                } else if let (Some(xp), Some(yp)) = (
                    chunk.iter().find(|p| matches!(p.id.as_str(), "vector_x" | "touch_x" | "xy_x")),
                    chunk.iter().find(|p| matches!(p.id.as_str(), "vector_y" | "touch_y" | "xy_y")),
                ) {
                    let (title, xl, yl) = if xp.id == "vector_x" {
                        ("Vector Mix A/B/C/D", "OSC A ↔ C", "OSC B ↔ D")
                    } else {
                        ("2D Touch / X-Y Pad", "X AXIS", "Y AXIS")
                    };
                    col = col.add_param(ParameterDef::new_xy_pad(
                        &format!("xy_pad_{col_idx}"),
                        title,
                        &xp.id,
                        &yp.id,
                        xl,
                        yl,
                    ));
                } else if bucket_name.contains("filter") {
                    if let Some((cut_id, res_id)) = find_filter_ids(chunk) {
                        col = col.add_param(ParameterDef::new_filter_curve(
                            &format!("filter_curve_{col_idx}"),
                            "Filter Frequency Response",
                            &cut_id,
                            &res_id,
                            "LOWPASS",
                            24,
                        ));
                    }
                } else if bucket_name.contains("envelope") {
                    if let Some((att, dec, sus, rel)) = find_adsr_ids(chunk) {
                        col = col.add_param(ParameterDef::new_envelope(
                            &format!("env_curve_{col_idx}"),
                            "Envelope Contour",
                            &att,
                            &dec,
                            &sus,
                            &rel,
                        ));
                    }
                }
            }

            for p in chunk {
                col = col.add_param(p.clone());
            }
            col = col.with_footer(hw_footer, sysex_footer);
            hub.add_column(col);
            col_idx += 1;
        }
    }
}
