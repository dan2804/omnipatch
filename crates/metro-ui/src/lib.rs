//! # Metro UI Engine
//!
//! A high-performance, cross-platform Windows 8 Metro / Modern UI framework.
//! Features strict 0px border-radius geometry, Segoe UI typographic hierarchies,
//! full-bleed saturated color blocks, interactive live tiles, and capability-driven
//! modular navigation backed by a declarative hardware registry and standalone
//! `.svg` + `.json` assets.

pub mod fm_algorithms;
pub mod icon;
pub mod layout;
pub mod librarian_ui;
pub mod midi_bridge;
pub mod profile_hub;
pub mod registry;
pub mod renderer;
pub mod showcase;
pub mod store;
pub mod studio;
pub mod theme;
pub mod widget;
#[cfg(feature = "native")]
pub mod egui_compat;

pub use icon::{SynthGlyph, SynthHardwareGraphic};
pub use layout::{
    AppBarAction, DeviceCapabilities, DeviceClass, MetroColumn, MetroHub, MetroPivotItem,
    MetroTile, SynthCapabilities, TileSize,
};
#[cfg(feature = "native")]
pub use librarian_ui::native_librarian::render_native_librarian;
pub use librarian_ui::{
    category_accent_hex, render_librarian_to_html, seed_librarian_from_registry,
    LibrarianUiAction, LibrarianViewMode, LibrarianViewState,
};
pub use midi_bridge::{EditorMidiEngine, MidiConnectionConfig, MidiDirection, MidiLogEntry};
pub use registry::{HardwareRegistry, HardwareRule, ResolvedHardware};
pub use renderer::MetroHtmlRenderer;
pub use showcase::*;
pub use store::{ParamValue, ParameterStore};
pub use studio::{
    CatalogEntry, DeviceConnectionStatus, StudioDevice, StudioFilter, StudioGroupBy, StudioSection,
    StudioViewMode, StudioWorkspace,
};
pub use theme::{HardwarePaletteResolver, MetroPalette, MetroTheme, ThemeGroup, VibrancyMode};
pub use widget::{ParameterDef, WidgetType};
#[cfg(feature = "native")]
pub use egui_compat::native_ui;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_juno_106_capabilities_no_arpeggiator_clutter() {
        let (hub, theme) = create_juno_106_hub();
        assert!(!hub.capabilities.has_arpeggiator);
        assert!(!hub.capabilities.has_multi_performance);
        assert!(hub.capabilities.has_effects);

        let active_pivots = hub.capabilities.active_pivots();
        assert_eq!(active_pivots.len(), 3);
        assert!(active_pivots.contains(&MetroPivotItem::Voice));
        assert!(active_pivots.contains(&MetroPivotItem::Effects));
        assert!(active_pivots.contains(&MetroPivotItem::Global));
        assert!(!active_pivots.contains(&MetroPivotItem::Arpeggiator));
        assert!(!active_pivots.contains(&MetroPivotItem::MultiPerformance));

        let html = MetroHtmlRenderer::render_to_html(&hub, &theme);
        assert!(html.contains("voice edit"));
        assert!(html.contains("effects routing"));
        assert!(!html.contains("data-pivot-btn=\"arp\""));
        assert!(!html.contains("data-pivot-btn=\"multi\""));
    }

    #[test]
    fn test_triton_workstation_has_all_capabilities() {
        let (hub, theme) = create_triton_hub();
        assert!(hub.capabilities.has_arpeggiator);
        assert!(hub.capabilities.has_multi_performance);
        assert_eq!(hub.capabilities.active_pivots().len(), 6);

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
        assert!(tb303.to_svg(180, 72).contains("Bass Line"));

        let tr808 = SynthHardwareGraphic::for_model("Roland", "TR-808");
        assert_eq!(tr808, SynthHardwareGraphic::RolandTr808);
        let svg808 = tr808.to_svg(180, 72);
        assert!(svg808.contains("Rhythm Composer"));
        assert!(svg808.contains("#dc2626"));

        let dx7 = SynthHardwareGraphic::for_model("Yamaha", "DX7-II");
        assert_eq!(dx7, SynthHardwareGraphic::YamahaDx7);
        assert!(dx7.to_svg(180, 72).contains("32 ALGORITHMS"));

        let ms20 = SynthHardwareGraphic::for_model("Korg", "MS-20");
        assert_eq!(ms20, SynthHardwareGraphic::KorgMs20);
        assert!(ms20.to_svg(180, 72).contains("PATCH PANEL"));

        let p5 = SynthHardwareGraphic::for_model("Sequential", "Prophet-5");
        assert_eq!(p5, SynthHardwareGraphic::SequentialProphet5);
        assert!(p5.to_svg(180, 72).contains("Prophet-5"));
    }

    #[test]
    fn test_studio_workspace_lifecycle() {
        let mut studio = StudioWorkspace::default_studio();
        assert_eq!(studio.device_count(), 6);
        assert_eq!(studio.online_count(), 6);

        let blofeld = StudioDevice::new("blofeld1", "Waldorf", "Blofeld", "USB MIDI 3", "USB MIDI 3", 6, 1)
            .with_alias("Blofeld Desktop")
            .with_status(DeviceConnectionStatus::Online);
        studio.add_device(blofeld);
        assert_eq!(studio.device_count(), 7);

        let tiles = studio.to_metro_tiles();
        assert_eq!(tiles.len(), 7);
        assert!(tiles.iter().any(|t| t.title.contains("Blofeld")));

        let json = studio.to_json().expect("Failed to serialize studio");
        assert!(json.contains("Blofeld Desktop"));
        let restored = StudioWorkspace::from_json(&json).expect("Failed to deserialize studio");
        assert_eq!(restored.device_count(), 7);

        assert!(studio.remove_device("blofeld1").is_some());
        assert_eq!(studio.device_count(), 6);
    }

    #[test]
    fn test_guitar_pedal_rack_fx_and_mixer_support() {
        let (bigsky, bs_theme) = create_strymon_bigsky_hub();
        assert_eq!(bigsky.device_class, DeviceClass::GuitarPedal);
        assert_eq!(bigsky.active_pivot, MetroPivotItem::PedalEngine);
        assert!(!bigsky.capabilities.has_voice_edit);
        assert!(!bigsky.capabilities.has_arpeggiator);
        assert!(bigsky.capabilities.has_pedal_engine);
        assert!(bigsky.capabilities.has_footswitch_exp);
        assert_eq!(bs_theme.palette.col1, "#0057b8");
        assert_eq!(
            SynthHardwareGraphic::for_model("Strymon", "BigSky"),
            SynthHardwareGraphic::StrymonBigSky
        );

        let (h3000, h3k_theme) = create_eventide_h3000_hub();
        assert_eq!(h3000.device_class, DeviceClass::RackEffects);
        assert_eq!(h3000.active_pivot, MetroPivotItem::SignalRouting);
        assert!(h3000.capabilities.has_signal_routing);
        assert!(h3000.capabilities.has_eq_dynamics);
        assert_eq!(h3k_theme.id, "eventide_h3000");
        assert!(SynthHardwareGraphic::EventideH3000.to_svg(180, 72).contains("H3000"));

        let (mixer, mix_theme) = create_yamaha_02r_hub();
        assert_eq!(mixer.device_class, DeviceClass::DigitalMixer);
        assert_eq!(mixer.active_pivot, MetroPivotItem::MixerChannels);
        assert!(mixer.capabilities.has_mixer_channels);
        assert!(mixer.capabilities.has_eq_dynamics);
        assert!(mixer.capabilities.has_aux_master);
        assert_eq!(mix_theme.id, "yamaha_02r");
        assert!(SynthHardwareGraphic::Yamaha02R.to_svg(180, 72).contains("YAMAHA 02R"));

        let rig = StudioWorkspace::full_rig_studio();
        assert_eq!(rig.devices_by_class(DeviceClass::Synthesizer).len(), 1);
        assert_eq!(rig.devices_by_class(DeviceClass::GuitarPedal).len(), 2);
        assert_eq!(rig.devices_by_class(DeviceClass::RackEffects).len(), 2);
        assert_eq!(rig.devices_by_class(DeviceClass::DigitalMixer).len(), 1);

        let bs_html = MetroHtmlRenderer::render_to_html(&bigsky, &bs_theme);
        assert!(bs_html.contains("tone / engine"));
        assert!(bs_html.contains("switches & exp"));
        assert!(!bs_html.contains("voice edit"));

        let mix_html = MetroHtmlRenderer::render_to_html(&mixer, &mix_theme);
        assert!(mix_html.contains("channel strips"));
        assert!(mix_html.contains("eq & dynamics"));
    }

    #[test]
    fn test_yamaha_digital_mixer_family_lineage() {
        let cases = [
            ("03D", "yamaha_03d", SynthHardwareGraphic::Yamaha03D, "YAMAHA 03D"),
            ("01V", "yamaha_01v96", SynthHardwareGraphic::Yamaha01V96, "YAMAHA 01V96"),
            ("01V96", "yamaha_01v96", SynthHardwareGraphic::Yamaha01V96, "YAMAHA 01V96"),
            ("01V96VCM", "yamaha_01v96", SynthHardwareGraphic::Yamaha01V96, "YAMAHA 01V96"),
            ("01V96i", "yamaha_01v96", SynthHardwareGraphic::Yamaha01V96, "YAMAHA 01V96"),
            ("02R", "yamaha_02r", SynthHardwareGraphic::Yamaha02R, "YAMAHA 02R"),
            ("02R V2", "yamaha_02r", SynthHardwareGraphic::Yamaha02R, "YAMAHA 02R"),
            ("02R96", "yamaha_02r96", SynthHardwareGraphic::Yamaha02R96, "02R96VCM"),
            ("02R96VCM", "yamaha_02r96", SynthHardwareGraphic::Yamaha02R96, "02R96VCM"),
            ("DM1000", "yamaha_dm1000", SynthHardwareGraphic::YamahaDm1000, "DM1000VCM"),
            ("DM1000VCM", "yamaha_dm1000", SynthHardwareGraphic::YamahaDm1000, "DM1000VCM"),
            ("DM2000", "yamaha_dm2000", SynthHardwareGraphic::YamahaDm2000, "DM2000VCM"),
            ("DM2000VCM", "yamaha_dm2000", SynthHardwareGraphic::YamahaDm2000, "DM2000VCM"),
        ];

        for (model, expected_theme, expected_graphic, expected_svg_label) in cases {
            assert_eq!(DeviceClass::for_model(model), DeviceClass::DigitalMixer, "model={model}");
            assert_eq!(SynthGlyph::for_model("Yamaha", model), SynthGlyph::DigitalMixer, "model={model}");
            assert_eq!(HardwarePaletteResolver::resolve("Yamaha", model).id, expected_theme, "model={model}");
            let graphic = SynthHardwareGraphic::for_model("Yamaha", model);
            assert_eq!(graphic, expected_graphic, "model={model}");
            assert!(graphic.to_svg(180, 72).contains(expected_svg_label), "model={model}");
        }

        let (dm2k, dm2k_theme) = create_yamaha_dm2000_hub();
        assert_eq!(dm2k.device_class, DeviceClass::DigitalMixer);
        assert_eq!(dm2k_theme.id, "yamaha_dm2000");
        assert_eq!(dm2k.columns.len(), 3);
        let html = MetroHtmlRenderer::render_to_html(&dm2k, &dm2k_theme);
        assert!(html.contains("dm2000vcm"));
        assert!(html.contains("fader layer 1-24"));
    }

    #[test]
    fn test_tascam_digital_mixer_family_lineage() {
        let cases = [
            ("TM-D1000", "tascam_tmd1000", SynthHardwareGraphic::TascamTmD1000, "TM-D1000"),
            ("TM-D4000", "tascam_tmd4000", SynthHardwareGraphic::TascamTmD4000, "TM-D4000"),
            ("DM-24", "tascam_dm24", SynthHardwareGraphic::TascamDm24, "TASCAM DM-24"),
            ("DM-24 V2", "tascam_dm24", SynthHardwareGraphic::TascamDm24, "TASCAM DM-24"),
            ("DM-3200", "tascam_dm3200", SynthHardwareGraphic::TascamDm3200, "TASCAM DM-3200"),
            ("DM-4800", "tascam_dm4800", SynthHardwareGraphic::TascamDm4800, "TASCAM DM-4800"),
            ("TM-D8000", "tascam_tmd8000", SynthHardwareGraphic::TascamTmD8000, "TM-D8000"),
        ];

        for (model, expected_theme, expected_graphic, expected_svg_label) in cases {
            assert_eq!(DeviceClass::for_model(model), DeviceClass::DigitalMixer, "model={model}");
            assert_eq!(SynthGlyph::for_model("Tascam", model), SynthGlyph::DigitalMixer, "model={model}");
            assert_eq!(HardwarePaletteResolver::resolve("Tascam", model).id, expected_theme, "model={model}");
            let graphic = SynthHardwareGraphic::for_model("Tascam", model);
            assert_eq!(graphic, expected_graphic, "model={model}");
            assert!(graphic.to_svg(180, 72).contains(expected_svg_label), "model={model}");
        }

        let (dm48, dm48_theme) = create_tascam_dm4800_hub();
        assert_eq!(dm48.device_class, DeviceClass::DigitalMixer);
        assert_eq!(dm48_theme.id, "tascam_dm4800");
        assert_eq!(dm48.columns.len(), 3);
        let html = MetroHtmlRenderer::render_to_html(&dm48, &dm48_theme);
        assert!(html.contains("tascam dm-4800"));
        assert!(html.contains("fat channel"));
    }

    #[test]
    fn test_roland_digital_mixer_family_lineage() {
        let cases = [
            ("VM-3100", "roland_vm3100", SynthHardwareGraphic::RolandVm3100, "VM-3100PRO"),
            ("VM-3100Pro", "roland_vm3100", SynthHardwareGraphic::RolandVm3100, "VM-3100PRO"),
            ("VM-C7100", "roland_vmc7100", SynthHardwareGraphic::RolandVmC7100, "VM-C7100"),
            ("VM-C7200", "roland_vmc7200", SynthHardwareGraphic::RolandVmC7200, "VM-C7200"),
            ("VS-1680", "roland_vs1680", SynthHardwareGraphic::RolandVs1680, "ROLAND VS-1680"),
            ("VS-2480", "roland_vs2480", SynthHardwareGraphic::RolandVs2480, "VS-2480"),
            ("M-300", "roland_m480", SynthHardwareGraphic::RolandM480, "M-480 V-MIXER"),
            ("M-400", "roland_m480", SynthHardwareGraphic::RolandM480, "M-480 V-MIXER"),
            ("M-480", "roland_m480", SynthHardwareGraphic::RolandM480, "M-480 V-MIXER"),
        ];

        for (model, expected_theme, expected_graphic, expected_svg_label) in cases {
            assert_eq!(DeviceClass::for_model(model), DeviceClass::DigitalMixer, "model={model}");
            assert_eq!(SynthGlyph::for_model("Roland", model), SynthGlyph::DigitalMixer, "model={model}");
            assert_eq!(HardwarePaletteResolver::resolve("Roland", model).id, expected_theme, "model={model}");
            let graphic = SynthHardwareGraphic::for_model("Roland", model);
            assert_eq!(graphic, expected_graphic, "model={model}");
            assert!(graphic.to_svg(180, 72).contains(expected_svg_label), "model={model}");
        }

        let (vm72, vm72_theme) = create_roland_vmc7200_hub();
        assert_eq!(vm72.device_class, DeviceClass::DigitalMixer);
        assert_eq!(vm72_theme.id, "roland_vmc7200");
        assert_eq!(vm72.columns.len(), 3);
        let html = MetroHtmlRenderer::render_to_html(&vm72, &vm72_theme);
        assert!(html.contains("roland vm-c7200"));
        assert!(html.contains("cosm mic"));
    }

    #[test]
    fn test_mackie_and_panasonic_digital_mixers() {
        let cases = [
            ("Mackie", "d8b", "mackie_d8b", SynthHardwareGraphic::MackieD8b, "MACKIE d8b"),
            ("Mackie", "d8b V5", "mackie_d8b", SynthHardwareGraphic::MackieD8b, "MACKIE d8b"),
            ("Mackie", "DXB", "mackie_dxb", SynthHardwareGraphic::MackieDxb, "MACKIE DXB"),
            ("Mackie", "TT24", "mackie_tt24", SynthHardwareGraphic::MackieTt24, "MACKIE TT24"),
            ("Panasonic", "WR-DA7", "panasonic_wrda7", SynthHardwareGraphic::PanasonicWrDa7, "RAMSA WR-DA7"),
            ("Panasonic", "WR-DA7 MkII", "panasonic_wrda7", SynthHardwareGraphic::PanasonicWrDa7, "RAMSA WR-DA7"),
        ];

        for (mfg, model, expected_theme, expected_graphic, expected_svg_label) in cases {
            assert_eq!(DeviceClass::for_model(model), DeviceClass::DigitalMixer, "model={model}");
            assert_eq!(SynthGlyph::for_model(mfg, model), SynthGlyph::DigitalMixer, "model={model}");
            assert_eq!(HardwarePaletteResolver::resolve(mfg, model).id, expected_theme, "model={model}");
            let graphic = SynthHardwareGraphic::for_model(mfg, model);
            assert_eq!(graphic, expected_graphic, "model={model}");
            assert!(graphic.to_svg(180, 72).contains(expected_svg_label), "model={model}");
        }

        let (d8b, d8b_theme) = create_mackie_d8b_hub();
        assert_eq!(d8b.device_class, DeviceClass::DigitalMixer);
        assert_eq!(d8b_theme.id, "mackie_d8b");
        assert!(MetroHtmlRenderer::render_to_html(&d8b, &d8b_theme).contains("mackie d8b v5"));

        let (da7, da7_theme) = create_panasonic_wrda7_hub();
        assert_eq!(da7.device_class, DeviceClass::DigitalMixer);
        assert_eq!(da7_theme.id, "panasonic_wrda7");
        assert!(MetroHtmlRenderer::render_to_html(&da7, &da7_theme).contains("panasonic wr-da7 mkii"));
    }

    #[test]
    fn test_declarative_assets_and_registry_integrity() {
        // Every rule in hardware_registry.json must resolve to a valid built-in theme and valid SVG
        let themes = MetroTheme::all_builtin();
        assert_eq!(themes.len(), 121, "Expected 121 built-in hardware themes");

        for rule in HardwareRegistry::rules() {
            assert!(
                themes.contains_key(&rule.theme_id),
                "Registry rule '{}' references unknown theme '{}'",
                rule.id,
                rule.theme_id
            );
            let svg = rule.graphic.to_svg(180, 72);
            assert!(
                svg.starts_with("<svg") && svg.contains("viewBox=\"0 0 180 72\""),
                "Invalid SVG for graphic {:?} in rule '{}'",
                rule.graphic,
                rule.id
            );
        }
    }

    #[test]
    fn test_scalable_studio_grouping_filtering_and_html_export() {
        let studio = StudioWorkspace::pro_rig_studio();
        assert_eq!(studio.device_count(), 16);
        assert_eq!(studio.port_count(), 5);
        assert_eq!(studio.status_counts(), (14, 1, 1));

        // 1. Group by category (Digital Mixers, Synthesizers, Drum Machines, Guitar Pedalboard, Outboard Rack FX)
        let by_cat = studio.filtered_sections(&StudioFilter::default());
        assert_eq!(by_cat.len(), 5);
        assert_eq!(by_cat[0].title, "DIGITAL MIXERS");
        assert_eq!(by_cat[0].devices.len(), 3);
        assert_eq!(by_cat[1].title, "SYNTHESIZERS");
        assert_eq!(by_cat[1].devices.len(), 7);

        // 2. Group by MIDI port with deterministic channel sorting
        let by_port = studio.filtered_sections(&StudioFilter {
            group_by: StudioGroupBy::ByMidiPort,
            view_mode: StudioViewMode::RackStrips,
            ..Default::default()
        });
        assert_eq!(by_port.len(), 5);
        for sec in &by_port {
            let channels: Vec<u8> = sec.devices.iter().map(|d| d.midi_channel).collect();
            let mut sorted = channels.clone();
            sorted.sort();
            assert_eq!(channels, sorted, "Port '{}' channels should be sorted", sec.title);
        }

        // 3. Free-text channel search ("ch 10" -> TR-808) & model search ("DM2000")
        let ch10 = studio.filtered_sections(&StudioFilter {
            query: "ch 10".to_string(),
            group_by: StudioGroupBy::Flat,
            ..Default::default()
        });
        assert_eq!(ch10.len(), 1);
        assert_eq!(ch10[0].devices.len(), 1);
        assert_eq!(ch10[0].devices[0].model, "TR-808");

        // 4. Class filter (DigitalMixer -> 3 mixers)
        let mixers = studio.filtered_sections(&StudioFilter {
            class_filter: Some(DeviceClass::DigitalMixer),
            ..Default::default()
        });
        assert_eq!(mixers.len(), 1);
        assert_eq!(mixers[0].devices.len(), 3);

        // 5. Offline HTML export renders scalable workspace
        let html = MetroHtmlRenderer::render_studio_to_html(&studio, &MetroTheme::juno_106());
        assert!(html.contains("id=\"metro-studio-workspace\""));
        assert!(html.contains("Rack Strips"));
        assert!(html.contains("Yamaha DM2000VCM"));
        assert!(html.contains("Strymon BigSky"));

        // 6. Offline MIDI Patchbay HTML export renders multi-hub routing matrix
        let mut router = omnipatch_midi::MidiRouter::demo_studio_patchbay();
        let _ = router.process_incoming("in_master_kb", &[0x90, 60, 108]);
        let patchbay_html = MetroHtmlRenderer::render_patchbay_to_html(&router, &MetroTheme::juno_106());
        assert!(patchbay_html.contains("id=\"metro-midi-patchbay\""));
        assert!(patchbay_html.contains("Emagic Unitor8"));
        assert!(patchbay_html.contains("iConnectivity mioXL"));
        assert!(patchbay_html.contains("CME U6MIDI Pro"));
        assert!(patchbay_html.contains("Yamaha MU100 To-Host"));
    }

    #[test]
    fn test_grouped_builtin_themes_and_dropdown_renderer() {
        use std::collections::HashSet;

        let grouped = MetroTheme::grouped_builtin();
        assert_eq!(grouped.len(), 3, "Expected 3 deterministic theme groups");
        assert_eq!(grouped[0].0, ThemeGroup::SynthsAndDrums);
        assert_eq!(grouped[1].0, ThemeGroup::PedalsAndRackFx);
        assert_eq!(grouped[2].0, ThemeGroup::DigitalMixers);

        let mut seen = HashSet::new();
        for (_, list) in grouped {
            assert!(!list.is_empty());
            for t in list {
                assert!(seen.insert(t.id.clone()), "Duplicate theme id '{}'", t.id);
            }
        }
        assert_eq!(seen.len(), MetroTheme::all_builtin().len());
        assert_eq!(seen.len(), 121);

        let (hub, theme) = create_juno_106_hub();
        let html = MetroHtmlRenderer::render_to_html(&hub, &theme);
        assert!(html.contains("id=\"metro-theme-dropdown\""));
        assert!(html.contains("HARDWARE THEMES"));
        assert!(html.contains("yamaha_dm2000"));
        assert!(html.contains("strymon_bigsky"));
        assert!(html.contains("roland_vg99"));
        assert!(html.contains("casio_pg380"));
    }

    #[test]
    fn test_vguitar_boss_gk_and_classic_midi_guitars() {
        let cases = [
            ("Roland", "VG-8", "roland_vg8", SynthHardwareGraphic::RolandVg8, "VG-8EX"),
            ("Roland", "VG-8EX", "roland_vg8", SynthHardwareGraphic::RolandVg8, "VG-8EX"),
            ("Roland", "VG-88", "roland_vg88", SynthHardwareGraphic::RolandVg88, "VG-88"),
            ("Roland", "VG-88 V2", "roland_vg88", SynthHardwareGraphic::RolandVg88, "VG-88"),
            ("Roland", "VG-99", "roland_vg99", SynthHardwareGraphic::RolandVg99, "D-BEAM"),
            ("Roland", "VB-99", "roland_vb99", SynthHardwareGraphic::RolandVb99, "V-BASS"),
            ("Roland", "GR-55", "roland_gr55", SynthHardwareGraphic::RolandGr55, "GR-55"),
            ("Roland", "GR-700", "roland_gr55", SynthHardwareGraphic::RolandGr55, "GR-55"),
            ("Boss", "GP-10", "boss_gp10", SynthHardwareGraphic::BossGp10, "GP-10"),
            ("Boss", "SY-1000", "boss_sy1000", SynthHardwareGraphic::BossSy1000, "SY-1000"),
            ("Boss", "VG-800", "boss_sy1000", SynthHardwareGraphic::BossSy1000, "VG-800"),
            ("Boss", "GM-800", "boss_gm800", SynthHardwareGraphic::BossGm800, "ZEN-CORE"),
            ("Yamaha", "G10C", "yamaha_g10c", SynthHardwareGraphic::YamahaG10c, "G10C"),
            ("Casio", "PG-380", "casio_pg380", SynthHardwareGraphic::CasioPg380, "PG-380"),
            ("Casio", "MG-510", "casio_pg380", SynthHardwareGraphic::CasioPg380, "PG-380"),
            ("Casio", "DG-20", "casio_dg20", SynthHardwareGraphic::CasioDg20, "DG-20"),
            ("Korg", "Z3", "korg_z3", SynthHardwareGraphic::KorgZ3, "KORG Z3"),
            ("Axon", "AX-100 MkII", "axon_ax100", SynthHardwareGraphic::AxonAx100, "AX-100"),
        ];

        for (mfg, model, expected_theme, expected_graphic, expected_svg_label) in cases {
            assert_eq!(
                HardwareRegistry::resolve(mfg, model, "").device_class,
                DeviceClass::GuitarPedal,
                "model={model}"
            );
            assert_eq!(SynthGlyph::for_model(mfg, model), SynthGlyph::GuitarPedal, "model={model}");
            assert_eq!(HardwarePaletteResolver::resolve(mfg, model).id, expected_theme, "model={model}");
            let graphic = SynthHardwareGraphic::for_model(mfg, model);
            assert_eq!(graphic, expected_graphic, "model={model}");
            assert!(graphic.to_svg(180, 72).contains(expected_svg_label), "model={model}");
        }

        let (vg99, vg99_theme) = create_roland_vg99_hub();
        assert_eq!(vg99.device_class, DeviceClass::GuitarPedal);
        assert_eq!(vg99_theme.id, "roland_vg99");
        let html = MetroHtmlRenderer::render_to_html(&vg99, &vg99_theme);
        assert!(html.contains("roland vg-99"));
        assert!(html.contains("dual cosm"));
    }

    #[test]
    fn test_boss_500_and_boutique_midi_pedals() {
        let cases = [
            ("Boss", "DD-500", "boss_500_series", SynthHardwareGraphic::Boss500Series, "500"),
            ("Boss", "MD-500", "boss_500_series", SynthHardwareGraphic::Boss500Series, "500"),
            ("Boss", "RV-500", "boss_500_series", SynthHardwareGraphic::Boss500Series, "500"),
            ("Boss", "GT-1000", "boss_gt1000", SynthHardwareGraphic::BossGt1000, "GT-1000"),
            ("Boss", "GT-1000CORE", "boss_gt1000", SynthHardwareGraphic::BossGt1000, "GT-1000"),
            ("Boss", "ES-8", "boss_es8", SynthHardwareGraphic::BossEs8, "ES-8"),
            ("Strymon", "BigSky MX", "strymon_bigsky", SynthHardwareGraphic::StrymonBigSky, "BigSky"),
            ("Strymon", "TimeLine", "strymon_timeline", SynthHardwareGraphic::StrymonTimeline, "TIMELINE"),
            ("Strymon", "Volante", "strymon_timeline", SynthHardwareGraphic::StrymonTimeline, "TIMELINE"),
            ("Strymon", "NightSky", "strymon_nightsky", SynthHardwareGraphic::StrymonNightSky, "NIGHTSKY"),
            ("Eventide", "H90", "eventide_h90", SynthHardwareGraphic::EventideH90, "H90"),
            ("Eventide", "H9 Max", "eventide_h90", SynthHardwareGraphic::EventideH90, "H90"),
            ("Chase Bliss", "MOOD MKII", "chase_bliss_mood", SynthHardwareGraphic::ChaseBlissMood, "MOOD"),
            ("Chase Bliss", "Preamp MKII", "chase_bliss_cxm1978", SynthHardwareGraphic::ChaseBlissCxm1978, "CXM"),
            ("Line 6", "HX Stomp", "line6_hx_stomp", SynthHardwareGraphic::Line6HxStomp, "HX STOMP"),
            ("Line 6", "Helix Floor", "line6_helix_floor", SynthHardwareGraphic::Line6HelixFloor, "HELIX"),
            ("Meris", "LVX", "meris_lvx", SynthHardwareGraphic::MerisLvx, "LVX"),
            ("Meris", "MercuryX", "meris_lvx", SynthHardwareGraphic::MerisLvx, "MercuryX"),
            ("Source Audio", "Ventris", "strymon_bigsky", SynthHardwareGraphic::StrymonBigSky, "BigSky"),
            ("Empress Effects", "ZOIA", "empress_zoia", SynthHardwareGraphic::EmpressZoia, "ZOIA"),
            ("Hologram Electronics", "Microcosm", "hologram_microcosm", SynthHardwareGraphic::HologramMicrocosm, "MICROCOSM"),
        ];

        for (mfg, model, expected_theme, expected_graphic, expected_svg_label) in cases {
            assert_eq!(
                HardwareRegistry::resolve(mfg, model, "").device_class,
                DeviceClass::GuitarPedal,
                "model={model}"
            );
            assert_eq!(SynthGlyph::for_model(mfg, model), SynthGlyph::GuitarPedal, "model={model}");
            assert_eq!(HardwarePaletteResolver::resolve(mfg, model).id, expected_theme, "model={model}");
            let graphic = SynthHardwareGraphic::for_model(mfg, model);
            assert_eq!(graphic, expected_graphic, "model={model}");
            assert!(graphic.to_svg(180, 72).contains(expected_svg_label), "model={model}");
        }
    }

    #[test]
    fn test_midi_wind_controllers_and_synths() {
        let cases = [
            ("Akai", "EWI1000 / EWV2000", "akai_ewi4000s", SynthHardwareGraphic::AkaiEwi4000s, "EWI4000s"),
            ("Akai", "EWI3020m", "akai_ewi4000s", SynthHardwareGraphic::AkaiEwi4000s, "EWI4000s"),
            ("Akai", "EWI4000S", "akai_ewi4000s", SynthHardwareGraphic::AkaiEwi4000s, "EWI4000s"),
            ("Akai", "EWI5000", "akai_ewi5000", SynthHardwareGraphic::AkaiEwi5000, "EWI5000"),
            ("Akai", "EWI Solo", "akai_ewi5000", SynthHardwareGraphic::AkaiEwi5000, "SOLO"),
            ("Yamaha", "WX7", "yamaha_wx5", SynthHardwareGraphic::YamahaWx5, "WX5"),
            ("Yamaha", "WX11", "yamaha_wx5", SynthHardwareGraphic::YamahaWx5, "WX5"),
            ("Yamaha", "WX5", "yamaha_wx5", SynthHardwareGraphic::YamahaWx5, "WX5"),
            ("Yamaha", "VL70-m", "yamaha_vl70m", SynthHardwareGraphic::YamahaVl70m, "VL70-m"),
            ("Yamaha", "YDS-150", "yamaha_yds150", SynthHardwareGraphic::YamahaYds150, "YDS-150"),
            ("Roland", "Aerophone AE-10", "roland_ae30_pro", SynthHardwareGraphic::RolandAe30Pro, "Aerophone"),
            ("Roland", "Aerophone AE-20", "roland_ae30_pro", SynthHardwareGraphic::RolandAe30Pro, "Aerophone"),
            ("Roland", "Aerophone Pro AE-30", "roland_ae30_pro", SynthHardwareGraphic::RolandAe30Pro, "AE-30"),
            ("Casio", "DH-100", "casio_dh100", SynthHardwareGraphic::CasioDh100, "DH-100"),
            ("Berglund Instruments", "NuEVI", "berglund_nuevi", SynthHardwareGraphic::BerglundNuevi, "NuEVI"),
            ("Berglund Instruments", "NuRAD", "berglund_nurad", SynthHardwareGraphic::BerglundNurad, "NuRAD"),
        ];

        for (mfg, model, expected_theme, expected_graphic, expected_svg_label) in cases {
            assert_eq!(HardwarePaletteResolver::resolve(mfg, model).id, expected_theme, "model={model}");
            let graphic = SynthHardwareGraphic::for_model(mfg, model);
            assert_eq!(graphic, expected_graphic, "model={model}");
            assert!(graphic.to_svg(180, 72).contains(expected_svg_label), "model={model}");
        }

        let (ewi, ewi_theme) = create_akai_ewi4000s_hub();
        assert_eq!(ewi_theme.id, "akai_ewi4000s");
        let html = MetroHtmlRenderer::render_to_html(&ewi, &ewi_theme);
        assert!(html.contains("akai ewi4000s"));
        assert!(html.contains("breath & bite sensors"));
    }

    #[test]
    fn test_weird_and_expressive_midi_instruments() {
        let cases = [
            ("Yamaha", "Tenori-On", "yamaha_tenori_on", SynthHardwareGraphic::YamahaTenoriOn, "TENORI-ON"),
            ("Buchla", "Thunder", "buchla_thunder", SynthHardwareGraphic::BuchlaThunder, "THUNDER"),
            ("Buchla", "Lightning II", "buchla_lightning2", SynthHardwareGraphic::BuchlaLightning2, "LIGHTNING II"),
            ("Haken Audio", "Continuum Fingerboard", "haken_continuum", SynthHardwareGraphic::HakenContinuum, "CONTINUUM"),
            ("Roger Linn Design", "LinnStrument", "roger_linn_linnstrument", SynthHardwareGraphic::RogerLinnLinnstrument, "LINNSTRUMENT"),
            ("ROLI", "Seaboard RISE", "roli_seaboard", SynthHardwareGraphic::RoliSeaboard, "SEABOARD"),
            ("ROLI", "Seaboard GRAND", "roli_seaboard", SynthHardwareGraphic::RoliSeaboard, "SEABOARD"),
            ("Snyderphonics", "Manta", "snyderphonics_manta", SynthHardwareGraphic::SnyderphonicsManta, "MANTA"),
            ("Expressive E", "Osmose", "expressive_e_osmose", SynthHardwareGraphic::ExpressiveEOsmose, "OSMOSE"),
            ("Roland", "HandSonic HPD-15", "roland_handsonic", SynthHardwareGraphic::RolandHandsonic, "HANDSONIC"),
            ("Roland", "HandSonic HPD-20", "roland_handsonic", SynthHardwareGraphic::RolandHandsonic, "HANDSONIC"),
            ("Roland", "Octapad PAD-8", "roland_octapad", SynthHardwareGraphic::RolandOctapad, "OCTAPAD"),
            ("Roland", "PAD-80", "roland_octapad", SynthHardwareGraphic::RolandOctapad, "OCTAPAD"),
            ("Roland", "Octapad SPD-30", "roland_octapad", SynthHardwareGraphic::RolandOctapad, "OCTAPAD"),
            ("Alternate Mode", "MalletKAT Pro", "alternate_mode_malletkat", SynthHardwareGraphic::AlternateModeMalletkat, "MALLETKAT"),
            ("Alternate Mode", "MalletKAT Grand", "alternate_mode_malletkat", SynthHardwareGraphic::AlternateModeMalletkat, "MALLETKAT"),
            ("Zendrum", "ZX", "zendrum_zx", SynthHardwareGraphic::ZendrumZx, "ZENDRUM ZX"),
            ("Yamaha", "DTX-MULTI 12", "yamaha_dtx_multi12", SynthHardwareGraphic::YamahaDtxMulti12, "DTX-MULTI 12"),
            ("Roland", "V-Accordion FR-8x", "roland_v_accordion", SynthHardwareGraphic::RolandVAccordion, "V-ACCORDION"),
            ("Roland", "V-Accordion FR-4x", "roland_v_accordion", SynthHardwareGraphic::RolandVAccordion, "V-ACCORDION"),
            ("Suzuki", "Omnichord OM-200M", "suzuki_omnichord", SynthHardwareGraphic::SuzukiOmnichord, "OMNICHORD"),
            ("Suzuki", "QChord QC-1", "suzuki_omnichord", SynthHardwareGraphic::SuzukiOmnichord, "QCHORD"),
            ("Eigenlabs", "Eigenharp Alpha", "eigenlabs_eigenharp", SynthHardwareGraphic::EigenlabsEigenharp, "EIGENHARP"),
            ("Yamaha", "Miburi", "yamaha_miburi", SynthHardwareGraphic::YamahaMiburi, "MIBURI"),
            ("Artiphon", "Instrument 1", "artiphon_instrument1", SynthHardwareGraphic::ArtiphonInstrument1, "INSTRUMENT 1"),
            ("Moog", "Theremini", "moog_theremini", SynthHardwareGraphic::MoogTheremini, "THEREMINI"),
            ("Korg", "Kaoss Pad KP3+", "korg_kaoss_pad", SynthHardwareGraphic::KorgKaossPad, "KAOSS KP3+"),
            ("Korg", "Kaossilator Pro", "korg_kaoss_pad", SynthHardwareGraphic::KorgKaossPad, "KAOSS KP3+"),
            ("Roland", "PK-5A", "roland_pk5a", SynthHardwareGraphic::RolandPk5a, "PK-5A"),
            ("Keith McMillen", "12 Step", "keith_mcmillen_12step", SynthHardwareGraphic::KeithMcMillen12Step, "12 STEP"),
            ("Yamaha", "KX5", "yamaha_kx5", SynthHardwareGraphic::YamahaKx5, "KX5"),
            ("Yamaha", "SHS-10", "yamaha_shs10", SynthHardwareGraphic::YamahaShs10, "SHS-10"),
            ("Roland", "AX-1", "roland_ax_edge", SynthHardwareGraphic::RolandAxEdge, "AX-EDGE"),
            ("Roland", "AX-7", "roland_ax_edge", SynthHardwareGraphic::RolandAxEdge, "AX-EDGE"),
            ("Roland", "AX-Synth", "roland_ax_edge", SynthHardwareGraphic::RolandAxEdge, "AX-EDGE"),
            ("Roland", "AX-Edge", "roland_ax_edge", SynthHardwareGraphic::RolandAxEdge, "AX-EDGE"),
            ("Korg", "RK-100S", "korg_rk100s", SynthHardwareGraphic::KorgRk100s, "RK-100S"),
        ];

        for (mfg, model, expected_theme, expected_graphic, expected_svg_label) in cases {
            assert_eq!(HardwarePaletteResolver::resolve(mfg, model).id, expected_theme, "model={model}");
            let graphic = SynthHardwareGraphic::for_model(mfg, model);
            assert_eq!(graphic, expected_graphic, "model={model}");
            assert!(graphic.to_svg(180, 72).contains(expected_svg_label), "model={model}");
        }

        // Guard against regressions on existing hardware models
        assert_eq!(HardwarePaletteResolver::resolve("E-MU", "PK-6").id, "emu_orbit_3");
        assert_eq!(HardwarePaletteResolver::resolve("Axon", "AX-100 MkII").id, "axon_ax100");
        assert_eq!(HardwarePaletteResolver::resolve("Moog", "Minimoog Voyager").id, "moog_minimoog");

        let (tnr, tnr_theme) = create_yamaha_tenori_on_hub();
        assert_eq!(tnr_theme.id, "yamaha_tenori_on");
        let html = MetroHtmlRenderer::render_to_html(&tnr, &tnr_theme);
        assert!(html.contains("yamaha tenori-on"));
        assert!(html.contains("16x16 led matrix"));
    }

    #[test]
    fn test_per_device_icon_autodiscovery() {
        assert!(SynthHardwareGraphic::custom_device_icon_count() >= 976);
        for (mfg, model, needle) in [
            ("Roland", "VG-99", "V-GUITAR"),
            ("Roland", "VB-99", "V-BASS"),
            ("Yamaha", "YDS-150", "YDS-150"),
            ("Elektron", "Digitakt", "Digitakt"),
            ("Elektron", "Digitone", "Digitone"),
            ("Elektron", "Syntakt", "Syntakt"),
            ("Elektron", "Octatrack", "Octatrack"),
            ("Elektron", "Analog Four", "Analog Four"),
            ("Elektron", "Analog Rytm", "Analog Rytm"),
            ("Elektron", "Machinedrum", "MACHINEDRUM"),
            ("Elektron", "Monomachine", "MONOMACHINE"),
            ("Elektron", "Analog Keys", "KEYS"),
            ("Arturia", "MicroFreak", "FREAK"),
            ("Arturia", "MiniFreak", "MINIFREAK"),
            ("Arturia", "MiniBrute", "MINIBRUTE"),
            ("Arturia", "MiniBrute 2", "MINIBRUTE 2"),
            ("Arturia", "DrumBrute", "DRUMBRUTE"),
            ("Arturia", "MatrixBrute", "MATRIXBRUTE"),
            ("Arturia", "PolyBrute", "POLYBRUTE"),
            ("Arturia", "PolyBrute 12", "POLYBRUTE 12"),
            ("Access", "Virus A", "VIRUS"),
            ("Access Music GmbH", "Access Virus A", "VIRUS"),
            ("Access", "Virus B", "VIRUS b"),
            ("Access", "Virus C", "VIRUS C"),
            ("Access", "Virus Indigo", "Indigo"),
            ("Access", "Virus KB", "VIRUS"),
            ("Access", "Virus KC", "VIRUS KC"),
            ("Access", "Virus Rack XL", "RACK XL"),
            ("Access", "Virus TI", "VIRUS | TI"),
            ("Oberheim", "Cyclone", "yclone"),
            ("Oberheim", "Matrix-1000", "Matrix-1000"),
            ("Oberheim", "Matrix-12", "Matrix-12"),
            ("Oberheim", "Matrix-6", "Matrix-6"),
            ("Oberheim", "OB-12", "OB·12"),
            ("Oberheim", "OB-8", "OB-8"),
            ("Oberheim", "OB-Mx", "OB·Mx"),
            ("Oberheim", "OB-X8", "OB-X8"),
            ("Oberheim", "OB-Xk", "Xk"),
            ("Oberheim", "Xpander", "Xpander"),
            ("Novation", "Bass Station", "BASS STATION"),
            ("Novation", "Bass Station 2", "BASS STATION II"),
            ("Novation", "Circuit", "CIRCUIT"),
            ("Novation", "Circuit Tracks", "CIRCUIT TRACKS"),
            ("Novation", "K-Station", "K-STATION"),
            ("Novation", "KS4", "KS4"),
            ("Novation", "KS-Rack", "KSrack"),
            ("Novation", "MiniNova", "MININOVA"),
            ("Novation", "Nova", "NOVA"),
            ("Novation", "Peak", "PEAK"),
            ("Novation", "Summit", "SUMMIT"),
            ("Novation", "Supernova 2", "SUPERNOVA II"),
            ("Novation", "SN2 Pro-X Kbd", "PRO-X"),
            ("Novation", "SN2 Pro-X Rack", "SUPERNOVA II"),
            ("Kurzweil", "Forte", "Forte"),
            ("Kurzweil", "K150", "150"),
            ("Kurzweil", "K1000", "K1000"),
            ("Kurzweil", "K2000", "K2000"),
            ("Kurzweil", "K2500", "K2500"),
            ("Kurzweil", "K2600", "K2600"),
            ("Kurzweil", "K2700", "K2700"),
            ("Kurzweil", "PC2R", "PC2R"),
            ("Kurzweil", "PC3", "PC3"),
            ("Waldorf", "4-Pole", "4pole"),
            ("Waldorf", "Blofeld", "blofeld"),
            ("Waldorf", "Kyra", "KYRA"),
            ("Waldorf", "M", ">M<"),
            ("Waldorf", "Micro Q", ">Q<"),
            ("Waldorf", "Microwave 1", "WAVE"),
            ("Waldorf", "Microwave 2", "Microwave II"),
            ("Waldorf", "Microwave XT", ">XT<"),
            ("Waldorf", "Pulse", "Pulse"),
            ("Waldorf", "Pulse 2", "pulse 2"),
            ("Waldorf", "Q", ">Q<"),
            ("Waldorf", "Quantum Iridium", "Quantum"),
            ("Waldorf", "Rocket", "rocket"),
            ("Waldorf", "Streichfett", "streichfett"),
            ("Waldorf", "STVC", "STVC"),
            ("Waldorf", "Waldorf Wave", "Wave"),
            ("Waldorf", "Zarenbourg", "Zarenbourg"),
            ("Moog", "Grandmother", "GRANDMOTHER"),
            ("Moog", "Matriarch", "MATRIARCH"),
            ("Moog", "Little Phatty", "Little Phatty"),
            ("Moog", "Slim Phatty", "Slim Phatty"),
            ("Moog", "Memorymoog", "memorymoog"),
            ("Moog", "Minimoog D", "Model D"),
            ("Moog", "Minimoog Voyager", "VOYAGER"),
            ("Moog", "Minitaur", "MINITAUR"),
            ("Moog", "Sirin", "SIRIN"),
            ("Moog", "Moog One", "Moog One"),
            ("Moog", "One CC", "ONE CC"),
            ("Moog", "Moog Prodigy", "PRODIGY"),
            ("Moog", "Moog Source", "Source"),
            ("Moog", "Mother-32", "MOTHER-32"),
            ("Moog", "Subharmonicon", "SUBHARMONICON"),
            ("Moog", "Sub Phatty", "SUB PHATTY"),
            ("Moog", "Sub 37", "SUB 37"),
            ("Moog", "Subsequent 37", "SUBSEQUENT 37"),
            ("Moog", "Theremini", "Theremini"),
            ("Line 6", "Bass POD Pro", "BASS POD"),
            ("Line 6", "Echo Pro", "ECHO"),
            ("Line 6", "Filter Pro", "FILTER"),
            ("Line 6", "Floor POD Plus", "FLOOR"),
            ("Line 6", "Guitar POD (V.1)", "POD"),
            ("Line 6", "Guitar POD (V.2)", "2.0"),
            ("Line 6", "Helix Floor", "EXP 1/2"),
            ("Line 6", "HX Stomp", "HX STOMP"),
            ("Line 6", "Mod Pro", "MOD"),
            ("Line 6", "Pocket POD", "pocket POD"),
            ("Line 6", "POD Pro", "POD PRO"),
            ("Line 6", "POD (V.2)", "V 2.0"),
            ("Line 6", "POD XT Pro", "PODxt"),
            // Mega-Batch 10A — Lexicon (8/8)
            ("Lexicon", "Lexicon 300L", "300L"),
            ("Lexicon", "Lexicon LXP-1 / LXP-5", "LXP-1"),
            ("Lexicon", "LXP-5", "LXP-5"),
            ("Lexicon", "Lexicon MPX-1", "250"),
            ("Lexicon", "Lexicon PCM70", "PCM 70"),
            ("Lexicon", "Lexicon PCM80", "PCM 80"),
            ("Lexicon", "Lexicon PCM90", "PCM 90"),
            ("Lexicon", "Reflex", "Reflex"),
            // Mega-Batch 10B — Sequential (27/27)
            ("Sequential", "Drumtraks", "drumtraks"),
            ("Sequential", "Dave Smith Instruments Evolver", "evolver"),
            ("Sequential", "MAX", "MAX"),
            ("Sequential", "Dave Smith Instruments Mopho / Tetra", "Mopho"),
            ("Sequential", "MultiTrak", "MULTITRAK"),
            ("Sequential", "Dave Smith Instruments / Sequential OB-6", "#5C8BB8"),
            ("Sequential", "Dave Smith Instruments Poly Evolver PEK / PER", "POLY"),
            ("Sequential", "Dave Smith Instruments Pro 2 / Pro 3", "#E53935"),
            ("Sequential", "Pro 3", "SEQUENTIAL"),
            ("Sequential", "Dave Smith Instruments Prophet '08 / Rev2", "Prophet '08"),
            ("Sequential", "Prophet-10", "prophet-10"),
            ("Sequential", "Dave Smith Instruments Prophet 12", "Prophet"),
            ("Sequential", "Sequential Circuits Prophet 2000 / 2002", "prophet 2000"),
            ("Sequential", "Sequential Circuits Prophet-5", "prophet-5"),
            ("Sequential", "Dave Smith Instruments Prophet-6", "prophet-6"),
            ("Sequential", "Sequential Circuits Prophet 600", "prophet-600"),
            ("Sequential", "Prophet Rev2", "REV2"),
            ("Sequential", "Prophet T8", "SEQUENTIAL T8"),
            ("Sequential", "Sequential Circuits Prophet VS", "Prophet VS"),
            ("Sequential", "Prophet X", "PROPHET X"),
            ("Sequential", "Sequential Circuits Six-Trak", "six-trak"),
            ("Sequential", "Split-Eight", "SPLIT-EIGHT"),
            ("Sequential", "Sequential Circuits Studio 440", "Studio 440"),
            ("Sequential", "Sequential Take 5", "TAKE 5"),
            ("Sequential & DSI", "Dave Smith Instruments Tempest", "TEMPEST"),
            ("Sequential", "Tetra", "TETR4"),
            ("Sequential", "Sequential Trigon-6", "SEQUENTIAL"),
            // Mega-Batch 10C — Boss (25/25)
            ("Boss", "DD-500", "DD-500"),
            ("Boss", "DR-202 Dr. Groove", "DR-202"),
            ("Boss", "DR-550 Dr. Rhythm", "DR-550"),
            ("Boss", "DR-660 Dr. Rhythm", "DR-660"),
            ("Boss", "DR-770 Dr. Rhythm", "DR-770"),
            ("Boss", "DR-880 Dr. Rhythm", "DR-880"),
            ("Boss", "ES-8", "ES-8"),
            ("Boss", "GM-800", "GM-800"),
            ("Boss", "GP-10", "GP-10"),
            ("Boss", "GT-1000", "GT-1000"),
            ("Boss", "GT-1000CORE", "GT-1000CORE"),
            ("Boss", "GT-5", "GT-5"),
            ("Boss", "GT-6", "GT-6"),
            ("Boss", "GX-700", "GX-700"),
            ("Boss", "MD-500", "MD-500"),
            ("Boss", "ME-10", "ME-10"),
            ("Boss", "ME-5", "ME-5"),
            ("Boss", "RV-500", "RV-500"),
            ("Boss", "SE-50", "SE-50"),
            ("Boss", "SE-70", "SE-70"),
            ("Boss", "SX-700", "SX-700"),
            ("Boss", "SY-1000", "SY-1000"),
            ("Boss", "SY-300", "SY-300"),
            ("Boss", "VF-1", "VF-1"),
            ("Boss", "VG-800", "VG-800"),
            // Mega-Batch 10D — Clavia Nord (40/40)
            ("Clavia Nord", "Clavia Nord C1", "nord C1"),
            ("Clavia Nord", "Clavia Nord C2", "nord C2"),
            ("Clavia Nord", "Clavia Nord C2D", "nord C2D"),
            ("Clavia Nord", "Clavia Nord Drum", "nord drum"),
            ("Clavia Nord", "Clavia Nord Drum 2", "nord drum 2"),
            ("Clavia Nord", "Clavia Nord Drum 3P", "nord drum 3P"),
            ("Clavia Nord", "Clavia Nord Electro 2", "nord electro 2"),
            ("Clavia Nord", "Clavia Nord Electro 3", "nord electro 3"),
            ("Clavia Nord", "Clavia Nord Electro 4", "nord electro 4"),
            ("Clavia Nord", "Clavia Nord Electro 5", "nord electro 5"),
            ("Clavia Nord", "Clavia Nord Electro 6", "nord electro 6"),
            ("Clavia Nord", "Clavia Nord Electro 7", "nord electro 7"),
            ("Clavia Nord", "Clavia Nord Grand", "nord grand"),
            ("Clavia Nord", "Clavia Nord Grand 2", "nord grand 2"),
            ("Clavia", "Clavia Nord Lead 1 / Nord Rack", "nord lead"),
            ("Clavia", "Clavia Nord Lead 2 / Nord Rack 2", "nord lead 2"),
            ("Clavia", "Clavia Nord Lead 2X / Rack 2X", "nord lead 2X"),
            ("Clavia", "Clavia Nord Lead 3 / Rack 3", "nord lead 3"),
            ("Clavia", "Clavia Nord Lead 4 / Rack 4", "nord lead 4"),
            ("Clavia Nord", "Clavia Nord Lead A1", "nord lead A1"),
            ("Clavia", "Nord Lead (GAR)", "nord rack"),
            ("Clavia Nord", "Clavia Nord Micro Modular", "MICRO MODULAR"),
            ("Clavia Nord", "Clavia Nord Modular", "MODULAR"),
            ("Clavia Nord", "Clavia Nord Modular G2", "nord G2"),
            ("Clavia Nord", "Clavia Nord Organ 3", "organ 3"),
            ("Clavia Nord", "Clavia Nord Piano 88", "nord piano"),
            ("Clavia Nord", "Clavia Nord Piano 2", "nord piano 2"),
            ("Clavia Nord", "Clavia Nord Piano 3", "nord piano 3"),
            ("Clavia Nord", "Clavia Nord Piano 4", "nord piano 4"),
            ("Clavia Nord", "Clavia Nord Piano 5", "nord piano 5"),
            ("Clavia Nord", "Clavia Nord Piano 6", "nord piano 6"),
            ("Clavia", "Nord Rack 2X", "nord rack 2X"),
            ("Clavia Nord", "Clavia Nord Stage", "nord stage"),
            ("Clavia Nord", "Clavia Nord Stage EX", "stage EX"),
            ("Clavia Nord", "Clavia Nord Stage 2", "stage 2"),
            ("Clavia Nord", "Clavia Nord Stage 2 EX", "stage 2 EX"),
            ("Clavia Nord", "Clavia Nord Stage 3", "stage 3"),
            ("Clavia Nord", "Clavia Nord Stage 4", "stage 4"),
            ("Clavia Nord", "Clavia Nord Wave", "nord wave"),
            ("Clavia Nord", "Clavia Nord Wave 2", "nord wave 2"),
            // Mega-Batch 11A — Akai (21/21)
            ("Akai Professional", "Akai AX60", "AX60"),
            ("Akai", "AX73 / VX90", "AX73"),
            ("Akai", "AX80", "AX80"),
            ("Akai Professional", "DP88", "DP88"),
            ("Akai", "EWI Solo", "EWI SOLO"),
            ("Akai", "EWI1000 / EWV2000", "EWV2000"),
            ("Akai", "EWI3020m", "EWI3020m"),
            ("Akai", "EWI4000S", "EWI4000s"),
            ("Akai", "EWI5000", "EWI5000"),
            ("Akai", "ME-80P", "ME-80P"),
            ("Akai Professional", "Akai MPC Live / Live II / One / X", "MPC LIVE"),
            ("Akai Professional", "Akai MPC2000 / MPC2000XL", "MPC2000"),
            ("Akai Professional", "Akai MPC3000", "MPC3000"),
            ("Akai Professional", "Akai MPC60 / MPC60-II", "MPC60"),
            ("Akai", "Akai Rhythm Wolf", "AKAI"),
            ("Akai", "S1000", "S1000"),
            ("Akai Professional", "Akai S3000XL / S2000 / S5000 / S6000", "S3000XL"),
            ("Akai", "S950", "S950"),
            ("Akai", "Akai Timbre Wolf", "AKAI"),
            ("Akai", "VX600", "VX600"),
            ("Akai", "Akai VX90", "VX90"),
            // Mega-Batch 11B — Casio (23/23)
            ("Casio Computer Co., Ltd.", "Casio CZ-1", "CZ-1"),
            ("Casio Computer Co., Ltd.", "Casio CZ-1000", "CZ-1000"),
            ("Casio Computer Co., Ltd.", "Casio CZ-101", "CZ-101"),
            ("Casio Computer Co., Ltd.", "Casio CZ-230S", "CZ-230S"),
            ("Casio Computer Co., Ltd.", "Casio CZ-3000", "CZ-3000"),
            ("Casio Computer Co., Ltd.", "Casio CZ-5000", "CZ-5000"),
            ("Casio", "DG-20", "DG-20"),
            ("Casio", "DH-100", "CASIO  DH-100"),
            ("Casio", "FZ-1 / FZ-10M", "CASIO  FZ-1"),
            ("Casio", "Casio FZ-10M", "FZ-10M"),
            ("Casio", "Casio FZ-20M", "FZ-20M"),
            ("Casio", "Casio HT-3000", "HT-3000"),
            ("Casio", "HT-6000", "HT-6000"),
            ("Casio", "Casio HT-700", "CASIO HT-700"),
            ("Casio", "Casio HZ-600", "HZ-600"),
            ("Casio", "MG-510", "CASIO MG-510"),
            ("Casio", "PG-380", "CASIO PG-380"),
            ("Casio", "Casio RZ-1", "RZ-1"),
            ("Casio", "VZ-1 / VZ-10M", "VZ-1"),
            ("Casio", "Casio VZ-10M", "VZ-10M"),
            ("Casio", "Casio VZ-8M", "VZ-8M"),
            ("Casio", "Casio XW-G1", "XW-G1"),
            ("Casio", "Casio XW-P1", "XW-P1"),
            // Mega-Batch 11C — Alesis (24/24)
            ("Alesis", "Alesis Andromeda A6", "A6"),
            ("Alesis", "Alesis D4 / DM5", "DM5"),
            ("Alesis", "D4 v1.01", "D4"),
            ("Alesis", "Alesis Fusion 6HD / 8HD", "FUSION"),
            ("Alesis", "Alesis HR-16 / HR-16B", "ALESIS  HR-16"),
            ("Alesis", "Alesis Ion", "ION"),
            ("Alesis", "Alesis Micron", "micron"),
            ("Alesis", "NanoBass", "NanoBass"),
            ("Alesis", "NanoPiano", "NanoPiano"),
            ("Alesis", "NanoSynth", "NanoSynth"),
            ("Alesis", "Alesis QS6 / QS7 / QS8 / QSR", "QS SERIES"),
            ("Alesis", "Alesis QS6.1", "QS6.1"),
            ("Alesis", "Alesis QS6", "QS6"),
            ("Alesis", "Alesis QS7.1", "QS7.1"),
            ("Alesis", "Alesis QS7", "QS7"),
            ("Alesis", "Alesis QS8.1", "QS8.1"),
            ("Alesis", "Alesis QS8", "QS8"),
            ("Alesis", "Alesis QSR", "QSR"),
            ("Alesis", "Alesis QuadraSynth / Plus Piano", "QuadraSynth"),
            ("Alesis", "Alesis Quadraverb / Quadraverb 2", "QuadraVerb"),
            ("Alesis", "Alesis S4 Sound Module", "S4"),
            ("Alesis", "SR-16", "SR-16"),
            ("Alesis", "SR-18", "SR18"),
            ("Alesis", "Wedge", "WEDGE"),
            // Mega-Batch 11D — E-MU (34/34)
            ("E-mu Systems, Inc.", "E-MU Audity 2000", "Audity 2000"),
            ("E-mu Systems, Inc.", "E-MU B-3", "B-3"),
            ("E-mu Systems, Inc.", "E-MU Carnaval", "Carnaval"),
            ("E-mu Systems, Inc.", "Classic Keys", "CLASSIC KEYS"),
            ("E-mu Systems, Inc.", "E-MU Emax II", "EMAX II"),
            ("E-mu Systems, Inc.", "E-MU Emax", "Emax"),
            ("E-mu Systems, Inc.", "Launch Pad", "E-MU  LAUNCH PAD"),
            ("E-MU", "E-MU MK-6 Mo'Phatt Keys", "MK-6"),
            ("E-MU", "E-MU Mo'Phatt", "MO'PHATT"),
            ("E-Mu", "Morpheus", "MORPHEUS"),
            ("E-MU", "E-MU MP-7 Command Station", "MP-7"),
            ("E-mu Systems, Inc.", "E-MU Orbit-3", "Orbit-3"),
            ("E-mu Systems, Inc.", "E-MU Orbit 9090", "Orbit 9090"),
            ("E-Mu", "Orbit (V1 & V2 Dance Planet)", "Orbit"),
            ("E-MU", "E-MU PK-6 Proteus Keys", "PK-6"),
            ("E-mu Systems, Inc.", "E-MU Planet Earth", "PLANET EARTH"),
            ("E-mu Systems, Inc.", "E-MU Planet Phatt", "PLANET PHATT"),
            ("E-MU", "E-MU Procussion", "PROCUSSION"),
            ("E-mu Systems, Inc.", "Proteus/1 XR", "PROTEUS/1"),
            ("E-mu Systems, Inc.", "E-MU Proteus 1000", "PROTEUS 1000"),
            ("E-mu Systems, Inc.", "Proteus/2 XR", "PROTEUS/2"),
            ("E-mu Systems, Inc.", "E-MU Proteus 2000", "PROTEUS 2000"),
            ("E-mu Systems, Inc.", "E-MU Proteus 2500", "PROTEUS 2500"),
            ("E-mu Systems, Inc.", "Proteus FX", "Proteus FX"),
            ("E-mu Systems, Inc.", "Sound Engine", "SoundEngine"),
            ("E-mu Systems, Inc.", "E-MU SP-1200", "SP 1200"),
            ("E-mu Systems, Inc.", "Ultra Proteus", "ULTRA PROTEUS"),
            ("E-mu Systems, Inc.", "E-MU Vintage Keys", "VINTAGE KEYS"),
            ("E-mu Systems, Inc.", "E-MU Vintage Pro", "Vintage Pro"),
            ("E-mu Systems, Inc.", "E-MU Virtuoso 2000", "Virtuoso 2000"),
            ("E-mu Systems, Inc.", "E-MU XK-6", "XK-6"),
            ("E-mu Systems, Inc.", "XL-1", "XL-1"),
            ("E-mu Systems, Inc.", "E-MU XL-7", "XL-7"),
            ("E-mu Systems, Inc.", "E-MU Xtreme Lead-1", "Xtreme Lead-1"),
            // Mega-Batch 12A-12C — Korg (72/96)
            ("Korg", "Korg 01/W", "#282D32"),
            ("Korg", "01R/W", "#49515A"),
            ("Korg", "03R/W", "#2C282A"),
            ("Korg", "05R/W", "#2A3036"),
            ("Korg", "707 / DS-8", "#B5BDC6"),
            ("Korg", "A1", "#181B20"),
            ("Korg", "A3", "#181B20"),
            ("Korg", "A4 Bass", "#1E5645"),
            ("Korg", "A4 Guitar", "#6E2236"),
            ("Korg", "DDD-1", "#D5DBE1"),
            ("Korg", "DDD-5", "#90B8E8"),
            ("Korg", "DS-8", "#6F7363"),
            ("Korg", "Korg DSM-1", "#2B89D0"),
            ("Korg", "DSS-1 / DSM-1", "#3FA9E0"),
            ("Korg", "DVP-1", "#191C22"),
            ("Korg", "DW-6000", "#5E6359"),
            ("Korg", "Korg DW-8000", "#36A2DF"),
            ("Korg", "EX-800", "#3B6E9C"),
            ("Korg", "EX-8000", "#46B3E6"),
            ("Korg", "i30", "#5CB8F2"),
            ("Korg", "i4S", "#242830"),
            ("Korg", "i5S", "#242830"),
            ("Korg", "iS40", "#B8C0C8"),
            ("Korg", "is50", "#C8C5BC"),
            ("Korg", "Korg KARMA", "#A63238"),
            ("Korg", "Korg KingKORG", "#F05A28"),
            ("Korg", "KPR-77", "#525D6E"),
            ("Korg", "Korg Kronos / Nautilus", "#4C8EDB"),
            ("Korg", "Kross", "#F05252"),
            ("Korg", "Korg M1", "#3FC4B4"),
            ("Korg", "M3", "#DCE2E8"),
            ("Korg", "Korg M50", "#5CB4EC"),
            ("Korg", "Korg microKORG XL / XL+", "#E89B42"),
            ("Korg", "Korg microKORG", "#C4BEA9"),
            ("Korg", "microX", "#82BCE4"),
            ("Korg", "Korg Mono/Poly MP-4", "#24374E"),
            ("Korg", "Korg MS2000", "#175278"),
            ("Korg", "N1R", "#CFD6DE"),
            ("Korg", "N264", "#53606D"),
            ("Korg", "N364", "#53606D"),
            ("Korg", "N5", "#2D3642"),
            ("Korg", "N5EX", "#3CC2EB"),
            ("Korg", "Nautilus", "#E87B3A"),
            ("Korg", "NS5R", "#D8DCE0"),
            ("Korg", "NX5R", "#9CE056"),
            ("Korg", "OASYS", "#B8C0CA"),
            ("Korg", "Poly-61", "#2FA4E7"),
            ("Korg", "Korg Poly-800", "#32B8E8"),
            ("Korg", "Korg Polysix PS-6", "#263B54"),
            ("Korg", "Korg Prophecy", "#BFC7D0"),
            ("Korg", "Korg R3", "#F04646"),
            ("Korg", "Radias", "#B56534"),
            ("Korg", "RK-100S", "#9E2528"),
            ("Korg", "S3", "#2E3239"),
            ("Korg", "SDD-3300", "#F0C436"),
            ("Korg", "SG-ProX", "#9D85D4"),
            ("Korg", "SG-Rack", "#A2DC64"),
            ("Korg", "T1", "#4A2E20"),
            ("Korg", "T2", "#6A92B5"),
            ("Korg", "T3", "#6A92B5"),
            ("Korg", "TR-61", "#6FA4CC"),
            ("Korg", "TR-76", "#6FA4CC"),
            ("Korg", "TR-Rack", "#6EC266"),
            ("Korg", "Korg Trinity", "#7CBCE8"),
            ("Korg", "Korg Triton", "#70A8CE"),
            ("Korg", "Korg Wavestation", "#7DA8A0"),
            ("Korg", "X2", "#2C352C"),
            ("Korg", "X3", "#2C352C"),
            ("Korg", "X50", "#7AB4DC"),
            ("Korg", "X5D", "#46B86C"),
            ("Korg", "Korg Z1", "#88C9A2"),
            ("Korg", "Z3", "#F03E3E"),
            // Mega-Batch 12D — Korg Modern Analog/Digital, Electribes, Kaoss & Volcas (24/24 -> 96/96!)
            ("Korg", "EA-1", "#3A64B8"),
            ("Korg", "Korg Electribe 2 / Electribe 2 Sampler", "#3258A6"),
            ("Korg", "Korg ElecTribe M (EM-1)", "#353B44"),
            ("Korg", "Korg ElecTribe MX (EMX-1)", "#1D5AA8"),
            ("Korg", "ER-1", "#D93848"),
            ("Korg", "Korg ElecTribe SX (ESX-1)", "#A61826"),
            ("Korg", "KAOSILLATOR Pro", "#4AE868"),
            ("Korg", "Kaoss Pad KP3+", "#E83E44"),
            ("Korg", "Kaossilator Pro", "#F0D438"),
            ("Korg", "Korg Minilogue", "#C4C9CE"),
            ("Korg", "Korg minilogue xd", "#DCE8F8"),
            ("Korg", "Korg modwave", "#C94A4E"),
            ("Korg", "Korg Monologue", "#9C562C"),
            ("Korg", "Korg opsix", "#26424C"),
            ("Korg", "Korg prologue 8 / 16", "#784426"),
            ("Korg", "Volca Bass", "#C6CCD2"),
            ("Korg", "Volca Beats", "#F0DE98"),
            ("Korg", "Korg Volca Drum", "#CCB38A"),
            ("Korg", "Korg Volca FM / FM2", "#3B2E2B"),
            ("Korg", "Volca Keys", "#C9B694"),
            ("Korg", "Volca Kick", "#F0866E"),
            ("Korg", "Volca Nubass", "#1F4EA3"),
            ("Korg", "Korg Volca Sample / Sample 2", "#F05032"),
            ("Korg", "Korg wavestate", "#A6C8F8"),
            // Mega-Batch 13A — Ensoniq (20/20)
            ("Ensoniq", "ASR-10", "#F0B836"),
            ("Ensoniq", "ASR-X", "#B8A4E8"),
            ("Ensoniq", "DP/2", "#6FD48C"),
            ("Ensoniq", "DP/4 / DP/4+", "#B8C0CA"),
            ("Ensoniq", "DP PRO", "#52C4E8"),
            ("Ensoniq", "EPS-16 Plus", "#5D3D6E"),
            ("Ensoniq", "Ensoniq ESQ-1 / ESQ-M", "#F2C636"),
            ("Ensoniq", "Ensoniq Fizmo", "#8C347E"),
            ("Ensoniq", "Ensoniq Halo", "#C43840"),
            ("Ensoniq", "KS-32", "#4CD4B0"),
            ("Ensoniq", "KT-76", "#D89634"),
            ("Ensoniq", "KT-88", "#A6E054"),
            ("Ensoniq", "Ensoniq Mirage DSK / DMS", "#D4AF4E"),
            ("Ensoniq", "Ensoniq MR Rack / MR-61", "#7CE08C"),
            ("Ensoniq", "SD-1", "#E63E3A"),
            ("Ensoniq", "Ensoniq SQ-80", "#52B8EC"),
            ("Ensoniq", "Ensoniq TS-10 / TS-12", "#42D8F2"),
            ("Ensoniq", "TS-12", "#9BD0D6"),
            ("Ensoniq", "Ensoniq VFX / VFX-SD", "#5ED4A8"),
            ("Ensoniq", "ZR-76", "#E04248"),
            // Mega-Batch 13B — Kawai (17/17)
            ("Kawai", "Kawai K1 / K1m / K1r", "#5AC28A"),
            ("Kawai", "K11 / GMega", "#E6BC44"),
            ("Kawai", "K1r", "#8CC4B4"),
            ("Kawai", "K3 / K3m", "#3D3033"),
            ("Kawai", "Kawai K3m", "#F05632"),
            ("Kawai", "Kawai K4 / K4r", "#64B870"),
            ("Kawai", "K4r", "#68BD6E"),
            ("Kawai", "Kawai K5", "#B8CCE2"),
            ("Kawai", "Kawai K5000S / K5000R / K5000W", "#1D334D"),
            ("Kawai", "Kawai K5000R", "#4FA68C"),
            ("Kawai", "Kawai K5000S", "#D4DBE2"),
            ("Kawai", "K5000W", "#62B4E8"),
            ("Kawai", "R-100", "#EE862B"),
            ("Kawai", "RV-4", "#6FD48C"),
            ("Kawai", "Spectra", "#46A4E6"),
            ("Kawai", "Kawai XD-5", "#7CCCA2"),
            ("Kawai", "XS-1", "#52B4EA"),
            // Mega-Batch 13C — DigiTech (17/17)
            ("DigiTech", "DSP-128", "#214B8E"),
            ("Digitech", "DSP-256", "#72C4F2"),
            ("DigiTech", "GFX-1", "#D93B38"),
            ("Digitech", "DigiTech GSP 2101 Studio Tube Preamp / Processor", "#F08A32"),
            ("Digitech", "GSP-256", "#68D4A8"),
            ("DigiTech", "GSP-5", "#F05642"),
            ("DigiTech", "GSP-7", "#F0B429"),
            ("Digitech", "IPS-33B", "#B47CE8"),
            ("Digitech", "Legend II", "#D83B38"),
            ("DigiTech", "RP-10", "#78D882"),
            ("Digitech", "Studio 400", "#7CE08A"),
            ("Digitech", "DigiTech Studio Quad / TSR-24", "#A4E268"),
            ("Digitech", "TSR-12", "#3B7AC8"),
            ("Digitech", "TSR-24S", "#3EB868"),
            ("Digitech", "Valve-FX", "#2A58AD"),
            ("Digitech", "Vocalist Workstation", "#4EB4EC"),
            ("Digitech", "Whammy (V5)", "#D92B24"),
            // Mega-Batch 13D — KiwiTechnics (9/9) + ART (7/7)
            ("KiwiTechnics", "Kiwi-1000", "#42B8E8"),
            ("Kiwitechnics", "Kiwi-106", "#E64A2E"),
            ("KiwiTechnics", "Kiwi-2", "#3CA8E0"),
            ("Kiwitechnics", "Kiwi-3P", "#D93B32"),
            ("Kiwitechnics", "Kiwi-80", "#EE6A2B"),
            ("KiwiTechnics", "Kiwi-8P", "#8D939B"),
            ("Kiwitechnics", "Kiwi-Six", "#243852"),
            ("KiwiTechnics", "Kiwi-SuperJX", "#46D6E8"),
            ("Kiwitechnics", "Patch Editor", "#D2E852"),
            ("Art", "DMV-Pro", "#46D68E"),
            ("Art", "DR-1", "#E64038"),
            ("Art", "Multiverb Alpha", "#52C8E8"),
            ("Art", "Multiverb III", "#42B4E8"),
            ("Art", "SGE", "#E6463C"),
            ("Art", "SGX-2000 Express", "#70D88C"),
            ("ART", "X-15", "#42B4E8"),
            // Mega-Batch 14A-14E — Complete Yamaha (119/119 remaining -> 120/120 = 100.0%!)
            ("Yamaha", "01V", "#C6C0B4"),
            ("Yamaha", "01V96", "#3C322E"),
            ("Yamaha", "01V96i", "#23262C"),
            ("Yamaha", "01V96VCM", "#26324A"),
            ("Yamaha", "02R", "#5C6468"),
            ("Yamaha", "02R V2", "#1E2228"),
            ("Yamaha", "02R96", "#1C263B"),
            ("Yamaha", "02R96VCM", "#1C263B"),
            ("Yamaha", "03D", "#2D3138"),
            ("Yamaha", "Yamaha A3000", "#687280"),
            ("Yamaha", "Yamaha A4000", "#2D3036"),
            ("Yamaha", "Yamaha A5000", "#9E948C"),
            ("Yamaha Corporation", "Yamaha AN1x", "#243854"),
            ("Yamaha", "Yamaha AN200", "#CDD3DC"),
            ("Yamaha", "Yamaha CS-80", "#23272E"),
            ("Yamaha Corporation", "Yamaha CS1x", "#324B68"),
            ("Yamaha", "CS2x", "#D2D8E2"),
            ("Yamaha", "CS6R", "#B8C0CC"),
            ("Yamaha", "CS6x / CS6R", "#CDD4DE"),
            ("Yamaha", "DB50XG", "#4E9660"),
            ("Yamaha", "Yamaha DJX-IIb", "#9DA4B0"),
            ("Yamaha", "DM1000", "#2A303B"),
            ("Yamaha", "DM1000VCM", "#1E2C46"),
            ("Yamaha", "DM2000", "#182032"),
            ("Yamaha", "DM2000VCM", "#182032"),
            ("Yamaha", "DTX-MULTI 12", "#23262C"),
            ("Yamaha", "Yamaha DX1", "#2A211F"),
            ("Yamaha Corporation", "Yamaha DX100", "#BCC4CE"),
            ("Yamaha", "Yamaha DX11", "#1A1D22"),
            ("Yamaha", "Yamaha DX200", "#CDD3DC"),
            ("Yamaha", "Yamaha DX21", "#1C1F25"),
            ("Yamaha", "Yamaha DX27", "#1C1F25"),
            ("Yamaha", "Yamaha DX5", "#322826"),
            ("Yamaha Corporation", "Yamaha DX7", "#3B2E29"),
            ("Yamaha Corporation", "Yamaha DX7II", "#1A1D22"),
            ("Yamaha", "DX9", "#3B2E29"),
            ("Yamaha", "Yamaha EX5 / EX7", "#2B4672"),
            ("Yamaha", "EX7", "#343E74"),
            ("Yamaha", "FB-01", "#23272F"),
            ("Yamaha", "Yamaha FS1R", "#B4C8DC"),
            ("Yamaha", "FX900", "#1C1F24"),
            ("Yamaha", "G10C", "#22252A"),
            ("Yamaha", "KX-76", "#1C1F25"),
            ("Yamaha", "KX-88", "#1C1F25"),
            ("Yamaha", "KX5", "#C4CCD6"),
            ("Yamaha", "Miburi", "#C8CDD4"),
            ("Yamaha", "Yamaha MODX 6 / 7 / 8", "#20232A"),
            ("Yamaha", "Yamaha MONTAGE 6 / 7 / 8", "#1C1F25"),
            ("Yamaha Corporation", "Yamaha Motif", "#BCC2CE"),
            ("Yamaha", "Motif ES", "#9AA6B8"),
            ("Yamaha", "Motif XF", "#1C1F24"),
            ("Yamaha", "MU100", "#23262C"),
            ("Yamaha", "MU1000", "#B8BEC8"),
            ("Yamaha", "MU128", "#C8CED8"),
            ("Yamaha", "MU2000", "#C4BCA8"),
            ("Yamaha", "MU50", "#23262C"),
            ("Yamaha", "MU80", "#23262C"),
            ("Yamaha", "P-100", "#23262C"),
            ("Yamaha", "PLS1", "#1C1F24"),
            ("Yamaha", "Yamaha QS300", "#222426"),
            ("Yamaha", "Yamaha QY100", "#BDC4CE"),
            ("Yamaha", "Yamaha QY70", "#BDC4CE"),
            ("Yamaha", "Yamaha QY700", "#2D2F2A"),
            ("Yamaha", "Reface CP", "#222428"),
            ("Yamaha", "Reface CS", "#EAECF0"),
            ("Yamaha", "Reface DX", "#2B292A"),
            ("Yamaha", "Reface YC", "#9C2C22"),
            ("Yamaha", "Yamaha RM1x", "#2D4A60"),
            ("Yamaha", "Yamaha RS7000", "#D4D8DF"),
            ("Yamaha", "RX11", "#26282E"),
            ("Yamaha", "RX17", "#22252B"),
            ("Yamaha", "RX5", "#353A44"),
            ("Yamaha", "RX7", "#2E323A"),
            ("Yamaha", "RY20", "#22252B"),
            ("Yamaha", "RY30", "#545A4C"),
            ("Yamaha", "Yamaha S30", "#222428"),
            ("Yamaha", "S70XS", "#22252A"),
            ("Yamaha", "Yamaha S80", "#222428"),
            ("Yamaha", "S90", "#3B3A33"),
            ("Yamaha", "SHS-10", "#363A42"),
            ("Yamaha", "SPX1000", "#1C1F24"),
            ("Yamaha", "SPX90 II", "#1E2126"),
            ("Yamaha", "SPX900", "#1C1F24"),
            ("Yamaha", "SPX990", "#1C1F24"),
            ("Yamaha", "Yamaha SU10", "#365A8C"),
            ("Yamaha", "Yamaha SU200", "#D4DCE4"),
            ("Yamaha", "Yamaha SU700", "#384E64"),
            ("Yamaha", "SW1000XG", "#C4CCD6"),
            ("Yamaha", "SY22", "#24272D"),
            ("Yamaha", "SY35", "#282B32"),
            ("Yamaha", "SY55", "#25282E"),
            ("Yamaha Corporation", "Yamaha SY77", "#22252B"),
            ("Yamaha", "SY85", "#202329"),
            ("Yamaha", "Yamaha SY99", "#22252B"),
            ("Yamaha", "Tenori-On", "#B8BEC6"),
            ("Yamaha", "TG100", "#2A2D34"),
            ("Yamaha", "TG300", "#23262C"),
            ("Yamaha", "TG33 / SY22", "#22252A"),
            ("Yamaha", "TG500", "#22252A"),
            ("Yamaha", "TG55", "#22252A"),
            ("Yamaha", "TG77", "#22252A"),
            ("Yamaha", "Yamaha TQ5", "#1D2026"),
            ("Yamaha", "TX16W", "#171A20"),
            ("Yamaha", "TX7", "#323741"),
            ("Yamaha Corporation", "Yamaha TX802", "#1D2026"),
            ("Yamaha", "TX816", "#16191E"),
            ("Yamaha Corporation", "Yamaha TX81Z", "#1B1E24"),
            ("Yamaha", "V50", "#1A1D22"),
            ("Yamaha", "Yamaha VL1 / VL70-m", "#B8AE9A"),
            ("Yamaha", "VL7 V2", "#8E8A82"),
            ("Yamaha", "VL70-m", "#ACA290"),
            ("Yamaha", "W7", "#2A2E2A"),
            ("Yamaha", "WF192XG", "#C4CCD6"),
            ("Yamaha", "WT11", "#22252B"),
            ("Yamaha", "WX11", "#323740"),
            ("Yamaha", "WX5", "#2A2E36"),
            ("Yamaha", "WX7", "#2C3038"),
            ("Yamaha", "YS100", "#1C1F25"),
            ("Yamaha", "YS200", "#1C1F25"),
            // Mega-Batch 15A-15D — Roland Part 1 (100/198 new; 102/200 total)
            ("Roland", "A-50", "#2A2E35"),
            ("Roland", "A-80", "#2A2E35"),
            ("Roland", "A-90", "#1E2126"),
            ("Roland", "Alpha Juno-2", "#32363E"),
            ("Roland Corporation", "Roland Alpha Juno", "#32363E"),
            ("Roland", "D-05", "#22252B"),
            ("Roland", "D-10", "#1E2126"),
            ("Roland Corporation", "Roland D-110", "#1B1E24"),
            ("Roland Corporation", "Roland D-20", "#1E2126"),
            ("Roland Corporation", "Roland D-50", "#1D2025"),
            ("Roland", "D-550", "#1B1E24"),
            ("Roland Corporation", "Roland D-70", "#202329"),
            ("Roland Corporation", "Roland DJ-70", "#1E2126"),
            ("Roland", "FA-06", "#1A1D22"),
            ("Roland", "FA-07", "#1A1D22"),
            ("Roland", "FA-08", "#1A1D22"),
            ("Roland Corporation", "Roland FANTOM-0", "#1B1E24"),
            ("Roland Corporation", "Roland Fantom-G", "#C2CAD6"),
            ("Roland Corporation", "Roland FANTOM Modern", "#1B1E24"),
            ("Roland Corporation", "Roland Fantom-S", "#C8CED6"),
            ("Roland Corporation", "Roland Fantom-X", "#C8CED6"),
            ("Roland", "Roland Gaia SH-01", "#EAECEF"),
            ("Roland", "Roland Integra-7", "#1E222C"),
            ("Roland", "JD-08", "#34383F"),
            ("Roland Corporation", "Roland JD-800", "#464B54"),
            ("Roland Corporation", "Roland JD-990 Super JD", "#1A1D22"),
            ("Roland Corporation", "Roland JD-XA", "#16181C"),
            ("Roland", "JD-Xi", "#181A1F"),
            ("Roland", "JP-08", "#23262D"),
            ("Roland Corporation", "Roland JP-8000", "#2B4068"),
            ("Roland Corporation", "Roland JP-8080", "#3B5486"),
            ("Roland", "JU-06 CC", "#22252C"),
            ("Roland", "JU-06A", "#1F242D"),
            ("Roland Corporation", "Roland Juno-106", "#3B4048"),
            ("Roland", "Roland Juno-60", "#23262C"),
            ("Roland", "Roland Juno-Di", "#1E2126"),
            ("Roland", "Juno-DS", "#1D2025"),
            ("Roland", "Roland Juno-G", "#1C1F24"),
            ("Roland", "Roland Juno-Stage", "#23262C"),
            ("Roland", "Juno-X", "#282C33"),
            ("Roland", "Roland Jupiter-4 Compuphonic", "#1C1F24"),
            ("Roland Corporation", "Roland Jupiter-8", "#23272E"),
            ("Roland", "Jupiter-X", "#1C1F25"),
            ("Roland", "Roland Jupiter-Xm", "#1C1F25"),
            ("Roland", "JV-1000", "#202329"),
            ("Roland", "JV-1010", "#22252C"),
            ("Roland Corporation", "Roland JV-1080", "#1B1E24"),
            ("Roland Corporation", "Roland JV-2080", "#1B1E24"),
            ("Roland", "Roland JV-30", "#231F1E"),
            ("Roland", "JV-80", "#21242B"),
            ("Roland", "JV-880", "#1B1E24"),
            ("Roland", "JV-90", "#21242B"),
            ("Roland Corporation", "Roland JW-50", "#1E2126"),
            ("Roland", "JX-03", "#23262C"),
            ("Roland", "JX-08", "#52565C"),
            ("Roland Corporation", "Roland JX-10 Super JX", "#5A5C56"),
            ("Roland Corporation", "Roland JX-3P", "#1F2228"),
            ("Roland Corporation", "Roland JX-8P", "#5D5E56"),
            ("Roland", "Roland MKS-30 Planet-S", "#1A1D22"),
            ("Roland Corporation", "Roland MKS-50", "#1A1D22"),
            ("Roland", "Roland MKS-70 Super JX", "#1A1D22"),
            ("Roland Corporation", "Roland MKS-80 Super Jupiter", "#1A1D22"),
            ("Roland", "Pro-E", "#22252B"),
            ("Roland", "Roland Promars MRS-2", "#1D2B42"),
            ("Roland", "RS-5", "#1C2026"),
            ("Roland", "RS-9", "#1C2026"),
            ("Roland", "S-220", "#1B1E24"),
            ("Roland", "S-550", "#1B1E24"),
            ("Roland", "S-760", "#1B1E24"),
            ("Roland", "S-770", "#1B1E24"),
            ("Roland", "Roland SE-02", "#1A1D22"),
            ("Roland Corporation", "Roland SH-01 GAIA", "#EAECEF"),
            ("Roland", "SH-01A", "#63635B"),
            ("Roland", "Roland SH-101", "#7D848C"),
            ("Roland", "Roland SH-201", "#23262C"),
            ("Roland", "SH-32", "#E2E5EA"),
            ("Roland", "Roland System-8", "#181A1F"),
            ("Roland", "TB-03", "#D8DDE4"),
            ("Roland", "TR-06", "#D4DAE2"),
            ("Roland", "TR-08", "#2A2B2E"),
            ("Roland", "TR-09", "#E4E2D8"),
            ("Roland", "U-110", "#1B1E24"),
            ("Roland", "U-20 / U-220", "#202329"),
            ("Roland", "U-220", "#1B1E24"),
            ("Roland", "V-Synth GT", "#23262D"),
            ("Roland", "V-Synth XT", "#181B20"),
            ("Roland", "VC-1", "#B8C0CC"),
            ("Roland", "VK-7", "#2A2D33"),
            ("Roland", "VP-03", "#1A1D22"),
            ("Roland Corporation", "Roland W-30", "#1F2228"),
            ("Roland", "XP-10", "#23262C"),
            ("Roland", "XP-30", "#2A2D34"),
            ("Roland", "XP-50", "#22252C"),
            ("Roland", "XP-60", "#22252C"),
            ("Roland Corporation", "Roland XP-80", "#22252C"),
            ("Roland", "XV-2020", "#D0D6DE"),
            ("Roland Corporation", "Roland XV-3080", "#1B1E24"),
            ("Roland Corporation", "Roland XV-5050", "#9AA4B8"),
            ("Roland Corporation", "Roland XV-5080", "#242B3E"),
            ("Roland", "XV-88", "#2A303B"),
            // Mega-Batch 15E-15H — Roland Complete (98/98 remaining; 200/200 = 100.0% Roland!)
            ("Roland", "A-880", "#1C1F25"),
            ("Roland", "Aerophone AE-10", "#343840"),
            ("Roland", "Aerophone AE-20", "#181B20"),
            ("Roland", "Aerophone Pro AE-30", "#16191E"),
            ("Roland", "AX-1", "#B82828"),
            ("Roland", "AX-7", "#EEF0F4"),
            ("Roland", "AX-Edge", "#181B20"),
            ("Roland", "AX-Synth", "#F0F2F6"),
            ("Roland", "CM-32L", "#32363D"),
            ("Roland", "CR-78 CompuRhythm", "#2A2D32"),
            ("Roland Corporation", "Roland D2", "#E88824"),
            ("Roland", "DEP-3", "#1B1E24"),
            ("Roland", "DEP-5", "#1A1D23"),
            ("Roland", "E-660", "#1C1F25"),
            ("Roland", "EF-303", "#2A2E35"),
            ("Roland Corporation", "Roland EG-101", "#2A4280"),
            ("Roland", "FC-200", "#B8C0CA"),
            ("Roland", "GI-20", "#C4CAD2"),
            ("Roland", "GP-16", "#26423C"),
            ("Roland", "GP-8", "#1E2228"),
            ("Roland", "GR-09", "#2A58A8"),
            ("Roland", "GR-1", "#282C34"),
            ("Roland", "GR-20", "#2E323A"),
            ("Roland", "GR-30", "#1E2126"),
            ("Roland", "GR-33", "#242830"),
            ("Roland", "GR-50", "#1C1F25"),
            ("Roland", "GR-55", "#1B1E23"),
            ("Roland", "GR-700", "#C4C8CE"),
            ("Roland", "GS-6", "#20242A"),
            ("Roland", "HandSonic HPD-15", "#C4C9D2"),
            ("Roland", "HandSonic HPD-20", "#22252C"),
            ("Roland Corporation", "Roland JX-1", "#363C44"),
            ("Roland Corporation", "Roland JX-305", "#1E3254"),
            ("Roland", "M-300", "#22252C"),
            ("Roland", "M-400", "#2A2E34"),
            ("Roland", "M-480", "#323740"),
            ("Roland", "Roland MC-101", "#1B1E23"),
            ("Roland Corporation", "Roland MC-303 Groovebox", "#C4C9D0"),
            ("Roland", "Roland MC-307", "#323740"),
            ("Roland Corporation", "Roland MC-505 Groovebox", "#B8BEC6"),
            ("Roland", "Roland MC-707", "#1A1D22"),
            ("Roland", "Roland MC-909", "#A8B0BA"),
            ("Roland", "Roland MT-32", "#2A2E35"),
            ("Roland", "Roland MV-8000 / MV-8800", "#BFC4CC"),
            ("Roland", "Octapad PAD-8", "#242830"),
            ("Roland", "Octapad SPD-30", "#EEF0F4"),
            ("Roland", "P-55", "#22252C"),
            ("Roland", "PAD-80", "#B6BAC0"),
            ("Roland", "PK-5A", "#2C3038"),
            ("Roland", "PMA-5", "#262A32"),
            ("Roland", "R-70", "#2A2D36"),
            ("Roland", "R-8 / R-8M", "#2D3036"),
            ("Roland", "RAP-10", "#1E623C"),
            ("Roland", "SC-50", "#262A31"),
            ("Roland Corporation", "Roland Sound Canvas SC-55", "#282C33"),
            ("Roland", "SC-88 Pro", "#25282F"),
            ("Roland Corporation", "Roland Sound Canvas SC-88", "#24272D"),
            ("Roland", "SC-8820", "#C6CCD4"),
            ("Roland", "SC-8850", "#9AA0A4"),
            ("Roland", "SC-Pro", "#22262C"),
            ("Roland", "SCC-1", "#267648"),
            ("Roland", "SD-35", "#252930"),
            ("Roland", "SD-50", "#B8C0CA"),
            ("Roland", "SK-88 Pro", "#23272D"),
            ("Roland", "SK-88", "#25292F"),
            ("Roland", "Sound Canvas", "#24282F"),
            ("Roland", "Roland SP-404 / SP-404SX / SP-404MKII", "#C8CED6"),
            ("Roland", "SPD-11", "#3C424C"),
            ("Roland", "SPD-20", "#EEF0F4"),
            ("Roland", "SPD-8", "#32363E"),
            ("Roland", "SRV-2000", "#1B1E24"),
            ("Roland", "SRV-3030", "#4C5668"),
            ("Roland", "Roland TB-303 Bass Line", "#D8DDE4"),
            ("Roland", "TD-5", "#6E737A"),
            ("Roland", "TD-6", "#7D83A6"),
            ("Roland", "TD-7", "#2E333C"),
            ("Roland", "TD-8", "#7D828A"),
            ("Roland", "TDW-1", "#525864"),
            ("Roland", "TR-505", "#E8EAE5"),
            ("Roland", "TR-606 Drumatix", "#D5D9DF"),
            ("Roland", "TR-626", "#EAEDE8"),
            ("Roland", "TR-6S", "#1C1F24"),
            ("Roland", "Roland TR-707 / TR-727", "#E6E5DD"),
            ("Roland", "Roland TR-808 Rhythm Composer", "#2A2C30"),
            ("Roland", "Roland TR-909 Rhythm Composer", "#DCE0E4"),
            ("Roland", "V-Accordion FR-4x", "#1A1D22"),
            ("Roland", "V-Accordion FR-8x", "#181B20"),
            ("Roland", "Roland Verselab MV-1", "#1B1E23"),
            ("Roland", "VG-8", "#242830"),
            ("Roland", "VG-88 V2", "#23272F"),
            ("Roland", "VG-88", "#23272F"),
            ("Roland", "VG-8EX", "#22262E"),
            ("Roland", "VM-3100", "#3D516C"),
            ("Roland", "VM-3100Pro", "#324664"),
            ("Roland", "VM-C7100", "#30425C"),
            ("Roland", "VM-C7200", "#324560"),
            ("Roland", "VS-1680", "#6E7A8A"),
            ("Roland", "VS-2480", "#5A606A"),
            // Mega-Batch 16 — Eventide (7), Tascam (7), Modal (6), Strymon (6), Quasimidi (6),
            // TC Electronic (6), TC Helicon (5), Studio Electronics (5), Sony (5), Dynacord (5) (+58 = 853/976)
            ("Dynacord", "Add-One", "#C4C8CE"),
            ("Dynacord", "CL-20", "#1C1F24"),
            ("Dynacord", "DLS 223", "#1B1E24"),
            ("Dynacord", "DRP 15", "#969A9E"),
            ("Dynacord", "TAM-19", "#C6CAD0"),
            ("Eventide", "Eventide DSP4000 Ultra-Harmonizer", "#1C2A46"),
            ("Eventide", "Eventide Eclipse", "#C6C4BC"),
            ("Eventide", "Eventide H3000 Ultra-Harmonizer", "#1A1D22"),
            ("Eventide", "H9 Max", "#F2F4F7"),
            ("Eventide", "Eventide H90 Harmonizer", "#ECEEF2"),
            ("Eventide", "Eventide Rose / PitchFactor", "#2A2D34"),
            ("Eventide", "Eventide Space & TimeFactor", "#6E747C"),
            ("Modal", "Modal 001", "#F0F2F5"),
            ("Modal", "Modal Argon8", "#1B1E24"),
            ("Modal", "Cobalt5S", "#22262C"),
            ("Modal", "Modal Cobalt8", "#1B1E24"),
            ("Modal", "Modal 002", "#F0F2F5"),
            ("Modal", "Modal Skulpt / CraftSynth", "#F0F2F6"),
            ("Quasimidi", "Quasimidi Polymorph", "#363C46"),
            ("Quasimidi", "Quasimidi Rave-O-Lution 309", "#DCE0E6"),
            ("Quasimidi", "Raven", "#2A357A"),
            ("Quasimidi", "Quasimidi Sirius", "#444A54"),
            ("Quasimidi", "Quasimidi Technox", "#D8DCE2"),
            ("Quasimidi", "Turbo-Volcon", "#282C34"),
            ("Sony", "DPS-D7", "#1B1E24"),
            ("Sony", "DPS-M7", "#1B1E24"),
            ("Sony", "DPS-R7", "#1B1E24"),
            ("Sony", "DPS-V55", "#A8A69C"),
            ("Sony", "DPS-V77", "#1E2128"),
            ("Strymon", "BigSky MX", "#2E86AC"),
            ("Strymon", "Strymon BigSky", "#4696BE"),
            ("Strymon", "Strymon Mobius", "#2E56A6"),
            ("Strymon", "NightSky", "#364B8A"),
            ("Strymon", "Strymon TimeLine", "#8E949A"),
            ("Strymon", "Volante", "#A6B85C"),
            ("Studio Electronics", "ATC-1", "#242830"),
            ("Studio Electronics", "ATC-X", "#2C3F9C"),
            ("Studio Electronics", "Studio Electronics CODE 8", "#1B1E24"),
            ("Studio Electronics", "Studio Electronics Omega 8", "#384660"),
            ("Studio Electronics", "Studio Electronics SE-1 / SE-1X", "#202328"),
            ("Tascam", "DM-24 V2", "#343942"),
            ("Tascam", "DM-24", "#343942"),
            ("Tascam", "DM-3200", "#242830"),
            ("Tascam", "DM-4800", "#242830"),
            ("Tascam", "TM-D1000", "#464C54"),
            ("Tascam", "TM-D4000", "#465058"),
            ("Tascam", "TM-D8000", "#8C96A2"),
            ("Tc Electronic", "D-Two", "#1C1F24"),
            ("TC Electronic", "Finalizer", "#1B1E24"),
            ("Tc Electronic", "FireworX", "#282F3A"),
            ("Tc Electronic", "G-Sharp", "#C4CAD2"),
            ("Tc Electronic", "TC Electronic 2290", "#1A1D22"),
            ("TC Electronic", "TC 1128", "#1A1D22"),
            ("Tc Helicon", "VoiceDoubler", "#2D3A54"),
            ("Tc Helicon", "VoiceLive", "#C6CCD4"),
            ("Tc Helicon", "VoiceOne", "#344B9A"),
            ("Tc Helicon", "VoicePro", "#384A68"),
            ("Tc Helicon", "VoiceWorks", "#425478"),
            // Mega-Batch 17A & 17B — 20 Brands (61/61 -> 914/976!)
            ("Alternate Mode", "MalletKAT Grand", "#262A32"),
            ("Alternate Mode", "MalletKAT Pro", "#262A32"),
            ("Alternate Mode", "TrapKAT 4", "#262A32"),
            ("Alternate Mode", "TrapKAT 5", "#262A32"),
            ("Behringer", "Behringer Deepmind 12 / 12D", "#1B1E24"),
            ("Behringer", "Behringer PRO-800", "#1C1F24"),
            ("Behringer", "Virtualizer Pro", "#C4C4BC"),
            ("Behringer", "Behringer X32", "#242830"),
            ("Crumar", "Crumar Bit 01", "#1C1F24"),
            ("Crumar", "Crumar Bit 99", "#DFE2DF"),
            ("Crumar", "Crumar Bit One", "#1C2026"),
            ("Crumar", "Crumar Bit One / Bit 99 / Bit 01", "#1C2026"),
            ("Doepfer", "Drehbank", "#283242"),
            ("Doepfer", "Doepfer MS-404 / Dark Energy", "#D4D8DC"),
            ("Doepfer", "Pocket C", "#2454C8"),
            ("Doepfer", "Pocket D", "#F0C834"),
            ("Mackie", "d8b V5", "#20242A"),
            ("Mackie", "d8b", "#20242A"),
            ("Mackie", "DXB", "#3E444E"),
            ("Mackie", "TT24", "#282D36"),
            ("Meris", "Enzo", "#D89A30"),
            ("Meris", "Hedra", "#CFD4DA"),
            ("Meris", "LVX", "#F2F4F7"),
            ("Meris", "MercuryX", "#1E3460"),
            ("Mfb", "MFB Dominion 1", "#C8CDD4"),
            ("MFB", "Synth Lite II", "#1A1D22"),
            ("MFB", "Tanzbar Lite", "#20242A"),
            ("MFB", "Tanzbar", "#181B20"),
            ("Peavey", "Peavey DPM 3 / DPM V3", "#1C2026"),
            ("Peavey", "PC-1600", "#262A32"),
            ("Peavey", "PC-1600x", "#3C347E"),
            ("Peavey", "Peavey Spectrum (Bass / Synth / Organ)", "#1C1F24"),
            ("Buchla", "Buchla 200e Series", "#4E3524"),
            ("Buchla", "Lightning II", "#23272E"),
            ("Buchla", "Thunder", "#20232A"),
            ("Chase Bliss", "Chase Bliss CXM 1978", "#E2E5E9"),
            ("Chase Bliss", "MOOD MKII", "#B69EC9"),
            ("Chase Bliss", "Preamp MKII", "#9E6538"),
            ("JoMoX", "Airbase99", "#9AA0A8"),
            ("Jomox", "JoMoX SunSyn", "#C46218"),
            ("Jomox", "JoMoX XBase 09 / AirBase 99", "#4D2B1B"),
            ("MeeBlip", "anode", "#1C1E23"),
            ("MeeBlip", "geode", "#1B56B5"),
            ("MeeBlip", "triode", "#B81D24"),
            ("Siel", "Siel DK600", "#35393E"),
            ("Siel", "Siel DK70", "#858C94"),
            ("Siel", "Siel Opera 6 / DK600", "#1A1D22"),
            ("Berglund Instruments", "NuEVI", "#E6EAEF"),
            ("Berglund Instruments", "NuRAD", "#1A1D22"),
            ("Cheetah", "Cheetah MS6", "#1E2025"),
            ("Cheetah", "Cheetah MS800", "#202227"),
            ("Creamware", "Creamware Minimax ASB", "#8C5D32"),
            ("Creamware", "Creamware Noah", "#A6AEB8"),
            ("Dreadbox", "Dreadbox Erebus", "#C98A2E"),
            ("Dreadbox", "Dreadbox Typhon", "#1B1D22"),
            ("Elka", "Elka EK-22", "#2A2E34"),
            ("Elka", "Elka Synthex", "#8A4B22"),
            ("Fender", "B-DEC 30", "#1C1E23"),
            ("Fender", "G-DEC", "#1C1E23"),
            ("JLCooper Electronics", "PPS-100", "#464B54"),
            ("JLCooper Electronics", "Synapse", "#2A2E36"),
            // Mega-Batch 18A & 18B — Grand Finale (62/62 -> 976/976 = 100.0%!)
            ("1010music", "Nanobox Fireball", "#D42820"),
            ("Allen & Heath", "Allen & Heath SQ-5", "#1A1D22"),
            ("Artiphon", "Instrument 1", "#ECEFF3"),
            ("Asm", "ASM Hydrasynth (Deluxe/Desktop/Explorer)", "#B2B8C0"),
            ("Audiothingies", "Doctor A", "#1C1E23"),
            ("Axon", "AX-100 MkII", "#AEB5BF"),
            ("Black Corporation", "Black Corporation Deckard's Dream / Kijimi", "#6E492D"),
            ("Creative Labs", "Wave Blaster", "#28693E"),
            ("Digital Keyboards", "Digital Keyboards Synergy", "#1B1E23"),
            ("Eigenlabs", "Eigenharp Alpha", "#E6EAEF"),
            ("Empress Effects", "ZOIA", "#1B1E23"),
            ("Encore Electronics", "Encore OB-Xa", "#7D4C2B"),
            ("Europa", "Europa Jupiter 6", "#2D323A"),
            ("Evolution", "EVS-1", "#181A1E"),
            ("Expressive E", "Osmose", "#23262C"),
            ("Futuresonus", "Parva", "#DDE2E8"),
            ("Generalmusic", "Generalmusic (GEM) S2", "#1D2025"),
            ("Haken Audio", "Continuum Fingerboard", "#181A1F"),
            ("Hammond", "XB-2", "#523722"),
            ("Hartmann", "Hartmann Neuron", "#9E6236"),
            ("Hohner", "HS-2", "#B6BDC6"),
            ("Hologram Electronics", "Microcosm", "#DDD9CC"),
            ("Keith McMillen", "12 Step", "#181A1F"),
            ("Kenton Electronics", "Control Freak", "#1C1F25"),
            ("KMX", "8x8", "#1C1E23"),
            ("Marion Systems", "ProSynth", "#23262D"),
            ("MIDI Solutions", "Pedal Controller", "#8C949E"),
            ("MidiBox", "MidiBox SammichSID", "#1D2026"),
            ("New England Digital", "New England Digital Synclavier II", "#7D4926"),
            ("Octave-Plateau", "Voyetra-8", "#B8C0C8"),
            ("Oscar", "Oxford Synthesiser Company OSCar", "#272938"),
            ("OTO Machines", "Biscuit", "#181A1F"),
            ("OTO Machines", "Der OTO", "#D5D9E0"),
            ("Panasonic", "WR-DA7", "#4E5561"),
            ("Panasonic", "WR-DA7 MkII", "#1E2229"),
            ("Pioneer Dj", "Pioneer DJ / Dave Smith Toraiz AS-1", "#181A1F"),
            ("Pioneer Dj", "Pioneer DJ / Dave Smith Toraiz SP-16", "#181A1F"),
            ("Ppg", "PPG Wave 2.2 / 2.3", "#16181D"),
            ("Radikal Technologies", "Radikal Technologies Accelerator", "#5E3424"),
            ("Radikal Technologies", "Radikal Technologies Spectralis", "#5E2E1D"),
            ("Red Sound", "Dark Star", "#17191E"),
            ("Red Sound", "Dark Star XP2", "#17191E"),
            ("Rhodes", "Rhodes Chroma Polaris", "#1C1F25"),
            ("Roger Linn Design", "AdrenaLinn", "#463A80"),
            ("Roger Linn Design", "LinnStrument", "#A87A3A"),
            ("ROLI", "Seaboard GRAND", "#181A1F"),
            ("ROLI", "Seaboard RISE", "#181A1F"),
            ("Snyderphonics", "Manta", "#4F3120"),
            ("Source Audio", "Ventris", "#464A52"),
            ("Studiologic", "Sledge", "#F2C314"),
            ("Suzuki", "Omnichord OM-200M", "#E6E0CE"),
            ("Suzuki", "QChord QC-1", "#6E182E"),
            ("Tasty Chips Electronics", "Sawbench", "#B8C0C8"),
            ("Technics", "Technics SX-WSA1", "#1D2026"),
            ("Tubbutec", "Juno-66", "#7D4927"),
            ("Tubbutec", "SH-1oh1", "#7D858E"),
            ("Udo Audio", "UDO Audio Super 6 / Super Gemini", "#3B6AA3"),
            ("Vecoven", "Super JX 4.x", "#5D6268"),
            ("Vintage Revolution", "PedalPro", "#181A1F"),
            ("Zendrum", "ZX", "#8A3216"),
            ("Zoom", "9010", "#C4C2BC"),
            ("Zoom", "9030", "#C9C8C2"),
        ] {
            assert!(
                SynthHardwareGraphic::has_custom_device_icon(mfg, model),
                "missing custom icon for {mfg} {model}"
            );
            assert!(
                SynthHardwareGraphic::svg_for_device(mfg, model, 180, 72).contains(needle),
                "custom icon for {mfg} {model} missing '{needle}'"
            );
        }
    }

    #[test]
    fn test_metro_hub_from_real_yaml_profiles() {
        use std::path::Path;

        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../devices");
        let samples = [
            ("yamaha/dm2000vcm/profile.yaml", DeviceClass::DigitalMixer, "yamaha_dm2000", "F0 43 10 3E 0E"),
            ("tascam/dm-4800/profile.yaml", DeviceClass::DigitalMixer, "tascam_dm4800", "F0 4E 00 48"),
            ("roland/vm-c7200/profile.yaml", DeviceClass::DigitalMixer, "roland_vmc7200", "F0 41 10 00 1E 12"),
            ("mackie/d8b/profile.yaml", DeviceClass::DigitalMixer, "mackie_d8b", "F0 00 00 66 05"),
            ("panasonic/wr-da7/profile.yaml", DeviceClass::DigitalMixer, "panasonic_wrda7", "F0 54 12 45"),
            ("strymon/mobius/profile.yaml", DeviceClass::GuitarPedal, "strymon_bigsky", "MIDI"),
            ("roland/vg-99/profile.yaml", DeviceClass::GuitarPedal, "roland_vg99", "F0 41 10 00 00 24 12"),
            ("boss/vg-800/profile.yaml", DeviceClass::GuitarPedal, "boss_sy1000", "F0 41 10 00 00 00 7D 12"),
            ("boss/gm-800/profile.yaml", DeviceClass::GuitarPedal, "boss_gm800", "F0 41 10 00 00 00 78 12"),
            ("yamaha/g10c/profile.yaml", DeviceClass::GuitarPedal, "yamaha_g10c", "F0 43 10 7E"),
            ("casio/pg-380/profile.yaml", DeviceClass::GuitarPedal, "casio_pg380", "F0 44 03 00 70"),
            ("axon/ax-100-mkii/profile.yaml", DeviceClass::GuitarPedal, "axon_ax100", "F0 00 20 1F"),
            ("yamaha/tenori-on/profile.yaml", DeviceClass::Synthesizer, "yamaha_tenori_on", "F0 43 73 01"),
            ("haken/continuum-fingerboard/profile.yaml", DeviceClass::Synthesizer, "haken_continuum", "F0 00 21 15"),
            ("roland/handsonic-hpd-15/profile.yaml", DeviceClass::DrumMachine, "roland_handsonic", "F0 41 10 00 32 12"),
            ("roland/v-accordion-fr-8x/profile.yaml", DeviceClass::Synthesizer, "roland_v_accordion", "F0 41 10 00 00 74 12"),
            ("suzuki/omnichord-om-200m/profile.yaml", DeviceClass::Synthesizer, "suzuki_omnichord", "F0 55 00 20"),
            ("moog/theremini/profile.yaml", DeviceClass::Synthesizer, "moog_theremini", "F0 04 11"),
            ("korg/kaoss-pad-kp3-plus/profile.yaml", DeviceClass::RackEffects, "korg_kaoss_pad", "F0 42 30 00 01 1A"),
            ("roland/ax-edge/profile.yaml", DeviceClass::Synthesizer, "roland_ax_edge", "F0 41 10 00 00 00 5B 12"),
        ];

        let mut loader = omnipatch_profile::loader::ProfileRegistry::new();
        for (rel_path, expected_class, expected_theme_id, expected_footer_substr) in samples {
            let full = root.join(rel_path);
            let name = loader
                .load_file(&full)
                .unwrap_or_else(|e| panic!("Failed to load {}: {e}", full.display()));
            let profile = loader.profiles.get(&name).expect("Loaded profile missing");
            let (hub, theme) = MetroHub::from_profile(profile);

            assert_eq!(hub.device_class, expected_class, "profile={rel_path}");
            assert_eq!(theme.id, expected_theme_id, "profile={rel_path}");
            assert!(!hub.columns.is_empty(), "profile={rel_path} produced 0 columns");

            let html = MetroHtmlRenderer::render_to_html(&hub, &theme);
            assert!(
                html.contains(expected_footer_substr),
                "Expected '{expected_footer_substr}' in HTML for {rel_path}"
            );
        }
    }

    #[test]
    fn test_architecture_aware_individual_editors_and_all_profiles() {
        use std::path::Path;

        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../devices");
        let mut loader = omnipatch_profile::loader::ProfileRegistry::new();
        loader.load_dir(&root).expect("Failed to load devices directory");
        assert!(
            loader.profiles.len() >= 950,
            "Expected ~976 profiles loaded, got {}",
            loader.profiles.len()
        );

        // 1. Subtractive Analog: Roland Juno-106 -> FilterCurve + Envelope + Effects + exact min/max
        let juno = loader.find_by_name("Roland Juno-106").expect("Juno-106 missing");
        let (juno_hub, juno_theme) = MetroHub::from_profile(juno);
        assert!(juno_hub.columns.iter().any(|c| c.parameters.iter().any(|p| matches!(p.widget, WidgetType::FilterCurve { .. }))));
        assert!(juno_hub.columns.iter().any(|c| c.parameters.iter().any(|p| matches!(p.widget, WidgetType::Envelope { .. }))));
        assert!(juno_hub.capabilities.has_effects);
        let juno_html = MetroHtmlRenderer::render_to_html(&juno_hub, &juno_theme);
        assert!(juno_html.contains("LOWPASS · 24 dB/OCT"));
        assert!(juno_html.contains("ADSR CONTOUR"));

        // 2. 6-Op FM: Yamaha DX7 -> FmAlgorithm widget + real 1..32 FM Algorithm range
        let dx7 = loader.find_by_name("Yamaha DX7").expect("DX7 missing");
        let (dx7_hub, dx7_theme) = MetroHub::from_profile(dx7);
        assert!(dx7_hub.columns.iter().any(|c| c.parameters.iter().any(|p| matches!(p.widget, WidgetType::FmAlgorithm { operator_count: 6, .. }))));
        let alg_param = dx7_hub.columns.iter().flat_map(|c| c.parameters.iter()).find(|p| p.id == "algorithm").expect("DX7 algorithm missing");
        if let WidgetType::Slider { min, max, .. } = alg_param.widget {
            assert_eq!((min, max), (1, 32));
        } else {
            panic!("DX7 algorithm should be Slider(1..32)");
        }
        let dx7_html = MetroHtmlRenderer::render_to_html(&dx7_hub, &dx7_theme);
        assert!(dx7_html.contains("6-OP · ALG 01"));

        // 3. Drawbar Organ: Hammond XB-2 -> 9-bar DrawbarBank
        let xb2 = loader.find_by_name("XB-2").expect("Hammond XB-2 missing");
        let (xb2_hub, xb2_theme) = MetroHub::from_profile(xb2);
        assert!(xb2_hub.columns.iter().any(|c| c.parameters.iter().any(|p| matches!(p.widget, WidgetType::DrawbarBank { .. }))));
        let xb2_html = MetroHtmlRenderer::render_to_html(&xb2_hub, &xb2_theme);
        assert!(xb2_html.contains("0–8 HARMONIC"));

        // 4. Vector Synth: Korg Wavestation -> XyPad
        let ws = loader.find_by_name("Korg Wavestation").expect("Wavestation missing");
        let (ws_hub, _) = MetroHub::from_profile(ws);
        assert!(ws_hub.columns.iter().any(|c| c.parameters.iter().any(|p| matches!(p.widget, WidgetType::XyPad { .. }))));

        // 5. Dual-COSM Guitar Multi-FX: Roland VG-99 -> RoutingMatrix + all 8 COSM params + Footswitch
        let vg99 = loader.find_by_name("VG-99").expect("VG-99 missing");
        let (vg99_hub, _) = MetroHub::from_profile(vg99);
        assert!(vg99_hub.columns.iter().any(|c| c.parameters.iter().any(|p| matches!(p.widget, WidgetType::RoutingMatrix { .. }))));
        assert!(vg99_hub.columns.iter().any(|c| c.parameters.iter().any(|p| matches!(p.widget, WidgetType::Footswitch { .. }))));
        let vg_param_count: usize = vg99_hub
            .columns
            .iter()
            .filter(|c| c.id.starts_with("pedal_tone_"))
            .map(|c| c.parameters.len())
            .sum();
        assert_eq!(vg_param_count, vg99.parameters.len());

        // 6. Store Compare A/B + Init + Randomize roundtrip
        let store = ParameterStore::new();
        store.reset_from_hub(&juno_hub);
        let init_snap = store.snapshot();
        assert_eq!(store.get_i64("vcf_cutoff"), Some(80));
        store.randomize_from_hub(&juno_hub, 42);
        let rnd_cut = store.get_i64("vcf_cutoff");
        assert!(rnd_cut.is_some());
        store.restore_snapshot(&init_snap);
        assert_eq!(store.get_i64("vcf_cutoff"), Some(80));

        // 7. Authentic 32-Algorithm DX7 FM topology table sanity check
        assert_eq!(crate::fm_algorithms::DX7_ALGORITHMS.len(), 32);
        for id in 1u8..=32 {
            let spec = crate::fm_algorithms::dx7_algorithm(id);
            assert_eq!(spec.id, id);
            assert!(!spec.carriers.is_empty());
            assert!((1..=6).contains(&spec.feedback_op));
        }

        // 8. Smoke-test EVERY loaded profile builds a non-empty MetroHub cleanly
        for prof in loader.all() {
            let (hub, _theme) = MetroHub::from_profile(prof);
            assert!(!hub.columns.is_empty(), "Profile '{}' built 0 columns", prof.name);
        }
    }

    #[test]
    fn test_bidirectional_midi_cc_nrpn_sysex_communication() {
        use std::path::Path;
        use std::sync::Arc;
        use omnipatch_midi::VirtualTransport;

        let vt = Arc::new(VirtualTransport::demo_multi_hub_studio());
        let mut engine = EditorMidiEngine::with_transport(vt.clone());
        let out_id = engine.config.output_port_id.clone().expect("default output port");
        let in_id = engine.config.input_port_id.clone().expect("default input port");

        // Load real Moog Subsequent 37 (MIDI CC) & Prophet VS (NRPN) profiles
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../devices");
        let mut loader = omnipatch_profile::loader::ProfileRegistry::new();
        loader.load_file(root.join("moog/subsequent-37/profile.yaml")).expect("load sub37");
        loader.load_file(root.join("sequential/prophet-vs/profile.yaml")).expect("load prophet-vs");

        let sub37 = loader.find_by_name("Moog Subsequent 37 / Subsequent 25").expect("sub37 profile");
        let (sub_hub, _) = MetroHub::from_profile(sub37);
        let store = ParameterStore::new();
        store.reset_from_hub(&sub_hub);
        store.clear_pending_tx();

        // 1. UI slider edit -> ParameterStore pending_tx -> real CC 19 wire packet on Ch 1!
        store.set_i64("filter_cutoff", 105);
        let sent = engine.flush_store_changes(&sub_hub, &store);
        assert_eq!(sent, 1);
        let packets = vt.sent_packets(&out_id);
        assert_eq!(packets.last(), Some(&vec![0xB0, 19, 105]));

        // 2. Incoming hardware CC 19 = 44 -> updates ParameterStore WITHOUT re-transmitting (zero echo!)
        vt.inject_incoming(&in_id, &[0xB0, 19, 44]);
        let applied = engine.poll_incoming(&sub_hub, &store);
        assert_eq!(applied, 1);
        assert_eq!(store.get_i64("filter_cutoff"), Some(44));
        assert!(store.drain_pending_tx().is_empty(), "MIDI RX must never cause TX feedback loop");

        // 3. 14-bit NRPN TX & RX roundtrip on Prophet VS (Osc A Waveform = NRPN 1)
        let pvs = loader.find_by_name("Sequential Circuits Prophet VS").expect("pvs profile");
        let (pvs_hub, _) = MetroHub::from_profile(pvs);
        let pvs_store = ParameterStore::new();
        pvs_store.reset_from_hub(&pvs_hub);
        pvs_store.clear_pending_tx();
        vt.clear_sent();

        pvs_store.set_i64("osc_a_wave", 77);
        let nrpn_sent = engine.flush_store_changes(&pvs_hub, &pvs_store);
        assert_eq!(nrpn_sent, 4, "NRPN must emit CC99, CC98, CC6, CC38");
        let nrpn_pkts = vt.sent_packets(&out_id);
        assert_eq!(nrpn_pkts[0], vec![0xB0, 99, 0]);
        assert_eq!(nrpn_pkts[1], vec![0xB0, 98, 1]);
        assert_eq!(nrpn_pkts[2], vec![0xB0, 6, 77]);
        assert_eq!(nrpn_pkts[3], vec![0xB0, 38, 0]);

        // Simulate hardware sending NRPN 1 = 91 back to OmniPatch
        vt.inject_incoming(&in_id, &[0xB0, 99, 0]);
        vt.inject_incoming(&in_id, &[0xB0, 98, 1]);
        vt.inject_incoming(&in_id, &[0xB0, 6, 91]);
        vt.inject_incoming(&in_id, &[0xB0, 38, 0]);
        assert_eq!(engine.poll_incoming(&pvs_hub, &pvs_store), 1);
        assert_eq!(pvs_store.get_i64("osc_a_wave"), Some(91));

        // 4. Universal Device Inquiry TX & Identity Reply RX + Roland SysEx checksum encoding
        vt.clear_sent();
        engine.send_device_inquiry().expect("send inquiry");
        assert_eq!(vt.sent_packets(&out_id).last(), Some(&vec![0xF0, 0x7E, 0x7F, 0x06, 0x01, 0xF7]));
        vt.inject_incoming(&in_id, &[0xF0, 0x7E, 0x10, 0x06, 0x02, 0x41, 0x01, 0x00, 0x02, 0x00, 0x01, 0x00, 0xF7]);
        assert_eq!(engine.poll_incoming(&sub_hub, &store), 1);
        assert!(engine.last_identity.as_deref().unwrap_or("").contains("MFG 0x41"));

        let roland_param = ParameterDef::new_slider("dt1_cut", "Cutoff", 0, 127, 64, None).with_sysex_addr("01 00 10");
        let sysex = EditorMidiEngine::encode_parameter_messages(&roland_param, &ParamValue::Integer(80), 0, 0x10, &[0xF0, 0x41, 0x10, 0x00, 0x12]);
        assert_eq!(sysex.len(), 1);
        assert_eq!(sysex[0].first(), Some(&0xF0));
        assert_eq!(sysex[0].last(), Some(&0xF7));
        assert_eq!(sysex[0].len(), 11); // F0 41 10 00 12 | 01 00 10 50 | CS | F7

        // 5. Full Patch Dump TX + Panic CC 123/120
        let dumped = engine.send_full_patch_dump(&sub_hub, &store).expect("full dump");
        assert!(dumped >= 25, "Expected full Subsequent 37 CC dump, sent {dumped}");
        engine.send_panic().expect("panic");
        assert!(engine.tx_count > 30);
    }

    #[test]
    fn test_metro_librarian_seeding_and_html_render() {
        let db = omnipatch_librarian::LibrarianDb::open_in_memory().expect("in-memory librarian");
        let reg = omnipatch_profile::ProfileRegistry::new();
        let seeded = seed_librarian_from_registry(&db, &reg, 4);
        assert!(seeded >= 20);
        let (_, theme) = create_juno_106_hub();
        let html = render_librarian_to_html(&db, &theme);
        assert!(html.contains("PATCH LIBRARIAN"));
        assert!(html.contains("A-11 String Ens 1"));
        assert!(html.contains("E.PIANO 1"));
        assert!(html.contains("Cloud Ethereal Ambient"));
    }
}
