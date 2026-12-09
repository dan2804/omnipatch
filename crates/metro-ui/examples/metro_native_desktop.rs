use eframe::egui;
use metro_ui::{
    create_eventide_h3000_hub, create_juno_106_hub, create_mackie_d8b_hub,
    create_panasonic_wrda7_hub, create_roland_vmc7200_hub, create_strymon_bigsky_hub,
    create_tascam_dm4800_hub, create_triton_hub, create_yamaha_02r_hub, create_yamaha_dm2000_hub,
    native_ui::{
        apply_metro_style, device_class_color, hex_to_color32, metro_device_dropdown,
        metro_theme_dropdown, render_native_hub, MetroDeviceDropdownState, MetroDeviceOption,
        MetroThemeDropdownState,
    },
    DeviceClass, HardwarePaletteResolver, MetroHub, MetroTheme, ParameterStore, VibrancyMode,
};

const SHOWCASE_MODELS: &[(&str, &str)] = &[
    ("Roland", "Juno-106"),
    ("Roland", "TR-808"),
    ("Yamaha", "DX7-II FD"),
    ("Korg", "Triton Classic"),
    ("Strymon", "Strymon BigSky"),
    ("Chase Bliss", "CXM 1978"),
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

struct MetroDesktopApp {
    hub: MetroHub,
    theme: MetroTheme,
    store: ParameterStore,
    current_model: String,
    device_dropdown: MetroDeviceDropdownState,
    theme_dropdown: MetroThemeDropdownState,
}

impl Default for MetroDesktopApp {
    fn default() -> Self {
        let (hub, theme) = create_juno_106_hub();
        let store = ParameterStore::new();
        Self {
            hub,
            theme,
            store,
            current_model: "Juno-106".to_string(),
            device_dropdown: MetroDeviceDropdownState::default(),
            theme_dropdown: MetroThemeDropdownState::default(),
        }
    }
}

impl MetroDesktopApp {
    fn select_device(&mut self, mfg: &str, model: &str) {
        self.current_model = model.to_string();
        let prev_mode = self.theme.mode;
        self.theme = HardwarePaletteResolver::resolve(mfg, model);
        self.theme.mode = prev_mode;

        let mut new_hub = match DeviceClass::for_model(model) {
            DeviceClass::GuitarPedal => {
                let (mut h, _) = create_strymon_bigsky_hub();
                h.title = model.to_lowercase();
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
                let (mut h, _) = create_juno_106_hub();
                h.title = model.to_lowercase();
                h.manufacturer_badge = mfg.to_uppercase();
                h
            }
        };
        new_hub.apply_theme(&self.theme);
        self.hub = new_hub;
    }
}

impl eframe::App for MetroDesktopApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Enforce Windows 8 Metro geometry globally (0px border radius)
        apply_metro_style(ctx, &self.theme);

        // Single-line Metro Command Bar: Device Dropdown + Theme Dropdown (all 61 themes) + Vibrancy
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

                    ui.add_space(14.0);

                    let accent = hex_to_color32(&self.theme.palette.accent_primary);
                    let device_options: Vec<MetroDeviceOption<'_>> = SHOWCASE_MODELS
                        .iter()
                        .map(|&(mfg, model)| MetroDeviceOption {
                            manufacturer: mfg,
                            model,
                            class: DeviceClass::for_model(model),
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
                        let (mfg, model) = SHOWCASE_MODELS[idx];
                        self.select_device(mfg, model);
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

                    // Right-aligned Vibrancy Mode switcher + active 5-stripe palette indicator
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
                            .min_size(egui::vec2(52.0, 26.0));
                            if ui.add(btn).clicked() {
                                self.theme.mode = mode;
                            }
                        }
                    });
                });
            });

        // Bottom Windows 8 App Bar
        egui::TopBottomPanel::bottom("metro_app_bar")
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_black_alpha(200))
                    .inner_margin(egui::Margin::symmetric(16.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let actions = ["▶ audition", "💾 save", "⤓ export .syx", "⇄ compare a/b"];
                    for act in actions {
                        let btn = egui::Button::new(
                            egui::RichText::new(act).size(12.0).strong().color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_black_alpha(100))
                        .stroke(egui::Stroke::new(1.5f32, egui::Color32::from_gray(120)))
                        .rounding(egui::Rounding::ZERO);
                        ui.add(btn);
                        ui.add_space(6.0);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("SYNTHS · PEDALS · RACK FX · MIXERS · NATIVE RUST ENGINE")
                                .monospace()
                                .size(11.0)
                                .color(egui::Color32::from_gray(160)),
                        );
                    });
                });
            });

        // Central Panoramic Canvas
        egui::CentralPanel::default().show(ctx, |ui| {
            render_native_hub(ui, &mut self.hub, &self.theme, &self.store);
        });
    }
}

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("OmniPatch Metro — Synths, Pedals, Rack FX & Mixers")
            .with_inner_size([1360.0, 780.0])
            .with_min_inner_size([960.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "OmniPatch Metro Native",
        native_options,
        Box::new(|_cc| Ok(Box::new(MetroDesktopApp::default()))),
    )
}
