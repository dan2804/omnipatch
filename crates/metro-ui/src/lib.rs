//! # Metro UI Engine
//!
//! A high-performance, cross-platform Windows 8 Metro / Modern UI framework.
//! Features strict 0px border-radius geometry, Segoe UI typographic hierarchies,
//! full-bleed saturated color blocks, interactive live tiles, and capability-driven
//! modular navigation inspired by universal editors.

pub mod icon;
pub mod layout;
pub mod renderer;
pub mod store;
pub mod studio;
pub mod theme;
pub mod widget;
#[cfg(feature = "native")]
pub mod egui_compat;

pub use icon::{SynthGlyph, SynthHardwareGraphic};
pub use layout::{AppBarAction, MetroColumn, MetroHub, MetroPivotItem, MetroTile, SynthCapabilities, TileSize};
pub use renderer::MetroHtmlRenderer;
pub use store::{ParamValue, ParameterStore};
pub use studio::{CatalogEntry, DeviceConnectionStatus, StudioDevice, StudioWorkspace};
pub use theme::{HardwarePaletteResolver, MetroPalette, MetroTheme, VibrancyMode};
pub use widget::{ParameterDef, WidgetType};
#[cfg(feature = "native")]
pub use egui_compat::native_ui;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_juno_106_capabilities_no_arpeggiator_clutter() {
        let (hub, theme) = create_juno_106_hub();
        // Verify that Juno-106 does NOT have arpeggiator or multi-performance
        assert!(!hub.capabilities.has_arpeggiator);
        assert!(!hub.capabilities.has_multi_performance);
        assert!(hub.capabilities.has_effects);

        let active_pivots = hub.capabilities.active_pivots();
        // Should only have Voice, Effects, and Global
        assert_eq!(active_pivots.len(), 3);
        assert!(active_pivots.contains(&MetroPivotItem::Voice));
        assert!(active_pivots.contains(&MetroPivotItem::Effects));
        assert!(active_pivots.contains(&MetroPivotItem::Global));
        assert!(!active_pivots.contains(&MetroPivotItem::Arpeggiator));
        assert!(!active_pivots.contains(&MetroPivotItem::MultiPerformance));

        let html = MetroHtmlRenderer::render_to_html(&hub, &theme);
        assert!(html.contains("voice edit"));
        assert!(html.contains("effects routing"));
        // Ensure "arpeggiator" is completely absent from the pivot navigation!
        assert!(!html.contains("data-pivot-btn=\"arp\""));
        assert!(!html.contains("data-pivot-btn=\"multi\""));
    }

    #[test]
    fn test_triton_workstation_has_all_capabilities() {
        let (hub, theme) = create_triton_hub();
        assert!(hub.capabilities.has_arpeggiator);
        assert!(hub.capabilities.has_multi_performance);

        let active_pivots = hub.capabilities.active_pivots();
        assert_eq!(active_pivots.len(), 6);

        let html = MetroHtmlRenderer::render_to_html(&hub, &theme);
        assert!(html.contains("data-pivot-btn=\"arp\""));
        assert!(html.contains("data-pivot-btn=\"multi\""));
    }

    #[test]
    fn test_hardware_palette_resolver() {
        let juno = HardwarePaletteResolver::resolve("Roland", "Juno-106");
        assert_eq!(juno.id, "roland_juno_106");
        assert_eq!(juno.palette.col1, "#ff5500");

        let tb303 = HardwarePaletteResolver::resolve("Roland", "TB-303");
        assert_eq!(tb303.id, "roland_tb_303");
        assert_eq!(tb303.palette.col1, "#94a3b8");

        let tr808 = HardwarePaletteResolver::resolve("Roland", "TR-808");
        assert_eq!(tr808.id, "roland_tr_808");
        assert_eq!(tr808.palette.col1, "#dc2626");

        let dx7 = HardwarePaletteResolver::resolve("Yamaha", "DX7-II FD");
        assert_eq!(dx7.palette.col1, "#00a499");

        let an1x = HardwarePaletteResolver::resolve("Yamaha", "AN1x");
        assert_eq!(an1x.palette.col1, "#1e40af");

        let ms20 = HardwarePaletteResolver::resolve("Korg", "MS-20");
        assert_eq!(ms20.palette.col1, "#27272a");

        let cz101 = HardwarePaletteResolver::resolve("Casio", "CZ-101");
        assert_eq!(cz101.palette.col1, "#0284c7");
    }

    #[test]
    fn test_synth_hardware_graphic_mapping_and_svg() {
        let juno = SynthHardwareGraphic::for_model("Roland", "Juno-106");
        assert_eq!(juno, SynthHardwareGraphic::RolandJuno106);
        let svg = juno.to_svg(180, 72);
        assert!(svg.contains("JUNO-106"));
        assert!(svg.contains("#ff5500"));

        let tb303 = SynthHardwareGraphic::for_model("Roland", "TB-303");
        assert_eq!(tb303, SynthHardwareGraphic::RolandTb303);
        let svg303 = tb303.to_svg(180, 72);
        assert!(svg303.contains("Bass Line"));

        let tr808 = SynthHardwareGraphic::for_model("Roland", "TR-808");
        assert_eq!(tr808, SynthHardwareGraphic::RolandTr808);
        let svg808 = tr808.to_svg(180, 72);
        assert!(svg808.contains("Rhythm Composer"));
        assert!(svg808.contains("#dc2626"));

        let dx7 = SynthHardwareGraphic::for_model("Yamaha", "DX7-II");
        assert_eq!(dx7, SynthHardwareGraphic::YamahaDx7);
        let svg_dx = dx7.to_svg(180, 72);
        assert!(svg_dx.contains("32 ALGORITHMS"));

        let ms20 = SynthHardwareGraphic::for_model("Korg", "MS-20");
        assert_eq!(ms20, SynthHardwareGraphic::KorgMs20);
        let svg_ms = ms20.to_svg(180, 72);
        assert!(svg_ms.contains("PATCH PANEL"));

        let p5 = SynthHardwareGraphic::for_model("Sequential", "Prophet-5");
        assert_eq!(p5, SynthHardwareGraphic::SequentialProphet5);
        let svg_p5 = p5.to_svg(180, 72);
        assert!(svg_p5.contains("Prophet-5"));
    }

    #[test]
    fn test_studio_workspace_lifecycle() {
        let mut studio = StudioWorkspace::default_studio();
        assert_eq!(studio.device_count(), 6);
        assert_eq!(studio.online_count(), 6);

        // Add a new instrument from the catalog
        let blofeld = StudioDevice::new("blofeld1", "Waldorf", "Blofeld", "USB MIDI 3", "USB MIDI 3", 6, 1)
            .with_alias("Blofeld Desktop")
            .with_status(DeviceConnectionStatus::Online);
        studio.add_device(blofeld);
        assert_eq!(studio.device_count(), 7);

        // Convert to Metro Live Tiles
        let tiles = studio.to_metro_tiles();
        assert_eq!(tiles.len(), 7);
        assert!(tiles.iter().any(|t| t.title.contains("Blofeld")));

        // JSON serialization & round-trip
        let json = studio.to_json().expect("Failed to serialize studio");
        assert!(json.contains("Blofeld Desktop"));
        let restored = StudioWorkspace::from_json(&json).expect("Failed to deserialize studio");
        assert_eq!(restored.device_count(), 7);

        // Remove device
        let removed = studio.remove_device("blofeld1");
        assert!(removed.is_some());
        assert_eq!(studio.device_count(), 6);
    }
}
