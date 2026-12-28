use std::path::Path;
use eframe::egui;
use omnipatch_profile::ProfileRegistry;
use metro_ui::{
    create_akai_ewi4000s_hub, create_eventide_h3000_hub, create_juno_106_hub,
    create_mackie_d8b_hub, create_panasonic_wrda7_hub, create_roland_vg99_hub,
    create_roland_vmc7200_hub, create_strymon_bigsky_hub, create_tascam_dm4800_hub,
    create_triton_hub, create_yamaha_02r_hub, create_yamaha_dm2000_hub,
    create_yamaha_tenori_on_hub,
    native_ui::{
        apply_metro_style, device_class_color, hex_to_color32, metro_device_dropdown,
        metro_theme_dropdown, render_native_hub, render_native_patchbay, render_native_studio,
        MetroDeviceDropdownState, MetroDeviceOption, MetroThemeDropdownState, StudioUiAction,
    },
    DeviceClass, DeviceConnectionStatus, EditorMidiEngine, HardwarePaletteResolver,
    LibrarianUiAction, LibrarianViewState, MetroHub, MetroTheme, MidiDirection, ParameterStore,
    StudioFilter, StudioWorkspace, VibrancyMode, render_native_librarian,
    seed_librarian_from_registry,
};
use omnipatch_librarian::LibrarianDb;
use omnipatch_midi::MidiRouter;

const SHOWCASE_MODELS: &[(&str, &str)] = &[
    ("Roland", "Juno-106"),
    ("Roland", "TR-808"),
    ("Yamaha", "DX7-II FD"),
    ("Korg", "Triton Classic"),
    ("Akai", "EWI4000S"),
    ("Akai", "EWI5000"),
    ("Yamaha", "WX5"),
    ("Yamaha", "VL70-m"),
    ("Yamaha", "YDS-150"),
    ("Roland", "Aerophone Pro AE-30"),
    ("Casio", "DH-100"),
    ("Berglund Instruments", "NuEVI"),
    ("Berglund Instruments", "NuRAD"),
    ("Yamaha", "Tenori-On"),
    ("Buchla", "Thunder"),
    ("Buchla", "Lightning II"),
    ("Haken Audio", "Continuum Fingerboard"),
    ("Roger Linn Design", "LinnStrument"),
    ("ROLI", "Seaboard RISE"),
    ("Snyderphonics", "Manta"),
    ("Expressive E", "Osmose"),
    ("Roland", "HandSonic HPD-15"),
    ("Roland", "Octapad SPD-30"),
    ("Alternate Mode", "MalletKAT Pro"),
    ("Zendrum", "ZX"),
    ("Yamaha", "DTX-MULTI 12"),
    ("Roland", "V-Accordion FR-8x"),
    ("Suzuki", "Omnichord OM-200M"),
    ("Eigenlabs", "Eigenharp Alpha"),
    ("Yamaha", "Miburi"),
    ("Artiphon", "Instrument 1"),
    ("Moog", "Theremini"),
    ("Korg", "Kaoss Pad KP3+"),
    ("Roland", "PK-5A"),
    ("Keith McMillen", "12 Step"),
    ("Yamaha", "KX5"),
    ("Yamaha", "SHS-10"),
    ("Roland", "AX-Edge"),
    ("Korg", "RK-100S"),
    ("Strymon", "Strymon BigSky"),
    ("Strymon", "TimeLine"),
    ("Strymon", "NightSky"),
    ("Chase Bliss", "CXM 1978"),
    ("Chase Bliss", "MOOD MKII"),
    ("Boss", "DD-500"),
    ("Boss", "GT-1000"),
    ("Boss", "ES-8"),
    ("Eventide", "H90"),
    ("Line 6", "HX Stomp"),
    ("Line 6", "Helix Floor"),
    ("Meris", "LVX"),
    ("Empress Effects", "ZOIA"),
    ("Hologram Electronics", "Microcosm"),
    ("Roland", "VG-8EX"),
    ("Roland", "VG-88 V2"),
    ("Roland", "VG-99"),
    ("Roland", "VB-99"),
    ("Roland", "GR-55"),
    ("Boss", "GP-10"),
    ("Boss", "SY-1000"),
    ("Boss", "VG-800"),
    ("Boss", "GM-800"),
    ("Yamaha", "G10C"),
    ("Casio", "PG-380"),
    ("Casio", "DG-20"),
    ("Korg", "Z3"),
    ("Axon", "AX-100 MkII"),
    ("Eventide", "Eventide H3000"),
    ("Lexicon", "Lexicon PCM90"),
    ("TC Electronic", "TC 2290"),
    ("Yamaha", "03D"),
    ("Yamaha", "01V96i"),
    ("Yamaha", "02R"),
    ("Yamaha", "02R96VCM"),
    ("Yamaha", "DM1000VCM"),
    ("Yamaha", "DM2000VCM"),
    ("Tascam", "TM-D1000"),
    ("Tascam", "TM-D8000"),
    ("Tascam", "DM-24"),
    ("Tascam", "DM-3200"),
    ("Tascam", "DM-4800"),
    ("Roland", "VM-3100Pro"),
    ("Roland", "VM-C7200"),
    ("Roland", "VS-1680"),
    ("Roland", "VS-2480"),
    ("Roland", "M-480"),
    ("Mackie", "d8b V5"),
    ("Mackie", "DXB"),
    ("Mackie", "TT24"),
    ("Panasonic", "WR-DA7 MkII"),
    ("Behringer", "X32"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveView {
    MyStudio,
    PatchLibrarian,
    MidiPatchbay,
    ParameterHub,
}

struct MetroDesktopApp {
    view: ActiveView,
    registry: ProfileRegistry,
    catalog_entries: Vec<(String, String, DeviceClass)>,
    studio: StudioWorkspace,
    studio_filter: StudioFilter,
    librarian_db: LibrarianDb,
    librarian_state: LibrarianViewState,
    router: MidiRouter,
    selected_route_id: Option<String>,
    hub: MetroHub,
    theme: MetroTheme,
    store: ParameterStore,
    midi_engine: EditorMidiEngine,
    show_midi_monitor: bool,
    current_model: String,
    status_line: String,
    device_dropdown: MetroDeviceDropdownState,
    theme_dropdown: MetroThemeDropdownState,
}

impl Default for MetroDesktopApp {
    fn default() -> Self {
        let mut registry = ProfileRegistry::new();
        for candidate in ["devices", "../../devices"] {
            let p = Path::new(candidate);
            if p.is_dir() {
                let _ = registry.load_dir(p);
                break;
            }
        }

        let mut catalog_entries: Vec<(String, String, DeviceClass)> = registry
            .all()
            .into_iter()
            .map(|p| {
                let cls = DeviceClass::for_device(&p.category, &p.name);
                (p.manufacturer.clone(), p.name.clone(), cls)
            })
            .collect();
        catalog_entries.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));

        if catalog_entries.is_empty() {
            catalog_entries = SHOWCASE_MODELS
                .iter()
                .map(|&(mfg, model)| (mfg.to_string(), model.to_string(), DeviceClass::for_model(model)))
                .collect();
        }

        let (hub, theme) = if let Some(prof) = registry.find_by_name("Roland Juno-106") {
            MetroHub::from_profile(prof)
        } else {
            create_juno_106_hub()
        };
        let store = ParameterStore::new();
        store.reset_from_hub(&hub);
        store.clear_pending_tx();
        let midi_engine = EditorMidiEngine::new_default();
        let librarian_db = LibrarianDb::open_in_memory().expect("Failed to initialize SQLite LibrarianDb");
        let _ = seed_librarian_from_registry(&librarian_db, &registry, 6);
        let studio = StudioWorkspace::pro_rig_studio();
        let router = MidiRouter::demo_studio_patchbay();
        let selected_route_id = router.routes.first().map(|r| r.id.clone());
        let profile_count = catalog_entries.len();
        Self {
            view: ActiveView::MyStudio,
            registry,
            catalog_entries,
            studio,
            studio_filter: StudioFilter::default(),
            librarian_db,
            librarian_state: LibrarianViewState::default(),
            router,
            selected_route_id,
            hub,
            theme,
            store,
            midi_engine,
            show_midi_monitor: false,
            current_model: "Roland Juno-106".to_string(),
            status_line: format!(
                "READY · {profile_count} REAL DEVICE PROFILES · 16 STUDIO DEVICES · 7 PATCHBAY ROUTES"
            ),
            device_dropdown: MetroDeviceDropdownState::default(),
            theme_dropdown: MetroThemeDropdownState::default(),
        }
    }
}

impl MetroDesktopApp {
    fn select_device(&mut self, mfg: &str, model: &str) {
        self.current_model = model.to_string();
        let prev_mode = self.theme.mode;

        // First try loading the real declarative `profile.yaml` for this exact instrument!
        let matched_profile = self
            .registry
            .find_by_name(model)
            .or_else(|| self.registry.find_by_name(&format!("{mfg} {model}")))
            .cloned();

        if let Some(profile) = matched_profile {
            let (new_hub, mut new_theme) = MetroHub::from_profile(&profile);
            new_theme.mode = prev_mode;
            self.theme = new_theme;
            self.store.reset_from_hub(&new_hub);
            self.store.clear_pending_tx();
            let col_count = new_hub.columns.len();
            let param_count = profile.parameters.len();
            self.hub = new_hub;
            self.status_line = format!(
                "PROFILE EDITOR · {} {} · {} PARAMS · {} MODULES ({})",
                profile.manufacturer.to_uppercase(),
                profile.name,
                param_count,
                col_count,
                self.theme.name
            );
            return;
        }

        // Fallback to built-in showcase hubs if profile directory isn't present
        self.theme = HardwarePaletteResolver::resolve(mfg, model);
        self.theme.mode = prev_mode;

        let mut new_hub = match DeviceClass::for_model(model) {
            DeviceClass::GuitarPedal => {
                let lower = model.to_lowercase();
                let (mut h, _) = if lower.contains("vg-")
                    || lower.contains("vb-")
                    || lower.contains("gr-")
                    || lower.contains("gp-")
                    || lower.contains("sy-")
                    || lower.contains("gm-")
                    || lower.contains("g10")
                    || lower.contains("pg-")
                    || lower.contains("dg-")
                    || lower.contains("ax-100")
                    || lower == "z3"
                {
                    create_roland_vg99_hub()
                } else {
                    create_strymon_bigsky_hub()
                };
                h.title = format!("{} {}", mfg.to_lowercase(), lower);
                h.manufacturer_badge = mfg.to_uppercase();
                h
            }
            DeviceClass::RackEffects => {
                let (mut h, _) = create_eventide_h3000_hub();
                h.title = model.to_lowercase();
                h.manufacturer_badge = mfg.to_uppercase();
                h
            }
            DeviceClass::DigitalMixer => {
                let lower = model.to_lowercase();
                let (mut h, _) = if mfg.eq_ignore_ascii_case("Mackie") {
                    create_mackie_d8b_hub()
                } else if mfg.eq_ignore_ascii_case("Panasonic") {
                    create_panasonic_wrda7_hub()
                } else if mfg.eq_ignore_ascii_case("Roland") {
                    create_roland_vmc7200_hub()
                } else if mfg.eq_ignore_ascii_case("Tascam") {
                    create_tascam_dm4800_hub()
                } else if lower.contains("dm2000") || lower.contains("dm1000") || lower.contains("96") {
                    create_yamaha_dm2000_hub()
                } else {
                    create_yamaha_02r_hub()
                };
                h.title = format!("{} {}", mfg.to_lowercase(), lower);
                h.manufacturer_badge = mfg.to_uppercase();
                h
            }
            _ if model == "Triton Classic" => create_triton_hub().0,
            _ => {
                let lower = model.to_lowercase();
                let (mut h, _) = if lower.contains("ewi")
                    || lower.contains("wx")
                    || lower.contains("vl70")
                    || lower.contains("yds-")
                    || lower.contains("aerophone")
                    || lower.contains("dh-100")
                    || lower.contains("nuevi")
                    || lower.contains("nurad")
                {
                    create_akai_ewi4000s_hub()
                } else if lower.contains("tenori")
                    || lower.contains("thunder")
                    || lower.contains("lightning")
                    || lower.contains("continuum")
                    || lower.contains("linnstrument")
                    || lower.contains("seaboard")
                    || lower.contains("manta")
                    || lower.contains("osmose")
                    || lower.contains("omnichord")
                    || lower.contains("qchord")
                    || lower.contains("eigenharp")
                    || lower.contains("miburi")
                    || lower.contains("theremini")
                {
                    create_yamaha_tenori_on_hub()
                } else {
                    create_juno_106_hub()
                };
                h.title = format!("{} {}", mfg.to_lowercase(), lower);
                h.manufacturer_badge = mfg.to_uppercase();
                h
            }
        };
        new_hub.apply_theme(&self.theme);
        self.store.reset_from_hub(&new_hub);
        self.hub = new_hub;
        self.status_line = format!("LOADED HUB · {} {} ({})", mfg.to_uppercase(), model, self.theme.name);
    }
}

impl eframe::App for MetroDesktopApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Enforce Windows 8 Metro geometry globally (0px border radius)
        apply_metro_style(ctx, &self.theme);

        // Single-line Metro Command Bar: Device Dropdown + Theme Dropdown (61 themes) + View & Vibrancy
        egui::TopBottomPanel::top("metro_top_bar")
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_black_alpha(205))
                    .inner_margin(egui::Margin::symmetric(16.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("OMNIPATCH METRO")
                            .monospace()
                            .strong()
                            .size(13.0)
                            .color(egui::Color32::WHITE),
                    );

                    ui.add_space(10.0);
                    let badge_bg = device_class_color(self.hub.device_class);
                    ui.label(
                        egui::RichText::new(format!(" {} ", self.hub.device_class.short_badge()))
                            .monospace()
                            .strong()
                            .size(11.0)
                            .color(egui::Color32::WHITE)
                            .background_color(badge_bg),
                    );

                    ui.add_space(12.0);

                    let accent = hex_to_color32(&self.theme.palette.accent_primary);
                    let device_options: Vec<MetroDeviceOption<'_>> = self
                        .catalog_entries
                        .iter()
                        .map(|(mfg, model, cls)| MetroDeviceOption {
                            manufacturer: mfg.as_str(),
                            model: model.as_str(),
                            class: *cls,
                        })
                        .collect();

                    if let Some(idx) = metro_device_dropdown(
                        ui,
                        "top_bar_device_dropdown",
                        &device_options,
                        &self.current_model,
                        self.hub.device_class,
                        accent,
                        &mut self.device_dropdown,
                    ) {
                        let (mfg, model, _) = self.catalog_entries[idx].clone();
                        self.select_device(&mfg, &model);
                        self.view = ActiveView::ParameterHub;
                    }

                    ui.add_space(8.0);

                    if metro_theme_dropdown(
                        ui,
                        "top_bar_theme_dropdown",
                        &mut self.theme,
                        &mut self.theme_dropdown,
                    ) {
                        self.hub.apply_theme(&self.theme);
                    }

                    // Right-aligned View Switcher (My Studio / Parameter Hub) + Vibrancy Mode
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let modes = [
                            (VibrancyMode::NeonDark, "NEON"),
                            (VibrancyMode::SurfaceLight, "LIGHT"),
                            (VibrancyMode::SolidColor, "SOLID"),
                        ];
                        for (mode, label) in modes {
                            let is_active = self.theme.mode == mode;
                            let (fill, fg) = if is_active {
                                (egui::Color32::WHITE, egui::Color32::BLACK)
                            } else {
                                (egui::Color32::from_black_alpha(110), egui::Color32::from_gray(200))
                            };
                            let btn = egui::Button::new(
                                egui::RichText::new(label).monospace().strong().size(10.0).color(fg),
                            )
                            .fill(fill)
                            .stroke(egui::Stroke::new(1.0f32, egui::Color32::from_white_alpha(60)))
                            .rounding(egui::Rounding::ZERO)
                            .min_size(egui::vec2(50.0, 26.0));
                            if ui.add(btn).clicked() {
                                self.theme.mode = mode;
                            }
                        }

                        ui.add_space(10.0);

                        let view_tabs = [
                            (ActiveView::ParameterHub, "HUB".to_string()),
                            (
                                ActiveView::PatchLibrarian,
                                format!("LIBRARIAN ({})", self.librarian_db.total_patches().unwrap_or(0)),
                            ),
                            (
                                ActiveView::MidiPatchbay,
                                format!("PATCHBAY ({})", self.router.active_route_count()),
                            ),
                            (
                                ActiveView::MyStudio,
                                format!("MY STUDIO ({})", self.studio.device_count()),
                            ),
                        ];
                        for (tab_view, lbl) in view_tabs {
                            let active = self.view == tab_view;
                            let (fill, fg) = if active {
                                (egui::Color32::WHITE, egui::Color32::BLACK)
                            } else {
                                (egui::Color32::from_black_alpha(110), egui::Color32::from_gray(215))
                            };
                            let btn = egui::Button::new(
                                egui::RichText::new(lbl).monospace().strong().size(10.0).color(fg),
                            )
                            .fill(fill)
                            .stroke(egui::Stroke::new(1.0f32, egui::Color32::from_white_alpha(65)))
                            .rounding(egui::Rounding::ZERO)
                            .min_size(egui::vec2(72.0, 26.0));
                            if ui.add(btn).clicked() {
                                self.view = tab_view;
                            }
                        }
                    });
                });
            });

        // Bottom Windows 8 App Bar — live hardware MIDI actions & TX/RX status
        egui::TopBottomPanel::bottom("metro_app_bar")
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_black_alpha(215))
                    .inner_margin(egui::Margin::symmetric(16.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let mk_btn = |lbl: &str, fill: egui::Color32| {
                        egui::Button::new(
                            egui::RichText::new(lbl).monospace().size(11.0).strong().color(egui::Color32::WHITE),
                        )
                        .fill(fill)
                        .stroke(egui::Stroke::new(1.0f32, egui::Color32::from_gray(120)))
                        .rounding(egui::Rounding::ZERO)
                    };

                    if ui.add(mk_btn("⤒ SEND DUMP", egui::Color32::from_black_alpha(120))).clicked() {
                        match self.midi_engine.send_full_patch_dump(&self.hub, &self.store) {
                            Ok(n) => {
                                self.status_line = format!(
                                    "TX PATCH DUMP · {n} PACKETS → {} (CH {:02})",
                                    self.midi_engine.active_output_name(),
                                    self.midi_engine.config.channel + 1
                                );
                            }
                            Err(e) => self.status_line = format!("MIDI TX ERROR · {e}"),
                        }
                    }
                    if ui.add(mk_btn("🔍 IDENTIFY", egui::Color32::from_black_alpha(120))).clicked() {
                        match self.midi_engine.send_device_inquiry() {
                            Ok(()) => {
                                self.status_line = format!(
                                    "TX DEVICE INQUIRY (F0 7E 7F 06 01 F7) → {}",
                                    self.midi_engine.active_output_name()
                                );
                            }
                            Err(e) => self.status_line = format!("MIDI TX ERROR · {e}"),
                        }
                    }
                    if ui.add(mk_btn("■ PANIC", egui::Color32::from_rgb(153, 27, 27))).clicked() {
                        let _ = self.midi_engine.send_panic();
                        self.status_line = format!(
                            "TX PANIC · ALL NOTES OFF (CC 123 / 120) ON CH {:02}",
                            self.midi_engine.config.channel + 1
                        );
                    }
                    let mon_lbl = format!(
                        "📟 MONITOR ({} TX / {} RX)",
                        self.midi_engine.tx_count, self.midi_engine.rx_count
                    );
                    let mon_fill = if self.show_midi_monitor {
                        hex_to_color32(&self.theme.palette.accent_primary)
                    } else {
                        egui::Color32::from_black_alpha(120)
                    };
                    if ui.add(mk_btn(&mon_lbl, mon_fill)).clicked() {
                        self.show_midi_monitor = !self.show_midi_monitor;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(&self.status_line)
                                .monospace()
                                .size(11.0)
                                .color(egui::Color32::from_gray(185)),
                        );
                    });
                });
            });

        // Poll incoming hardware MIDI/SysEx every frame (zero feedback loop via set_from_midi)
        let rx_applied = self.midi_engine.poll_incoming(&self.hub, &self.store);
        if rx_applied > 0 {
            if let Some(last) = self.midi_engine.activity_log.back() {
                self.status_line = format!("RX · {} [{}]", last.summary, last.hex_bytes);
            }
        }

        // Collapsible Live MIDI TX/RX Hex Monitor Drawer
        if self.show_midi_monitor {
            egui::TopBottomPanel::bottom("metro_midi_monitor")
                .resizable(true)
                .default_height(140.0)
                .frame(
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(10, 12, 18))
                        .inner_margin(egui::Margin::symmetric(16.0, 8.0)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("LIVE MIDI TX / RX HEX MONITOR")
                                .monospace()
                                .strong()
                                .size(11.0)
                                .color(egui::Color32::WHITE),
                        );
                        if ui.button("CLEAR").clicked() {
                            self.midi_engine.activity_log.clear();
                        }
                        if let Some(ref id) = self.midi_engine.last_identity {
                            ui.label(
                                egui::RichText::new(id)
                                    .monospace()
                                    .size(10.0)
                                    .color(egui::Color32::from_rgb(56, 189, 248)),
                            );
                        }
                    });
                    ui.separator();
                    egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                        for entry in &self.midi_engine.activity_log {
                            let dir_col = match entry.direction {
                                MidiDirection::Tx => egui::Color32::from_rgb(56, 189, 248),
                                MidiDirection::Rx => egui::Color32::from_rgb(74, 222, 128),
                            };
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(entry.direction.label())
                                        .monospace()
                                        .strong()
                                        .size(10.5)
                                        .color(dir_col),
                                );
                                ui.label(
                                    egui::RichText::new(&entry.hex_bytes)
                                        .monospace()
                                        .size(10.5)
                                        .color(egui::Color32::from_gray(230)),
                                );
                                ui.label(
                                    egui::RichText::new(format!("— {}", entry.summary))
                                        .monospace()
                                        .size(10.5)
                                        .color(egui::Color32::from_gray(165)),
                                );
                            });
                        }
                    });
                });
        }

        // Central Canvas: Scalable My Studio Workspace or Model Parameter Hub
        egui::CentralPanel::default().show(ctx, |ui| match self.view {
            ActiveView::MyStudio => {
                match render_native_studio(ui, &self.studio, &mut self.studio_filter, &self.theme) {
                    StudioUiAction::OpenHub(dev_id) => {
                        if let Some(dev) = self.studio.get_device(&dev_id).cloned() {
                            self.studio.selected_device_id = Some(dev.id);
                            self.select_device(&dev.manufacturer, &dev.model);
                            self.midi_engine.config.channel = dev.midi_channel.saturating_sub(1).min(15);
                            self.hub.active_patch_name = dev.active_patch_name;
                            self.view = ActiveView::ParameterHub;
                        }
                    }
                    StudioUiAction::SyncDevice(dev_id) => {
                        if let Some(dev) = self.studio.get_device_mut(&dev_id) {
                            dev.connection_status = match dev.connection_status {
                                DeviceConnectionStatus::Online => DeviceConnectionStatus::Syncing,
                                _ => DeviceConnectionStatus::Online,
                            };
                            self.status_line = format!(
                                "SYSEX SYNC · {} ({} · CH {:02})",
                                dev.user_alias.to_uppercase(),
                                dev.midi_in_port,
                                dev.midi_channel
                            );
                        }
                    }
                    StudioUiAction::RescanMidi => {
                        self.midi_engine.rescan_ports();
                        self.status_line = format!(
                            "MIDI BUS RESCANNED · {} OUT / {} IN PORTS",
                            self.midi_engine.output_ports.len(),
                            self.midi_engine.input_ports.len()
                        );
                    }
                    StudioUiAction::None => {}
                }
            }
            ActiveView::PatchLibrarian => {
                match render_native_librarian(
                    ui,
                    &self.librarian_db,
                    &mut self.librarian_state,
                    &self.theme,
                ) {
                    LibrarianUiAction::OpenInEditor {
                        device_name,
                        patch_name,
                    } => {
                        let mfg = device_name.split_whitespace().next().unwrap_or("");
                        self.select_device(mfg, &device_name);
                        self.hub.active_patch_name = patch_name;
                        self.view = ActiveView::ParameterHub;
                    }
                    LibrarianUiAction::SendPatchToHardware(patch) => {
                        match self
                            .midi_engine
                            .send_raw(format!("PATCH SYSEX · {}", patch.patch_name), &patch.sysex_data)
                        {
                            Ok(()) => {
                                self.status_line = format!(
                                    "TX PATCH SYSEX · {} ({} B) → {}",
                                    patch.patch_name,
                                    patch.sysex_data.len(),
                                    self.midi_engine.active_output_name()
                                );
                            }
                            Err(e) => self.status_line = format!("MIDI TX ERROR · {e}"),
                        }
                    }
                    LibrarianUiAction::ExportBankSyx {
                        device_name,
                        bank_name,
                        bytes,
                    } => {
                        let safe = format!("{device_name}_{bank_name}")
                            .chars()
                            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                            .collect::<String>();
                        let out_path = format!("target/{safe}.syx");
                        match std::fs::write(&out_path, &bytes) {
                            Ok(()) => {
                                self.status_line = format!(
                                    "EXPORTED BANK .SYX · {out_path} ({} bytes)",
                                    bytes.len()
                                );
                            }
                            Err(e) => self.status_line = format!("EXPORT ERROR · {e}"),
                        }
                    }
                    LibrarianUiAction::Status(msg) => self.status_line = msg,
                    LibrarianUiAction::None => {}
                }
            }
            ActiveView::MidiPatchbay => {
                let res = render_native_patchbay(
                    ui,
                    &mut self.router,
                    &mut self.selected_route_id,
                    &self.theme,
                );
                if let Some(msg) = res.status_message {
                    self.status_line = msg;
                }
            }
            ActiveView::ParameterHub => {
                // Live MIDI I/O Port & Channel Strip at top of the hardware editor
                egui::Frame::none()
                    .fill(egui::Color32::from_black_alpha(150))
                    .inner_margin(egui::Margin::symmetric(12.0, 6.0))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new("MIDI OUT")
                                    .monospace()
                                    .strong()
                                    .size(10.0)
                                    .color(egui::Color32::from_rgb(56, 189, 248)),
                            );
                            let out_lbl = self.midi_engine.active_output_name();
                            egui::ComboBox::from_id_salt("midi_out_port")
                                .selected_text(out_lbl)
                                .width(220.0)
                                .show_ui(ui, |ui| {
                                    let ports = self.midi_engine.output_ports.clone();
                                    for p in ports {
                                        let is_sel = self.midi_engine.config.output_port_id.as_deref() == Some(p.id.as_str());
                                        if ui.selectable_label(is_sel, &p.name).clicked() {
                                            self.midi_engine.select_output_port(Some(p.id));
                                        }
                                    }
                                });

                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new("MIDI IN")
                                    .monospace()
                                    .strong()
                                    .size(10.0)
                                    .color(egui::Color32::from_rgb(74, 222, 128)),
                            );
                            let in_lbl = self.midi_engine.active_input_name();
                            egui::ComboBox::from_id_salt("midi_in_port")
                                .selected_text(in_lbl)
                                .width(220.0)
                                .show_ui(ui, |ui| {
                                    let ports = self.midi_engine.input_ports.clone();
                                    for p in ports {
                                        let is_sel = self.midi_engine.config.input_port_id.as_deref() == Some(p.id.as_str());
                                        if ui.selectable_label(is_sel, &p.name).clicked() {
                                            let _ = self.midi_engine.select_input_port(Some(p.id));
                                        }
                                    }
                                });

                            if ui.button("⟳").on_hover_text("Rescan MIDI Ports").clicked() {
                                self.midi_engine.rescan_ports();
                            }

                            ui.add_space(8.0);
                            ui.label(egui::RichText::new("CH").monospace().strong().size(10.0));
                            let mut ch_disp = self.midi_engine.config.channel + 1;
                            if ui.add(egui::DragValue::new(&mut ch_disp).range(1..=16)).changed() {
                                self.midi_engine.config.channel = ch_disp.saturating_sub(1).min(15);
                            }

                            ui.checkbox(&mut self.midi_engine.config.live_tx, "LIVE TX");
                            ui.checkbox(&mut self.midi_engine.config.live_rx, "LIVE RX");
                        });
                    });
                ui.add_space(6.0);

                render_native_hub(ui, &mut self.hub, &self.theme, &self.store);

                // Flush all UI-originated parameter changes immediately out to hardware!
                let tx_sent = self.midi_engine.flush_store_changes(&self.hub, &self.store);
                if tx_sent > 0 {
                    if let Some(last) = self.midi_engine.activity_log.back() {
                        self.status_line = format!("TX · {} [{}]", last.summary, last.hex_bytes);
                    }
                }
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("OmniPatch Metro — My Studio & Hardware Parameter Hubs")
            .with_inner_size([1420.0, 840.0])
            .with_min_inner_size([1020.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "OmniPatch Metro Native",
        native_options,
        Box::new(|_cc| Ok(Box::new(MetroDesktopApp::default()))),
    )
}
