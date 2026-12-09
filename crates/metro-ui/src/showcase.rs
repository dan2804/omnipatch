use crate::icon::SynthHardwareGraphic;
use crate::layout::{DeviceClass, MetroColumn, MetroHub, MetroPivotItem, MetroTile, SynthCapabilities};
use crate::theme::{HardwarePaletteResolver, MetroTheme};
use crate::widget::ParameterDef;

/// Roland Juno-106: Polyphonic analog with BBD chorus.
/// Demonstrates strict feature-flagging: NO arpeggiator and NO multi-mode clutter!
pub fn create_juno_106_hub() -> (MetroHub, MetroTheme) {
    let theme = MetroTheme::juno_106();
    let mut hub = MetroHub::new("juno 106", "polyphonic synthesizer", "ROLAND")
        .with_capabilities(SynthCapabilities::analog_with_effects());
    hub.active_patch_name = "A-11 STRING ENS 1".to_string();

    // Column 1: DCO (Voice Edit)
    let col1 = MetroColumn::new("dco", "dco oscillators", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::Voice)
        .with_subtitle("dco 01")
        .add_param(ParameterDef::new_segment("dco_oct", "Octave Range", &["16'", "8'", "4'"], 1))
        .add_param(ParameterDef::new_toggle("dco_pulse", "Pulse Wave [ ⎍ ]", true))
        .add_param(ParameterDef::new_toggle("dco_saw", "Sawtooth Wave [ ⩘ ]", true))
        .add_param(ParameterDef::new_slider("dco_pwm", "Pulse Width Modulation", 0, 127, 64, None))
        .add_param(ParameterDef::new_slider("dco_sub", "Sub-Oscillator Level", 0, 127, 75, None))
        .with_footer("DCO SYNTH CORE", "6 VOICES");
    hub.add_column(col1);

    // Column 2: VCF (Voice Edit)
    let col2 = MetroColumn::new("vcf", "filter & vcf", &theme.palette.col2, &theme.palette.col2_text)
        .with_pivot(MetroPivotItem::Voice)
        .with_subtitle("ir3109")
        .add_param(ParameterDef::new_segment("hpf_pos", "High-Pass Filter", &["0", "1", "2", "3"], 0))
        .add_param(ParameterDef::new_slider("vcf_cut", "Cutoff Frequency (24dB)", 0, 127, 84, None))
        .add_param(ParameterDef::new_slider("vcf_res", "Resonance (Self-Osc)", 0, 127, 42, None))
        .add_param(ParameterDef::new_slider("vcf_env", "Envelope Modulation", 0, 127, 70, None))
        .with_footer("ANALOG LOWPASS", "24 DB/OCT");
    hub.add_column(col2);

    // Column 3: Envelope (Voice Edit)
    let col3 = MetroColumn::new("adsr", "envelope adsr", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::Voice)
        .with_width(340)
        .with_subtitle("transient")
        .add_param(ParameterDef::new_envelope("adsr_curve", "ADSR Envelope", "adsr_att", "adsr_dec", "adsr_sus", "adsr_rel"))
        .add_param(ParameterDef::new_slider("adsr_att", "Attack Time", 0, 127, 15, Some("ms")))
        .add_param(ParameterDef::new_slider("adsr_dec", "Decay Time", 0, 127, 65, Some("ms")))
        .add_param(ParameterDef::new_slider("adsr_sus", "Sustain Level", 0, 127, 95, None))
        .add_param(ParameterDef::new_slider("adsr_rel", "Release Time", 0, 127, 45, Some("ms")))
        .with_footer("ANALOG GENERATOR", "SHAPE 01");
    hub.add_column(col3);

    // Column 4: BBD Chorus (Effects Routing Pivot)
    let col4 = MetroColumn::new("chorus", "bbd stereo chorus", &theme.palette.col4, &theme.palette.col4_text)
        .with_pivot(MetroPivotItem::Effects)
        .with_width(320)
        .with_subtitle("mn3009")
        .add_param(ParameterDef::new_segment("chorus_mode", "Chorus Mode", &["OFF", "I", "II", "I+II"], 1))
        .add_param(ParameterDef::new_slider("vca_level", "VCA Master Level", 0, 127, 100, None))
        .with_footer("STEREO BBD", "DUAL LINE");
    hub.add_column(col4);

    // Add Live Tiles for the Start Screen view with authentic real-life hardware graphics
    hub.add_tile(
        MetroTile::new("tile_juno", "Juno-106", &theme.palette.col1, "#ffffff")
            .wide()
            .with_badge("ROLAND")
            .with_hardware_graphic(SynthHardwareGraphic::RolandJuno106)
            .with_subtitle("128 Patches · DCO Poly · IR3109")
    );
    hub.add_tile(
        MetroTile::new("tile_dx7", "DX7-II FD", "#00a499", "#000000")
            .wide()
            .with_badge("YAMAHA")
            .with_hardware_graphic(SynthHardwareGraphic::YamahaDx7)
            .with_subtitle("32 Algs · 6-Op FM")
    );
    hub.add_tile(
        MetroTile::new("tile_nord", "Nord Lead 2X", "#d90429", "#ffffff")
            .with_badge("CLAVIA")
            .with_hardware_graphic(SynthHardwareGraphic::ClaviaNordLead)
            .with_subtitle("Virtual Analog Poly")
    );

    (hub, theme)
}

/// Korg Triton: Full workstation with Voice, 16-Part Multi, Arpeggiator, and Effects!
pub fn create_triton_hub() -> (MetroHub, MetroTheme) {
    let theme = MetroTheme::korg_triton();
    let mut hub = MetroHub::new("triton classic", "music workstation sampler", "KORG")
        .with_capabilities(SynthCapabilities::full_workstation());
    hub.active_patch_name = "A000 INITIALIZE PROG".to_string();

    let col1 = MetroColumn::new("hi_synth", "hi-synthesis", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::Voice)
        .add_param(ParameterDef::new_slider("cutoff", "Filter 1 Cutoff", 0, 127, 92, None));
    hub.add_column(col1);

    let col_multi = MetroColumn::new("multi_16", "16-track multi mixer", &theme.palette.col2, &theme.palette.col2_text)
        .with_pivot(MetroPivotItem::MultiPerformance)
        .with_width(360)
        .add_param(ParameterDef::new_slider("ch1_vol", "Ch 1 Piano Vol", 0, 127, 100, None))
        .add_param(ParameterDef::new_slider("ch2_vol", "Ch 2 Bass Vol", 0, 127, 110, None));
    hub.add_column(col_multi);

    let col_arp = MetroColumn::new("dual_arp", "dual arpeggiator", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::Arpeggiator)
        .add_param(ParameterDef::new_toggle("arp_a_on", "Arpeggiator A", true))
        .add_param(ParameterDef::new_arpeggiator("arp_a_seq", "16-Step Motif A", 16));
    hub.add_column(col_arp);

    (hub, theme)
}

/// Strymon BigSky: Multidimensional MIDI Reverb Guitar Pedal.
/// Exposes only pedal-relevant pivots (`tone / engine`, `switches & exp`, `system / global`).
pub fn create_strymon_bigsky_hub() -> (MetroHub, MetroTheme) {
    let theme = MetroTheme::strymon_bigsky();
    let mut hub = MetroHub::new("strymon bigsky", "multidimensional reverb pedal", "STRYMON")
        .with_device_class(DeviceClass::GuitarPedal)
        .with_capabilities(SynthCapabilities::guitar_pedal());
    hub.active_patch_name = "00A · CLOUD AMBIENT".to_string();

    // Column 1: Reverb Engine & Algorithm (Tone / Engine)
    let col1 = MetroColumn::new("reverb_engine", "reverb machine", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::PedalEngine)
        .with_subtitle("12 ENGINES")
        .add_param(ParameterDef::new_segment("bs_type", "Reverb Machine", &["HALL", "PLATE", "CLOUD", "SHIMMER"], 2).with_midi_cc(19))
        .add_param(ParameterDef::new_slider("bs_decay", "Decay Time", 0, 127, 94, None).with_midi_cc(17))
        .add_param(ParameterDef::new_slider("bs_predelay", "Pre-Delay", 0, 127, 36, Some("ms")).with_midi_cc(18))
        .add_param(ParameterDef::new_slider("bs_mix", "Wet / Dry Mix", 0, 127, 78, Some("%")).with_midi_cc(15))
        .with_footer("SHARC DSP 32-BIT", "96 KHZ / 24-BIT");
    hub.add_column(col1);

    // Column 2: Tone & Modulation (Tone / Engine)
    let col2 = MetroColumn::new("tone_mod", "tone & cloud mod", &theme.palette.col2, &theme.palette.col2_text)
        .with_pivot(MetroPivotItem::PedalEngine)
        .with_subtitle("SHAPING")
        .add_param(ParameterDef::new_slider("bs_tone", "High Damping / Tone", 0, 127, 68, None).with_midi_cc(3))
        .add_param(ParameterDef::new_slider("bs_mod", "Modulation Depth", 0, 127, 52, None).with_midi_cc(14))
        .add_param(ParameterDef::new_slider("bs_p1", "Param 1 (Diffusion)", 0, 127, 85, None).with_midi_cc(9))
        .add_param(ParameterDef::new_slider("bs_p2", "Param 2 (Low End)", 0, 127, 60, None).with_midi_cc(16))
        .with_footer("ANALOG DRY PATH", "STEREO I/O");
    hub.add_column(col2);

    // Column 3: Footswitches & Expression (Switches & Exp)
    let col3 = MetroColumn::new("stomp_sw", "footswitches", &theme.palette.col4, &theme.palette.col4_text)
        .with_pivot(MetroPivotItem::FootswitchExp)
        .with_width(340)
        .with_subtitle("STOMP A / B / C")
        .add_param(ParameterDef::new_footswitch("bs_bypass", "Active / Bypass", "#22c55e", true, "CC #102 · TRUE BYPASS").with_midi_cc(102))
        .add_param(ParameterDef::new_footswitch("bs_freeze", "Infinite Freeze / Hold", "#38bdf8", false, "CC #70 · SUSTAIN").with_midi_cc(70))
        .add_param(ParameterDef::new_slider("bs_exp", "Expression Pedal Position", 0, 127, 64, Some("%")).with_midi_cc(100))
        .add_param(ParameterDef::new_toggle("bs_persist", "Spillover / Trails Persist", true))
        .with_footer("MIDI CH 11", "300 PRESETS");
    hub.add_column(col3);

    (hub, theme)
}

/// Eventide H3000 Ultra-Harmonizer: 2U Studio MIDI Rack Effects Processor.
/// Features Signal Routing Diagram, Dual Pitch/Delay Engine, and 4-Band Parametric EQ.
pub fn create_eventide_h3000_hub() -> (MetroHub, MetroTheme) {
    let theme = MetroTheme::eventide_h3000();
    let mut hub = MetroHub::new("eventide h3000", "ultra-harmonizer 2u rack", "EVENTIDE")
        .with_device_class(DeviceClass::RackEffects)
        .with_capabilities(SynthCapabilities::rack_effects());
    hub.active_patch_name = "512 · MICRO PITCH SHIFT".to_string();

    // Column 1: Signal Routing & I/O (Routing / I/O)
    let col1 = MetroColumn::new("h3000_route", "signal routing", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::SignalRouting)
        .with_width(360)
        .with_subtitle("DUAL ENGINE")
        .add_param(ParameterDef::new_routing_matrix(
            "h3000_topo",
            "DSP Block Topology",
            &["SERIES A→B", "PARALLEL A‖B", "DUAL STEREO", "FEEDBACK"],
            1,
        ))
        .add_param(ParameterDef::new_slider("h3000_in", "Input Headroom", -24, 12, 0, Some(" dB")))
        .add_param(ParameterDef::new_slider("h3000_mix", "Global Wet / Dry Mix", 0, 100, 50, Some("%")))
        .with_footer("2U STUDIO RACK", "BALANCED XLR");
    hub.add_column(col1);

    // Column 2: MicroPitch & Delay Engine (Effects Routing)
    let col2 = MetroColumn::new("h3000_pitch", "micropitch shift", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::Effects)
        .with_subtitle("ALG 109")
        .add_param(ParameterDef::new_slider("h3000_pitch_l", "Left Detune", -50, 50, -9, Some(" ct")).with_midi_cc(16))
        .add_param(ParameterDef::new_slider("h3000_pitch_r", "Right Detune", -50, 50, 9, Some(" ct")).with_midi_cc(17))
        .add_param(ParameterDef::new_slider("h3000_del_l", "Left Delay", 0, 127, 14, Some(" ms")).with_midi_cc(18))
        .add_param(ParameterDef::new_slider("h3000_del_r", "Right Delay", 0, 127, 22, Some(" ms")).with_midi_cc(19))
        .add_param(ParameterDef::new_slider("h3000_fb", "Feedback Regeneration", 0, 100, 18, Some("%")))
        .with_footer("SOFT KEYS 1-4", "SYSEX F0 1C 01");
    hub.add_column(col2);

    // Column 3: Output Parametric EQ (EQ & Dynamics)
    let col3 = MetroColumn::new("h3000_eq", "output contour eq", &theme.palette.col4, &theme.palette.col4_text)
        .with_pivot(MetroPivotItem::EqDynamics)
        .with_width(340)
        .with_subtitle("4-BAND EQ")
        .add_param(ParameterDef::new_parametric_eq("h3000_eq_curve", "EQ Response", "h3k_eq_l", "h3k_eq_lm", "h3k_eq_hm", "h3k_eq_h"))
        .add_param(ParameterDef::new_slider("h3k_eq_l", "Low (80 Hz)", -15, 15, -2, Some(" dB")))
        .add_param(ParameterDef::new_slider("h3k_eq_lm", "Low-Mid (350 Hz)", -15, 15, -1, Some(" dB")))
        .add_param(ParameterDef::new_slider("h3k_eq_hm", "High-Mid (2.5 kHz)", -15, 15, 3, Some(" dB")))
        .add_param(ParameterDef::new_slider("h3k_eq_h", "High Air (10 kHz)", -15, 15, 4, Some(" dB")))
        .with_footer("POST-EFFECT EQ", "16-BIT DSP");
    hub.add_column(col3);

    (hub, theme)
}

/// Yamaha 02R Digital Recording Console: Motorized Fader Bay, Parametric EQ & Aux Sends.
pub fn create_yamaha_02r_hub() -> (MetroHub, MetroTheme) {
    let theme = MetroTheme::yamaha_02r();
    let mut hub = MetroHub::new("yamaha 02r", "digital recording console", "YAMAHA")
        .with_device_class(DeviceClass::DigitalMixer)
        .with_capabilities(SynthCapabilities::digital_mixer());
    hub.active_patch_name = "SCENE 01 · STUDIO MIX".to_string();

    // Column 1: 8-Channel Motorized Fader Bank (Channel Strips)
    let col1 = MetroColumn::new("mixer_bank_1", "channel bay 1-8", &theme.palette.col2, &theme.palette.col2_text)
        .with_pivot(MetroPivotItem::MixerChannels)
        .with_width(690)
        .with_subtitle("MOTORIZED FADERS")
        .add_param(ParameterDef::new_fader_strip("ch1", "KICK", 1, -2, 86).with_midi_cc(1))
        .add_param(ParameterDef::new_fader_strip("ch2", "SNARE", 2, -4, 78).with_midi_cc(2))
        .add_param(ParameterDef::new_fader_strip("ch3", "JUNO", 3, -3, 74).with_midi_cc(3))
        .add_param(ParameterDef::new_fader_strip("ch4", "DX7", 4, -6, 68).with_midi_cc(4))
        .add_param(ParameterDef::new_fader_strip("ch5", "TB-303", 5, -5, 82).with_midi_cc(5))
        .add_param(ParameterDef::new_fader_strip("ch6", "BIGSKY", 6, -8, 60).with_midi_cc(6))
        .add_param(ParameterDef::new_fader_strip("ch7", "H3000", 7, -9, 55).with_midi_cc(8))
        .add_param(ParameterDef::new_fader_strip("ch8", "MASTER", 8, 0, 90).with_midi_cc(7))
        .with_footer("SCENE AUTOMATION", "MIDI CC / SYSEX 43 10 3E");
    hub.add_column(col1);

    // Column 2: Selected Channel 4-Band Parametric EQ & Dynamics (EQ & Dynamics)
    let col2 = MetroColumn::new("mixer_eq", "channel eq & comp", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::EqDynamics)
        .with_width(360)
        .with_subtitle("CH 03 · JUNO")
        .add_param(ParameterDef::new_parametric_eq("mix_eq_curve", "4-Band Parametric EQ", "mix_eq_l", "mix_eq_lm", "mix_eq_hm", "mix_eq_h"))
        .add_param(ParameterDef::new_slider("mix_eq_l", "Low (80 Hz)", -15, 15, 2, Some(" dB")).with_midi_cc(16))
        .add_param(ParameterDef::new_slider("mix_eq_lm", "Low-Mid (350 Hz)", -15, 15, -3, Some(" dB")).with_midi_cc(17))
        .add_param(ParameterDef::new_slider("mix_eq_hm", "High-Mid (2.5 kHz)", -15, 15, 2, Some(" dB")))
        .add_param(ParameterDef::new_slider("mix_eq_h", "High Shelf (10 kHz)", -15, 15, 3, Some(" dB")))
        .add_param(ParameterDef::new_slider("mix_comp_thr", "Compressor Threshold", -40, 0, -14, Some(" dB")))
        .with_footer("32-BIT INTERNAL DSP", "44.1 / 48 KHZ");
    hub.add_column(col2);

    // Column 3: Aux Sends & Master Bus (Aux & Master)
    let col3 = MetroColumn::new("mixer_aux", "aux sends & master", &theme.palette.col4, &theme.palette.col4_text)
        .with_pivot(MetroPivotItem::AuxMaster)
        .with_width(340)
        .with_subtitle("FX BUS ROUTING")
        .add_param(ParameterDef::new_slider("aux1_bigsky", "Aux 1 → Strymon BigSky", 0, 127, 72, None))
        .add_param(ParameterDef::new_slider("aux2_h3000", "Aux 2 → Eventide H3000", 0, 127, 54, None))
        .add_param(ParameterDef::new_slider("aux3_pcm90", "Aux 3 → Lexicon PCM90", 0, 127, 62, None))
        .add_param(ParameterDef::new_toggle("master_dim", "Control Room Dim (-20 dB)", false))
        .add_param(ParameterDef::new_slider("master_lr", "Stereo Master Bus", -60, 10, 0, Some(" dB")).with_midi_cc(7))
        .with_footer("8 AUX BUSES", "STEREO L/R");
    hub.add_column(col3);

    (hub, theme)
}

/// Builds a flagship Yamaha DM2000VCM 96-Channel 96kHz Production Console Hub
/// featuring motorized channel strips, 4-band PEQ + VCM Comp 276 / Open Deck Tape,
/// and 12 Aux / 5.1 Surround / REV-X Master Bus routing.
pub fn create_yamaha_dm2000_hub() -> (MetroHub, MetroTheme) {
    let theme = HardwarePaletteResolver::resolve("Yamaha", "DM2000VCM");
    let mut hub = MetroHub::new("yamaha dm2000vcm", "96-ch · 96khz · vcm production", "YAMAHA")
        .with_device_class(DeviceClass::DigitalMixer)
        .with_capabilities(SynthCapabilities::digital_mixer());
    hub.active_patch_name = "SCENE 09: HYBRID 96K STEM MIX".to_string();

    // Column 1: 8-Strip Motorized Fader Bank (Layer 1-24 / 25-48 / 49-72 / 73-96)
    let col1 = MetroColumn::new("dm2k_channels", "fader layer 1-24", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::MixerChannels)
        .with_width(690)
        .with_subtitle("MOTORIZED 100MM · LAYER A")
        .add_param(ParameterDef::new_fader_strip("dm_ch1", "DRUMS L", 1, -2, 88).with_midi_cc(1))
        .add_param(ParameterDef::new_fader_strip("dm_ch2", "DRUMS R", 2, -2, 88).with_midi_cc(2))
        .add_param(ParameterDef::new_fader_strip("dm_ch3", "BASS", 3, -3, 82).with_midi_cc(3))
        .add_param(ParameterDef::new_fader_strip("dm_ch4", "SYNTH A", 4, -4, 76).with_midi_cc(4))
        .add_param(ParameterDef::new_fader_strip("dm_ch5", "SYNTH B", 5, -5, 74).with_midi_cc(5))
        .add_param(ParameterDef::new_fader_strip("dm_ch6", "VOX LD", 6, -1, 91).with_midi_cc(6))
        .add_param(ParameterDef::new_fader_strip("dm_ch7", "REV-X", 7, -8, 64).with_midi_cc(8))
        .add_param(ParameterDef::new_fader_strip("dm_ch8", "MASTER", 8, 0, 94).with_midi_cc(7))
        .with_footer("96 INPUTS · 8 BUS", "SYSEX F0 43 10 3E 0E / 7F 01");
    hub.add_column(col1);

    // Column 2: Selected Channel 4-Band PEQ + VCM Comp 276 & Open Deck Tape
    let col2 = MetroColumn::new("dm2k_eq_vcm", "selected ch · eq & vcm", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::EqDynamics)
        .with_width(360)
        .with_subtitle("CH 06 · VOX LD · VCM 276")
        .add_param(ParameterDef::new_parametric_eq("dm_eq_curve", "4-Band Parametric EQ (EQ 601)", "dm_eq_l", "dm_eq_lm", "dm_eq_hm", "dm_eq_h"))
        .add_param(ParameterDef::new_slider("dm_eq_l", "Low Shelf (100 Hz)", -18, 18, -2, Some(" dB")).with_midi_cc(48))
        .add_param(ParameterDef::new_slider("dm_eq_lm", "Low-Mid (320 Hz)", -18, 18, -3, Some(" dB")).with_midi_cc(49))
        .add_param(ParameterDef::new_slider("dm_eq_hm", "High-Mid (3.2 kHz)", -18, 18, 3, Some(" dB")).with_midi_cc(50))
        .add_param(ParameterDef::new_slider("dm_eq_h", "High Air (12 kHz)", -18, 18, 4, Some(" dB")).with_midi_cc(51))
        .add_param(ParameterDef::new_slider("dm_vcm_276", "VCM Comp 276 Threshold", -54, 0, -16, Some(" dB")).with_midi_cc(52))
        .add_param(ParameterDef::new_slider("dm_tape", "Open Deck Tape Bias", 0, 127, 54, None).with_midi_cc(88))
        .with_footer("VCM CHANNEL STRIP", "96 KHZ INTERNAL DSP");
    hub.add_column(col2);

    // Column 3: 12 Aux Sends, 5.1 Surround & Stereo Master
    let col3 = MetroColumn::new("dm2k_aux_surr", "12 aux · 5.1 surround", &theme.palette.col4, &theme.palette.col4_text)
        .with_pivot(MetroPivotItem::AuxMaster)
        .with_width(340)
        .with_subtitle("8 INTERNAL FX · iSSP 5.1")
        .add_param(ParameterDef::new_slider("dm_aux1", "Aux 1 → REV-X Hall", 0, 127, 74, None).with_midi_cc(80))
        .add_param(ParameterDef::new_slider("dm_aux2", "Aux 2 → REV-X Plate", 0, 127, 62, None).with_midi_cc(81))
        .add_param(ParameterDef::new_slider("dm_aux3", "Aux 3 → SPX Symphonic", 0, 127, 48, None).with_midi_cc(82))
        .add_param(ParameterDef::new_slider("dm_surr_div", "5.1 Surround Divergence", 0, 100, 24, Some("%")).with_midi_cc(86))
        .add_param(ParameterDef::new_toggle("dm_mb2000", "MB2000 Peak Hold", true))
        .add_param(ParameterDef::new_slider("dm_master", "Stereo Master L/R", -60, 10, 0, Some(" dB")).with_midi_cc(7))
        .with_footer("12 AUX · 5.1 SURROUND", "PRO TOOLS / NUENDO DAW");
    hub.add_column(col3);

    (hub, theme)
}

/// Builds a flagship Tascam DM-4800 64-Channel 96kHz Production Console Hub
/// featuring touch-sensitive motorized faders, 64-bit 4-band PEQ + Dual Dynamics,
/// TC Works Reverb, 12 Aux Sends, and HUI/Mackie Control DAW integration.
pub fn create_tascam_dm4800_hub() -> (MetroHub, MetroTheme) {
    let theme = HardwarePaletteResolver::resolve("Tascam", "DM-4800");
    let mut hub = MetroHub::new("tascam dm-4800", "64-ch · 24-bus · 96khz console", "TASCAM")
        .with_device_class(DeviceClass::DigitalMixer)
        .with_capabilities(SynthCapabilities::digital_mixer());
    hub.active_patch_name = "SNAP 03: DAW HYBRID 32-CH FIREWIRE".to_string();

    // Column 1: 8-Strip Motorized Fader Bank (Layer 1-24 / 25-48 / 49-64 / REMOTE)
    let col1 = MetroColumn::new("dm4800_channels", "fader bank 1-24", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::MixerChannels)
        .with_width(690)
        .with_subtitle("100MM TOUCH-SENSITIVE · LAYER 1")
        .add_param(ParameterDef::new_fader_strip("tdm_ch1", "KICK", 1, -2, 86).with_midi_cc(1))
        .add_param(ParameterDef::new_fader_strip("tdm_ch2", "SNARE", 2, -3, 82).with_midi_cc(2))
        .add_param(ParameterDef::new_fader_strip("tdm_ch3", "BASS", 3, -3, 84).with_midi_cc(3))
        .add_param(ParameterDef::new_fader_strip("tdm_ch4", "GTR L", 4, -5, 76).with_midi_cc(4))
        .add_param(ParameterDef::new_fader_strip("tdm_ch5", "GTR R", 5, -5, 76).with_midi_cc(5))
        .add_param(ParameterDef::new_fader_strip("tdm_ch6", "VOX LD", 6, -1, 90).with_midi_cc(6))
        .add_param(ParameterDef::new_fader_strip("tdm_ch7", "TC REV", 7, -8, 62).with_midi_cc(8))
        .add_param(ParameterDef::new_fader_strip("tdm_ch8", "STEREO", 8, 0, 94).with_midi_cc(7))
        .with_footer("64 INPUTS · 24 BUS", "SYSEX F0 4E · HUI / MC");
    hub.add_column(col1);

    // Column 2: Fat Channel 4-Band 64-Bit PEQ & Dual Dynamics (Comp + Gate/Exp)
    let col2 = MetroColumn::new("dm4800_fat_ch", "fat channel · eq & dyn", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::EqDynamics)
        .with_width(360)
        .with_subtitle("CH 06 · VOX LD · DUAL DYNAMICS")
        .add_param(ParameterDef::new_parametric_eq("tdm_eq_curve", "64-Bit 4-Band Parametric EQ", "tdm_eq_l", "tdm_eq_lm", "tdm_eq_hm", "tdm_eq_h"))
        .add_param(ParameterDef::new_slider("tdm_eq_l", "Low (80 Hz)", -15, 15, -2, Some(" dB")).with_midi_cc(48))
        .add_param(ParameterDef::new_slider("tdm_eq_lm", "Low-Mid (300 Hz)", -15, 15, -3, Some(" dB")).with_midi_cc(49))
        .add_param(ParameterDef::new_slider("tdm_eq_hm", "High-Mid (3.5 kHz)", -15, 15, 3, Some(" dB")).with_midi_cc(50))
        .add_param(ParameterDef::new_slider("tdm_eq_h", "High (10 kHz)", -15, 15, 2, Some(" dB")).with_midi_cc(51))
        .add_param(ParameterDef::new_slider("tdm_comp", "Compressor Threshold", -60, 0, -18, Some(" dB")).with_midi_cc(52))
        .add_param(ParameterDef::new_slider("tdm_gate", "Gate / Expander Threshold", -60, 0, -42, Some(" dB")).with_midi_cc(53))
        .with_footer("FAT CHANNEL LED RINGS", "96 KHZ / 64-BIT EQ");
    hub.add_column(col2);

    // Column 3: 12 Aux Sends, TC Works Reverb & MU-1000 Master Bus
    let col3 = MetroColumn::new("dm4800_aux", "12 aux · tc works fx", &theme.palette.col2, &theme.palette.col2_text)
        .with_pivot(MetroPivotItem::AuxMaster)
        .with_width(340)
        .with_subtitle("TC WORKS REVERB · MU-1000")
        .add_param(ParameterDef::new_slider("tdm_aux1", "Aux 1 → TC Works Hall", 0, 127, 72, None).with_midi_cc(80))
        .add_param(ParameterDef::new_slider("tdm_aux2", "Aux 2 → TC Works Plate", 0, 127, 58, None).with_midi_cc(81))
        .add_param(ParameterDef::new_slider("tdm_tc_decay", "TC Works Reverb Decay", 0, 127, 68, None).with_midi_cc(85))
        .add_param(ParameterDef::new_toggle("tdm_mu1000", "MU-1000 Peak Hold", true))
        .add_param(ParameterDef::new_slider("tdm_master", "Stereo Master L/R", -60, 10, 0, Some(" dB")).with_midi_cc(7))
        .with_footer("IF-FW/DM MKII 32x32", "MMC / 24-CH HUI & MC");
    hub.add_column(col3);

    (hub, theme)
}

/// Builds a flagship Roland VM-C7200 94-Channel V-Mixing System Console Hub
/// featuring motorized faders, 4-band PEQ + COSM Mic/Speaker Modeling,
/// FlexBus & RSS 3D Surround routing, and Roland `F0 41 10 00 1E 12` SysEx footers.
pub fn create_roland_vmc7200_hub() -> (MetroHub, MetroTheme) {
    let theme = HardwarePaletteResolver::resolve("Roland", "VM-C7200");
    let mut hub = MetroHub::new("roland vm-c7200", "94-ch · 16-bus · v-mixing system", "ROLAND")
        .with_device_class(DeviceClass::DigitalMixer)
        .with_capabilities(SynthCapabilities::digital_mixer());
    hub.active_patch_name = "SCENE 04: COSM TUBE VOX & RSS 3D".to_string();

    // Column 1: 8-Strip Motorized Fader Bank (Fader Bank A / B / FlexBus / Master)
    let col1 = MetroColumn::new("vm7200_channels", "motorized bank 1-24", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::MixerChannels)
        .with_width(690)
        .with_subtitle("VM-LINK 100MM · BANK A")
        .add_param(ParameterDef::new_fader_strip("rvm_ch1", "DRUM L", 1, -2, 86).with_midi_cc(1))
        .add_param(ParameterDef::new_fader_strip("rvm_ch2", "DRUM R", 2, -2, 86).with_midi_cc(2))
        .add_param(ParameterDef::new_fader_strip("rvm_ch3", "JUNO", 3, -3, 82).with_midi_cc(3))
        .add_param(ParameterDef::new_fader_strip("rvm_ch4", "JD-800", 4, -4, 78).with_midi_cc(4))
        .add_param(ParameterDef::new_fader_strip("rvm_ch5", "TR-808", 5, -2, 88).with_midi_cc(5))
        .add_param(ParameterDef::new_fader_strip("rvm_ch6", "VOX LD", 6, -1, 91).with_midi_cc(6))
        .add_param(ParameterDef::new_fader_strip("rvm_ch7", "VS8F-2", 7, -7, 65).with_midi_cc(8))
        .add_param(ParameterDef::new_fader_strip("rvm_ch8", "MASTER", 8, 0, 94).with_midi_cc(7))
        .with_footer("94 INPUTS · 16 FLEXBUS", "SYSEX F0 41 10 00 1E 12");
    hub.add_column(col1);

    // Column 2: Selected Channel 4-Band PEQ, Dynamics & COSM Mic Modeling
    let col2 = MetroColumn::new("vm7200_cosm", "eq · dyn & cosm mic", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::EqDynamics)
        .with_width(360)
        .with_subtitle("CH 06 · COSM TUBE MIC")
        .add_param(ParameterDef::new_parametric_eq("rvm_eq_curve", "4-Band Parametric EQ", "rvm_eq_l", "rvm_eq_lm", "rvm_eq_hm", "rvm_eq_h"))
        .add_param(ParameterDef::new_slider("rvm_eq_l", "Low (80 Hz)", -15, 15, -2, Some(" dB")).with_midi_cc(48))
        .add_param(ParameterDef::new_slider("rvm_eq_lm", "Low-Mid (350 Hz)", -15, 15, -2, Some(" dB")).with_midi_cc(49))
        .add_param(ParameterDef::new_slider("rvm_eq_hm", "High-Mid (3.0 kHz)", -15, 15, 3, Some(" dB")).with_midi_cc(50))
        .add_param(ParameterDef::new_slider("rvm_eq_h", "High Air (10 kHz)", -15, 15, 3, Some(" dB")).with_midi_cc(51))
        .add_param(ParameterDef::new_slider("rvm_comp", "Compressor Threshold", -40, 0, -16, Some(" dB")).with_midi_cc(52))
        .add_param(ParameterDef::new_slider("rvm_cosm", "COSM Mic Proximity", 0, 127, 54, None).with_midi_cc(85))
        .with_footer("UP TO 16 VS8F-2 FX", "COSM & MASTERING TOOL KIT");
    hub.add_column(col2);

    // Column 3: FlexBus Aux Sends, RSS 3D Sound Space & MB-24 Master
    let col3 = MetroColumn::new("vm7200_rss", "flexbus · rss 3d pan", &theme.palette.col4, &theme.palette.col4_text)
        .with_pivot(MetroPivotItem::AuxMaster)
        .with_width(340)
        .with_subtitle("12 AUX · RSS 3D · MB-24")
        .add_param(ParameterDef::new_slider("rvm_aux1", "Aux 1 → Roland Hall", 0, 127, 74, None).with_midi_cc(80))
        .add_param(ParameterDef::new_slider("rvm_aux2", "Aux 2 → Dimension D", 0, 127, 58, None).with_midi_cc(81))
        .add_param(ParameterDef::new_slider("rvm_rss_az", "RSS 3D Azimuth", -90, 90, 18, Some("°")).with_midi_cc(86))
        .add_param(ParameterDef::new_toggle("rvm_mb24", "MB-24 Meter Peak Hold", true))
        .add_param(ParameterDef::new_slider("rvm_master", "Master Stereo Bus", -60, 10, 0, Some(" dB")).with_midi_cc(7))
        .with_footer("ROLAND CHECKSUM SYSEX", "R-BUS / VM-LINK 24-BIT");
    hub.add_column(col3);

    (hub, theme)
}

/// Builds a Mackie d8b (OS 5.1) 72-Channel Digital 8-Bus Console Hub featuring
/// Penny & Giles motorized faders, Fat Channel 4-Band PEQ + Massenburg MDW / Drawmer UFX,
/// and 12 Aux / HUI / Mackie Control routing (`F0 00 00 66 05`).
pub fn create_mackie_d8b_hub() -> (MetroHub, MetroTheme) {
    let theme = HardwarePaletteResolver::resolve("Mackie", "d8b V5");
    let mut hub = MetroHub::new("mackie d8b v5", "72-ch · digital 8-bus · os 5.1", "MACKIE")
        .with_device_class(DeviceClass::DigitalMixer)
        .with_capabilities(SynthCapabilities::digital_mixer());
    hub.active_patch_name = "SCENE 02: 24-TRK ADAT & UFX MIX".to_string();

    let col1 = MetroColumn::new("d8b_faders", "fader bank 1-24", &theme.palette.col2, &theme.palette.col2_text)
        .with_pivot(MetroPivotItem::MixerChannels)
        .with_width(690)
        .with_subtitle("PENNY & GILES 100MM · BANK 1")
        .add_param(ParameterDef::new_fader_strip("d8b_ch1", "KICK", 1, -2, 86).with_midi_cc(1))
        .add_param(ParameterDef::new_fader_strip("d8b_ch2", "SNARE", 2, -3, 82).with_midi_cc(2))
        .add_param(ParameterDef::new_fader_strip("d8b_ch3", "BASS", 3, -3, 84).with_midi_cc(3))
        .add_param(ParameterDef::new_fader_strip("d8b_ch4", "GTR L", 4, -5, 76).with_midi_cc(4))
        .add_param(ParameterDef::new_fader_strip("d8b_ch5", "GTR R", 5, -5, 76).with_midi_cc(5))
        .add_param(ParameterDef::new_fader_strip("d8b_ch6", "VOX LD", 6, -1, 91).with_midi_cc(6))
        .add_param(ParameterDef::new_fader_strip("d8b_ch7", "UFX RT", 7, -7, 64).with_midi_cc(8))
        .add_param(ParameterDef::new_fader_strip("d8b_ch8", "MASTER", 8, 0, 94).with_midi_cc(7))
        .with_footer("72 CH · 8 BUS · V-POTS", "SYSEX F0 00 00 66 05 · HUI");
    hub.add_column(col1);

    let col2 = MetroColumn::new("d8b_fat", "fat channel · mdw eq", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::EqDynamics)
        .with_width(360)
        .with_subtitle("CH 06 · MASSENBURG MDW / DRAWMER")
        .add_param(ParameterDef::new_parametric_eq("d8b_eq_curve", "Fat Channel 4-Band PEQ", "d8b_eq_l", "d8b_eq_lm", "d8b_eq_hm", "d8b_eq_h"))
        .add_param(ParameterDef::new_slider("d8b_eq_l", "Low (80 Hz)", -15, 15, -2, Some(" dB")).with_midi_cc(48))
        .add_param(ParameterDef::new_slider("d8b_eq_lm", "Low-Mid (350 Hz)", -15, 15, -2, Some(" dB")).with_midi_cc(49))
        .add_param(ParameterDef::new_slider("d8b_eq_hm", "High-Mid (3.2 kHz)", -15, 15, 3, Some(" dB")).with_midi_cc(50))
        .add_param(ParameterDef::new_slider("d8b_eq_h", "High Shelf (12 kHz)", -15, 15, 2, Some(" dB")).with_midi_cc(51))
        .add_param(ParameterDef::new_slider("d8b_comp", "Drawmer Comp Threshold", -48, 0, -16, Some(" dB")).with_midi_cc(52))
        .with_footer("UFX DSP CARDS", "48 KHZ / 24-BIT");
    hub.add_column(col2);

    let col3 = MetroColumn::new("d8b_aux", "12 aux · final mix", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::AuxMaster)
        .with_width(340)
        .with_subtitle("ACUMA LABS · 5.1 SURROUND")
        .add_param(ParameterDef::new_slider("d8b_aux1", "Aux 1 → Acuma Hall", 0, 127, 70, None).with_midi_cc(80))
        .add_param(ParameterDef::new_slider("d8b_aux2", "Aux 2 → Vintage Plate", 0, 127, 56, None).with_midi_cc(81))
        .add_param(ParameterDef::new_slider("d8b_lfe", "5.1 LFE Bus Send", 0, 127, 42, None).with_midi_cc(86))
        .add_param(ParameterDef::new_toggle("d8b_hui", "Multi-Unit HUI / MCU Mode", true))
        .add_param(ParameterDef::new_slider("d8b_master", "Master L/R Fader", -60, 10, 0, Some(" dB")).with_midi_cc(7))
        .with_footer("EXTERNAL VGA GUI", "MMC / SMPTE TIMECODE");
    hub.add_column(col3);

    (hub, theme)
}

/// Builds a Panasonic / Ramsa WR-DA7 MkII Digital Recording Console Hub featuring
/// 16+1 touch-sensitive motorized faders, 4-band PEQ + Dynamics, 5.1 Surround,
/// and exact Matsushita/Panasonic SysEx (`F0 54 12 45 ... <BCC> F7`).
pub fn create_panasonic_wrda7_hub() -> (MetroHub, MetroTheme) {
    let theme = HardwarePaletteResolver::resolve("Panasonic", "WR-DA7 MkII");
    let mut hub = MetroHub::new("panasonic wr-da7 mkii", "38-in · 8-bus · ramsa digital", "PANASONIC")
        .with_device_class(DeviceClass::DigitalMixer)
        .with_capabilities(SynthCapabilities::digital_mixer());
    hub.active_patch_name = "SCENE 06: 5.1 SURROUND & 8-BUS".to_string();

    let col1 = MetroColumn::new("da7_faders", "motorized layer 1-16", &theme.palette.col2, &theme.palette.col2_text)
        .with_pivot(MetroPivotItem::MixerChannels)
        .with_width(690)
        .with_subtitle("TOUCH-SENSITIVE 100MM · LAYER 1")
        .add_param(ParameterDef::new_fader_strip("da7_ch1", "KICK", 1, -2, 86).with_midi_cc(1))
        .add_param(ParameterDef::new_fader_strip("da7_ch2", "SNARE", 2, -3, 80).with_midi_cc(2))
        .add_param(ParameterDef::new_fader_strip("da7_ch3", "BASS", 3, -3, 82).with_midi_cc(3))
        .add_param(ParameterDef::new_fader_strip("da7_ch4", "KEYS L", 4, -4, 78).with_midi_cc(4))
        .add_param(ParameterDef::new_fader_strip("da7_ch5", "KEYS R", 5, -4, 78).with_midi_cc(5))
        .add_param(ParameterDef::new_fader_strip("da7_ch6", "VOX LD", 6, -1, 90).with_midi_cc(6))
        .add_param(ParameterDef::new_fader_strip("da7_ch7", "AUX RT", 7, -8, 62).with_midi_cc(8))
        .add_param(ParameterDef::new_fader_strip("da7_ch8", "MASTER", 8, 0, 94).with_midi_cc(7))
        .with_footer("38 INPUTS · 8 BUS", "SYSEX F0 54 12 45 · XOR BCC");
    hub.add_column(col1);

    let col2 = MetroColumn::new("da7_eq", "channel eq & dynamics", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::EqDynamics)
        .with_width(360)
        .with_subtitle("CH 06 · 32-BIT INTERNAL DSP")
        .add_param(ParameterDef::new_parametric_eq("da7_eq_curve", "4-Band Parametric EQ", "da7_eq_l", "da7_eq_lm", "da7_eq_hm", "da7_eq_h"))
        .add_param(ParameterDef::new_slider("da7_eq_l", "Low (80 Hz)", -15, 15, -1, Some(" dB")).with_midi_cc(48))
        .add_param(ParameterDef::new_slider("da7_eq_lm", "Low-Mid (350 Hz)", -15, 15, -2, Some(" dB")).with_midi_cc(49))
        .add_param(ParameterDef::new_slider("da7_eq_hm", "High-Mid (2.8 kHz)", -15, 15, 3, Some(" dB")).with_midi_cc(50))
        .add_param(ParameterDef::new_slider("da7_eq_h", "High (10 kHz)", -15, 15, 2, Some(" dB")).with_midi_cc(51))
        .add_param(ParameterDef::new_slider("da7_comp", "Compressor Threshold", -48, 0, -16, Some(" dB")).with_midi_cc(52))
        .with_footer("RAMSA 24-BIT I/O", "44.1 / 48 KHZ");
    hub.add_column(col2);

    let col3 = MetroColumn::new("da7_surr", "6 aux · 5.1 surround", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::AuxMaster)
        .with_width(340)
        .with_subtitle("WU-DA7M BRIDGE · MIDI REMOTE")
        .add_param(ParameterDef::new_slider("da7_aux1", "Aux 1 Send", 0, 127, 68, None).with_midi_cc(80))
        .add_param(ParameterDef::new_slider("da7_aux2", "Aux 2 Send", 0, 127, 54, None).with_midi_cc(81))
        .add_param(ParameterDef::new_slider("da7_lfe", "5.1 Surround LFE", 0, 127, 44, None).with_midi_cc(86))
        .add_param(ParameterDef::new_toggle("da7_remote", "MIDI Remote Layer Active", true))
        .add_param(ParameterDef::new_slider("da7_master", "Stereo Master L/R", -60, 10, 0, Some(" dB")).with_midi_cc(7))
        .with_footer("RAMSA MAX AUTOMATION", "5-PIN DIN MIDI / MMC");
    hub.add_column(col3);

    (hub, theme)
}

/// Roland VG-99 Dual COSM V-Guitar Showcase Hub (GK-13 Modeling, Alt Tuning, D-Beam & Ribbon).
pub fn create_roland_vg99_hub() -> (MetroHub, MetroTheme) {
    let theme = HardwarePaletteResolver::resolve("Roland", "VG-99");
    let mut hub = MetroHub::new("roland vg-99", "dual cosm v-guitar · gk-13", "ROLAND")
        .with_device_class(DeviceClass::GuitarPedal)
        .with_capabilities(SynthCapabilities::guitar_pedal());
    hub.active_patch_name = "P001: DUAL STRAT + GR-300 ANALOG".to_string();

    let col1 = MetroColumn::new("vg99_cosm", "dual cosm a/b", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::PedalEngine)
        .with_width(340)
        .with_subtitle("GK-13 HEXAPHONE · DUAL ENGINE")
        .add_param(ParameterDef::new_segment(
            "vg99_cosm_a",
            "COSM A Guitar Model",
            &["STRAT", "LP", "12-STR", "NYLON"],
            0,
        ))
        .add_param(ParameterDef::new_segment(
            "vg99_cosm_b",
            "COSM B Synth / Model",
            &["GR-300", "BOWED", "SITAR", "WAVE"],
            0,
        ))
        .add_param(ParameterDef::new_slider("vg99_ab_mix", "Channel A / B Balance", 0, 127, 64, None).with_midi_cc(22))
        .add_param(ParameterDef::new_slider("vg99_amp_gain", "COSM A Amp Gain", 0, 127, 58, None).with_midi_cc(24))
        .add_param(ParameterDef::new_slider("vg99_rev", "Master Stereo Reverb", 0, 127, 42, None).with_midi_cc(91))
        .with_footer("DUAL COSM ENGINE", "SYSEX F0 41 10 00 00 24 12");
    hub.add_column(col1);

    let col2 = MetroColumn::new("vg99_tune", "alt tuning & d-beam", &theme.palette.col2, &theme.palette.col2_text)
        .with_pivot(MetroPivotItem::PedalEngine)
        .with_width(320)
        .with_subtitle("PER-STRING POLY PITCH")
        .add_param(ParameterDef::new_segment(
            "vg99_alt_tune",
            "Polyphonic Tuning",
            &["STD", "OPEN G", "DADGAD", "12-STR"],
            1,
        ))
        .add_param(ParameterDef::new_slider("vg99_dbeam", "D-Beam Freeze / Pitch", 0, 127, 0, None).with_midi_cc(16))
        .add_param(ParameterDef::new_slider("vg99_ribbon", "Ribbon Controller Pos", 0, 127, 64, None).with_midi_cc(17))
        .add_param(ParameterDef::new_toggle("vg99_g2m", "Pitch-to-MIDI Out (6-Ch)", true))
        .with_footer("ZERO-LATENCY POLY", "D-BEAM + RIBBON");
    hub.add_column(col2);

    let col3 = MetroColumn::new("vg99_ctrl", "switches & exp", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::FootswitchExp)
        .with_width(320)
        .with_subtitle("FC-300 / GK S1-S2 ASSIGN")
        .add_param(ParameterDef::new_footswitch("vg99_ctl1", "CTL 1 · COSM B SOLO", "#38bdf8", true, "SW 1"))
        .add_param(ParameterDef::new_footswitch("vg99_ctl2", "CTL 2 · D-BEAM FREEZE", "#ef4444", false, "SW 2"))
        .add_param(ParameterDef::new_slider("vg99_exp", "FC-300 Expression Pedal", 0, 127, 100, None).with_midi_cc(11))
        .with_footer("8 ASSIGN SLOTS", "RRC2 / 5-PIN MIDI");
    hub.add_column(col3);

    (hub, theme)
}

/// Akai EWI4000s Virtual Analog Wind Synthesizer Showcase Hub (Breath CC#2, Bite, Glide & Dual VA Engine).
pub fn create_akai_ewi4000s_hub() -> (MetroHub, MetroTheme) {
    let theme = HardwarePaletteResolver::resolve("Akai", "EWI4000S");
    let mut hub = MetroHub::new("akai ewi4000s", "virtual analog wind synth · cc#2", "AKAI")
        .with_device_class(DeviceClass::Synthesizer)
        .with_capabilities(SynthCapabilities::analog_with_effects());
    hub.active_patch_name = "P01: BRECKER ANALOG WIND LEAD".to_string();

    let col1 = MetroColumn::new("ewi_breath", "breath & bite sensors", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::Voice)
        .with_width(330)
        .with_subtitle("CC#2 BREATH · LIP PRESSURE")
        .add_param(ParameterDef::new_segment(
            "ewi_fingering",
            "Fingering Mode",
            &["EWI", "SAX", "FLUTE", "EVI"],
            0,
        ))
        .add_param(ParameterDef::new_slider("ewi_breath", "Breath Sensitivity (CC#2)", 0, 127, 98, None).with_midi_cc(2))
        .add_param(ParameterDef::new_slider("ewi_bite", "Bite Vibrato Depth (CC#1)", 0, 127, 48, None).with_midi_cc(1))
        .add_param(ParameterDef::new_slider("ewi_glide", "Thumb Glide Plate (CC#5)", 0, 127, 30, None).with_midi_cc(5))
        .add_param(ParameterDef::new_toggle("ewi_oct_hold", "Octave Roller Hold / Chord", false))
        .with_footer("8-OCTAVE ROLLERS", "SYSEX F0 47 00 5D");
    hub.add_column(col1);

    let col2 = MetroColumn::new("ewi_va", "dual va osc & filter", &theme.palette.col2, &theme.palette.col2_text)
        .with_pivot(MetroPivotItem::Voice)
        .with_width(330)
        .with_subtitle("2-OSC SAW/TRI/PULSE · DUAL VCF")
        .add_param(ParameterDef::new_slider("ewi_cutoff", "Formant VCF Cutoff", 0, 127, 86, None).with_midi_cc(74))
        .add_param(ParameterDef::new_slider("ewi_res", "VCF Resonance", 0, 127, 42, None).with_midi_cc(71))
        .add_param(ParameterDef::new_slider("ewi_noise", "Breath Air / Noise Mix", 0, 127, 28, None).with_midi_cc(21))
        .add_param(ParameterDef::new_slider("ewi_sub", "Osc 2 Sub-Octave Blend", 0, 127, 54, None).with_midi_cc(22))
        .with_footer("ONBOARD VA ENGINE", "BREATH → FILTER MOD");
    hub.add_column(col2);

    let col3 = MetroColumn::new("ewi_fx", "wind fx & reverb", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::Effects)
        .with_width(310)
        .with_subtitle("CHORUS · DELAY · HALL")
        .add_param(ParameterDef::new_slider("ewi_chorus", "Stereo Ensemble Chorus", 0, 127, 36, None).with_midi_cc(93))
        .add_param(ParameterDef::new_slider("ewi_delay", "Tempo Sync Delay", 0, 127, 24, None).with_midi_cc(94))
        .add_param(ParameterDef::new_slider("ewi_reverb", "Concert Hall Reverb", 0, 127, 44, None).with_midi_cc(91))
        .with_footer("5-PIN DIN MIDI", "100 INTERNAL PATCHES");
    hub.add_column(col3);

    (hub, theme)
}

/// Yamaha Tenori-On (TNR-W / TNR-O) 16x16 LED Matrix Performance Synthesizer Hub.
pub fn create_yamaha_tenori_on_hub() -> (MetroHub, MetroTheme) {
    let theme = HardwarePaletteResolver::resolve("Yamaha", "Tenori-On");
    let mut hub = MetroHub::new("yamaha tenori-on", "16x16 led matrix synth · 6 play modes", "YAMAHA")
        .with_device_class(DeviceClass::Synthesizer)
        .with_capabilities(SynthCapabilities::analog_with_effects());
    hub.active_patch_name = "L01: IWAI CRYSTAL BELL MATRIX".to_string();

    let col1 = MetroColumn::new("tnr_matrix", "16x16 led matrix", &theme.palette.col1, &theme.palette.col1_text)
        .with_pivot(MetroPivotItem::Voice)
        .with_width(340)
        .with_subtitle("256 LED BUTTONS · 16 LAYERS")
        .add_param(ParameterDef::new_segment(
            "tnr_mode",
            "Layer Performance Mode",
            &["SCORE", "RANDOM", "DRAW", "BOUNCE"],
            0,
        ))
        .add_param(ParameterDef::new_slider("tnr_speed", "Loop Speed Division", 0, 127, 64, None).with_midi_cc(17))
        .add_param(ParameterDef::new_slider("tnr_len", "Loop Point (Steps)", 1, 16, 16, None).with_midi_cc(18))
        .add_param(ParameterDef::new_slider("tnr_gate", "Note Gate Length", 0, 127, 68, None).with_midi_cc(72))
        .with_footer("MAGNESIUM CHASSIS", "SYSEX F0 43 73 01");
    hub.add_column(col1);

    let col2 = MetroColumn::new("tnr_awm2", "awm2 voice & filter", &theme.palette.col2, &theme.palette.col2_text)
        .with_pivot(MetroPivotItem::Voice)
        .with_width(320)
        .with_subtitle("253 VOICES · 16-PART MULTI")
        .add_param(ParameterDef::new_slider("tnr_cutoff", "AWM2 Filter Cutoff", 0, 127, 92, None).with_midi_cc(74))
        .add_param(ParameterDef::new_slider("tnr_res", "Filter Resonance", 0, 127, 38, None).with_midi_cc(71))
        .add_param(ParameterDef::new_slider("tnr_pan", "Layer Stereo Pan", 0, 127, 64, None).with_midi_cc(10))
        .add_param(ParameterDef::new_slider("tnr_vol", "Layer Level", 0, 127, 108, None).with_midi_cc(7))
        .with_footer("DUAL LED FACES", "MIDI CLOCK SYNC");
    hub.add_column(col2);

    let col3 = MetroColumn::new("tnr_fx", "spatial fx", &theme.palette.col3, &theme.palette.col3_text)
        .with_pivot(MetroPivotItem::Effects)
        .with_width(300)
        .with_subtitle("MASTER REVERB & CHORUS")
        .add_param(ParameterDef::new_slider("tnr_reverb", "Hall Reverb Send", 0, 127, 54, None).with_midi_cc(91))
        .add_param(ParameterDef::new_slider("tnr_chorus", "Stereo Chorus Send", 0, 127, 32, None).with_midi_cc(93))
        .add_param(ParameterDef::new_toggle("tnr_sync", "External MIDI Clock Slave", true))
        .with_footer("SD CARD PATTERNS", "5-PIN DIN MIDI I/O");
    hub.add_column(col3);

    (hub, theme)
}
