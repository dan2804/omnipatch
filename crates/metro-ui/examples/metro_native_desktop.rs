use eframe::egui;
use metro_ui::{
    create_juno_106_hub, create_triton_hub,
    native_ui::{apply_metro_style, render_native_hub},
    HardwarePaletteResolver, MetroHub, MetroTheme, ParameterStore,
};

struct MetroDesktopApp {
    hub: MetroHub,
    theme: MetroTheme,
    store: ParameterStore,
    current_model: String,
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
        }
    }
}

impl eframe::App for MetroDesktopApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Enforce Windows 8 Metro geometry globally (0px border radius)
        apply_metro_style(ctx, &self.theme);

        // Top Command Bar: Model switcher
        egui::TopBottomPanel::top("metro_top_bar")
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_black_alpha(180))
                    .inner_margin(egui::Margin::symmetric(16.0, 10.0)),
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

                    ui.add_space(20.0);
                    ui.label(
                        egui::RichText::new("Hardware Model:")
                            .strong()
                            .size(11.0)
                            .color(egui::Color32::from_gray(180)),
                    );

                    let models = [
                        ("Roland", "Juno-106"),
                        ("Roland", "TB-303"),
                        ("Roland", "TR-808"),
                        ("Yamaha", "DX7-II FD"),
                        ("Yamaha", "AN1x"),
                        ("Korg", "MS-20"),
                        ("Korg", "Triton Classic"),
                        ("Moog", "Subsequent 37"),
                        ("Sequential", "Prophet-5"),
                        ("Ensoniq", "Fizmo"),
                        ("Casio", "RZ-1"),
                    ];

                    for (mfg, model) in models {
                        let is_active = self.current_model == model;
                        let text_color = if is_active {
                            egui::Color32::BLACK
                        } else {
                            egui::Color32::WHITE
                        };
                        let fill = if is_active {
                            egui::Color32::WHITE
                        } else {
                            egui::Color32::from_black_alpha(80)
                        };

                        let btn = egui::Button::new(
                            egui::RichText::new(model).size(11.0).strong().color(text_color),
                        )
                        .fill(fill)
                        .rounding(egui::Rounding::ZERO);

                        if ui.add(btn).clicked() {
                            self.current_model = model.to_string();
                            self.theme = HardwarePaletteResolver::resolve(mfg, model);

                            // Switch hub architecture if full workstation vs analog and apply model theme
                            if model == "Triton Classic" {
                                let (mut new_hub, _) = create_triton_hub();
                                new_hub.apply_theme(&self.theme);
                                self.hub = new_hub;
                            } else {
                                let (mut new_hub, _) = create_juno_106_hub();
                                new_hub.title = model.to_lowercase();
                                new_hub.manufacturer_badge = mfg.to_uppercase();
                                new_hub.apply_theme(&self.theme);
                                self.hub = new_hub;
                            }
                        }
                    }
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
                            egui::RichText::new("NATIVE RUST ENGINE · CROSS-PLATFORM (MACOS/LINUX/WIN/BSD)")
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
            .with_title("OmniPatch Metro — Native Rust Synthesizer Studio")
            .with_inner_size([1280.0, 720.0])
            .with_min_inner_size([960.0, 540.0]),
        ..Default::default()
    };

    eframe::run_native(
        "OmniPatch Metro Native",
        native_options,
        Box::new(|_cc| Ok(Box::new(MetroDesktopApp::default()))),
    )
}
