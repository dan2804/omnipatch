#[cfg(feature = "native")]
pub mod native_ui {
    use egui::{
        pos2, vec2, Color32, Context, Id, Rect, Response, Rounding,
        Sense, Stroke, Ui, Visuals,
    };
    use crate::layout::{DeviceClass, MetroColumn, MetroHub};
    use crate::store::ParameterStore;
    use crate::theme::{MetroTheme, ThemeGroup, VibrancyMode};
    use crate::widget::WidgetType;

    /// Converts a hex color string like "#ff5500" or "#1c1527ff" into `egui::Color32`
    pub fn hex_to_color32(hex: &str) -> Color32 {
        let hex = hex.trim().trim_start_matches('#');
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
            Color32::from_rgb(r, g, b)
        } else if hex.len() == 8 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
            let a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255);
            Color32::from_rgba_unmultiplied(r, g, b, a)
        } else {
            Color32::WHITE
        }
    }

    /// Enforces strict Windows 8 Metro design language on an `egui::Context`
    /// - Zero curved corners (`Rounding::ZERO` globally)
    /// - High-contrast flat backgrounds
    /// - Crisp Segoe UI metrics
    pub fn apply_metro_style(ctx: &Context, theme: &MetroTheme) {
        let mut visuals = match theme.mode {
            VibrancyMode::SolidColor | VibrancyMode::NeonDark => Visuals::dark(),
            VibrancyMode::SurfaceLight => Visuals::light(),
        };

        // Strict Metro Geometry: 0px border radius across every single widget
        visuals.widgets.noninteractive.rounding = Rounding::ZERO;
        visuals.widgets.inactive.rounding = Rounding::ZERO;
        visuals.widgets.hovered.rounding = Rounding::ZERO;
        visuals.widgets.active.rounding = Rounding::ZERO;
        visuals.widgets.open.rounding = Rounding::ZERO;
        visuals.window_rounding = Rounding::ZERO;
        visuals.menu_rounding = Rounding::ZERO;
        visuals.window_shadow = egui::epaint::Shadow::NONE;
        visuals.popup_shadow = egui::epaint::Shadow::NONE;

        let page_bg = hex_to_color32(&theme.palette.page_bg);
        let accent = hex_to_color32(&theme.palette.accent_primary);

        visuals.panel_fill = page_bg;
        visuals.window_fill = Color32::from_rgb(16, 16, 20);
        visuals.window_stroke = Stroke::new(2.0f32, accent);
        visuals.selection.bg_fill = accent;

        ctx.set_visuals(visuals);
    }

    /// Persistent UI state for [`metro_theme_dropdown`] (search filter & category tab).
    #[derive(Debug, Default, Clone)]
    pub struct MetroThemeDropdownState {
        pub search: String,
        pub filter_group: Option<ThemeGroup>,
    }

    /// Persistent UI state for [`metro_device_dropdown`] (search filter & class tab).
    #[derive(Debug, Default, Clone)]
    pub struct MetroDeviceDropdownState {
        pub search: String,
        pub filter_class: Option<DeviceClass>,
    }

    /// Entry descriptor rendered inside [`metro_device_dropdown`].
    #[derive(Debug, Clone, Copy)]
    pub struct MetroDeviceOption<'a> {
        pub manufacturer: &'a str,
        pub model: &'a str,
        pub class: DeviceClass,
    }

    /// Returns the canonical high-contrast Metro accent color for a [`DeviceClass`].
    pub fn device_class_color(class: DeviceClass) -> Color32 {
        match class {
            DeviceClass::GuitarPedal => Color32::from_rgb(0, 87, 184),
            DeviceClass::RackEffects => Color32::from_rgb(16, 185, 129),
            DeviceClass::DigitalMixer => Color32::from_rgb(217, 119, 6),
            DeviceClass::DrumMachine => Color32::from_rgb(220, 38, 38),
            _ => Color32::from_rgb(255, 85, 0),
        }
    }

    /// Paints a crisp 0px 4-block Metro color swatch bar representing a theme's primary column colors.
    fn paint_theme_swatches(painter: &egui::Painter, origin: egui::Pos2, cell_w: f32, cell_h: f32, theme: &MetroTheme) {
        let cols = [
            hex_to_color32(&theme.palette.col1),
            hex_to_color32(&theme.palette.col2),
            hex_to_color32(&theme.palette.col3),
            hex_to_color32(&theme.palette.col4),
        ];
        for (i, col) in cols.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(origin.x + (i as f32 * cell_w), origin.y),
                vec2(cell_w, cell_h),
            );
            painter.rect_filled(r, Rounding::ZERO, *col);
        }
        let border_rect = Rect::from_min_size(origin, vec2(cell_w * 4.0, cell_h));
        painter.rect_stroke(border_rect, Rounding::ZERO, Stroke::new(1.0f32, Color32::from_white_alpha(80)));
    }

    /// Native Windows 8 Metro Theme Dropdown Menu.
    ///
    /// Replaces cluttered multi-row button strips with a single flat 0px command bar trigger
    /// showing a live 4-color swatch preview of the active palette. Clicking opens a crisp,
    /// searchable, category-grouped Metro flyout containing all 61 built-in hardware themes.
    ///
    /// Returns `true` when the user selects a different theme.
    pub fn metro_theme_dropdown(
        ui: &mut Ui,
        id_source: impl std::hash::Hash,
        active_theme: &mut MetroTheme,
        state: &mut MetroThemeDropdownState,
    ) -> bool {
        let popup_id = ui.make_persistent_id(id_source);
        let is_open = ui.memory(|m| m.is_popup_open(popup_id));
        let accent = hex_to_color32(&active_theme.palette.accent_primary);

        // Compact flat Metro trigger box (swatches + THEME label + active theme name + caret)
        let trigger_size = vec2(268.0, 30.0);
        let (rect, trigger_resp) = ui.allocate_exact_size(trigger_size, Sense::click());

        if trigger_resp.clicked() {
            ui.memory_mut(|m| m.toggle_popup(popup_id));
        }

        let painter = ui.painter();
        let bg_fill = if is_open {
            Color32::from_rgb(24, 24, 30)
        } else if trigger_resp.hovered() {
            Color32::from_black_alpha(170)
        } else {
            Color32::from_black_alpha(120)
        };
        let border_stroke = if is_open || trigger_resp.hovered() {
            Stroke::new(2.0f32, accent)
        } else {
            Stroke::new(1.5f32, Color32::from_white_alpha(110))
        };

        painter.rect_filled(rect, Rounding::ZERO, bg_fill);
        painter.rect_stroke(rect, Rounding::ZERO, border_stroke);

        // Left 4-color swatch bar
        paint_theme_swatches(
            painter,
            pos2(rect.min.x + 7.0, rect.center().y - 8.0),
            6.0,
            16.0,
            active_theme,
        );

        // Micro "THEME" tag + active theme name
        painter.text(
            pos2(rect.min.x + 38.0, rect.min.y + 8.5),
            egui::Align2::LEFT_CENTER,
            "THEME",
            egui::FontId::monospace(8.5),
            Color32::from_gray(165),
        );
        let display_name = if active_theme.name.len() > 24 {
            format!("{}…", &active_theme.name[..23])
        } else {
            active_theme.name.clone()
        };
        painter.text(
            pos2(rect.min.x + 38.0, rect.min.y + 20.5),
            egui::Align2::LEFT_CENTER,
            display_name,
            egui::FontId::proportional(12.0),
            Color32::WHITE,
        );

        // Caret indicator on right
        let caret = if is_open { "▲" } else { "▼" };
        painter.text(
            pos2(rect.max.x - 12.0, rect.center().y),
            egui::Align2::CENTER_CENTER,
            caret,
            egui::FontId::proportional(10.0),
            if is_open { accent } else { Color32::from_gray(200) },
        );

        let mut changed = false;

        egui::popup::popup_below_widget(
            ui,
            popup_id,
            &trigger_resp,
            egui::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_min_width(368.0);
                ui.set_max_width(368.0);

                let grouped = MetroTheme::grouped_builtin();
                let total_count: usize = grouped.iter().map(|(_, list)| list.len()).sum();
                let query = state.search.trim().to_lowercase();

                // Compute filtered count for header readout
                let filtered_count: usize = grouped
                    .iter()
                    .filter(|(g, _)| state.filter_group.is_none() || state.filter_group == Some(*g))
                    .flat_map(|(_, list)| list.iter())
                    .filter(|t| {
                        query.is_empty()
                            || t.name.to_lowercase().contains(&query)
                            || t.manufacturer_badge.to_lowercase().contains(&query)
                            || t.id.to_lowercase().contains(&query)
                    })
                    .count();

                ui.add_space(2.0);
                // Flyout Header
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("HARDWARE THEMES")
                            .monospace()
                            .strong()
                            .size(11.0)
                            .color(Color32::WHITE),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let count_label = if filtered_count == total_count {
                            format!(" {} PALETTES ", total_count)
                        } else {
                            format!(" {} / {} ", filtered_count, total_count)
                        };
                        ui.label(
                            egui::RichText::new(count_label)
                                .monospace()
                                .strong()
                                .size(10.0)
                                .color(Color32::WHITE)
                                .background_color(accent),
                        );
                    });
                });

                ui.add_space(6.0);

                // Search input row
                ui.horizontal(|ui| {
                    let has_search = !state.search.is_empty();
                    let edit = egui::TextEdit::singleline(&mut state.search)
                        .hint_text("Search themes (Juno, DM2000, Strymon, d8b)...")
                        .desired_width(if has_search { 324.0 } else { 354.0 });
                    ui.add(edit);

                    if has_search {
                        let clear_btn = egui::Button::new(
                            egui::RichText::new("✕").strong().size(11.0).color(Color32::WHITE),
                        )
                        .fill(Color32::from_gray(55))
                        .rounding(Rounding::ZERO)
                        .min_size(vec2(24.0, 22.0));
                        if ui.add(clear_btn).clicked() {
                            state.search.clear();
                        }
                    }
                });

                ui.add_space(6.0);

                // Metro Category Filter Tabs (ALL | SYNTHS | PEDALS / FX | MIXERS)
                ui.horizontal(|ui| {
                    let tabs: [(Option<ThemeGroup>, &str); 4] = [
                        (None, "ALL"),
                        (Some(ThemeGroup::SynthsAndDrums), ThemeGroup::SynthsAndDrums.short_label()),
                        (Some(ThemeGroup::PedalsAndRackFx), ThemeGroup::PedalsAndRackFx.short_label()),
                        (Some(ThemeGroup::DigitalMixers), ThemeGroup::DigitalMixers.short_label()),
                    ];
                    let tab_w = (354.0 - 9.0) / 4.0;
                    for (group_opt, label) in tabs {
                        let selected = state.filter_group == group_opt;
                        let (fill, fg) = if selected {
                            (Color32::WHITE, Color32::BLACK)
                        } else {
                            (Color32::from_rgb(32, 32, 40), Color32::from_gray(205))
                        };
                        let btn = egui::Button::new(
                            egui::RichText::new(label).monospace().strong().size(10.0).color(fg),
                        )
                        .fill(fill)
                        .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(45)))
                        .rounding(Rounding::ZERO)
                        .min_size(vec2(tab_w, 24.0));
                        if ui.add(btn).clicked() {
                            state.filter_group = group_opt;
                        }
                    }
                });

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);

                // Scrollable flat Metro theme list
                egui::ScrollArea::vertical()
                    .id_salt(Id::new("metro_theme_dropdown_scroll").with(popup_id))
                    .max_height(360.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let mut any_rendered = false;

                        for (group, themes) in grouped {
                            if let Some(filter) = state.filter_group {
                                if filter != *group {
                                    continue;
                                }
                            }

                            let matches: Vec<&MetroTheme> = themes
                                .iter()
                                .filter(|t| {
                                    query.is_empty()
                                        || t.name.to_lowercase().contains(&query)
                                        || t.manufacturer_badge.to_lowercase().contains(&query)
                                        || t.id.to_lowercase().contains(&query)
                                })
                                .collect();

                            if matches.is_empty() {
                                continue;
                            }
                            any_rendered = true;

                            // Group Section Header
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(group.label())
                                        .monospace()
                                        .strong()
                                        .size(10.0)
                                        .color(accent),
                                );
                                ui.label(
                                    egui::RichText::new(format!("({})", matches.len()))
                                        .monospace()
                                        .size(10.0)
                                        .color(Color32::from_gray(140)),
                                );
                            });
                            ui.add_space(3.0);

                            for theme in matches {
                                let is_active = theme.id == active_theme.id;
                                let row_w = ui.available_width();
                                let (row_rect, row_resp) =
                                    ui.allocate_exact_size(vec2(row_w, 30.0), Sense::click());

                                let rp = ui.painter();
                                let row_bg = if is_active {
                                    Color32::WHITE
                                } else if row_resp.hovered() {
                                    Color32::from_rgb(42, 42, 54)
                                } else {
                                    Color32::from_rgb(22, 22, 28)
                                };
                                rp.rect_filled(row_rect, Rounding::ZERO, row_bg);

                                // Left 4px theme accent rail
                                let rail_color = hex_to_color32(&theme.palette.col1);
                                rp.rect_filled(
                                    Rect::from_min_size(row_rect.min, vec2(4.0, row_rect.height())),
                                    Rounding::ZERO,
                                    rail_color,
                                );

                                // 4-color Metro palette swatch
                                paint_theme_swatches(
                                    rp,
                                    pos2(row_rect.min.x + 10.0, row_rect.center().y - 7.0),
                                    7.0,
                                    14.0,
                                    theme,
                                );

                                // Theme name
                                let name_col = if is_active { Color32::BLACK } else { Color32::WHITE };
                                rp.text(
                                    pos2(row_rect.min.x + 46.0, row_rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    &theme.name,
                                    egui::FontId::proportional(12.5),
                                    name_col,
                                );

                                // Right-aligned active marker or manufacturer badge
                                let right_text = if is_active {
                                    "ACTIVE".to_string()
                                } else {
                                    theme.manufacturer_badge.clone()
                                };
                                let badge_col = if is_active {
                                    Color32::BLACK
                                } else {
                                    Color32::from_gray(150)
                                };
                                rp.text(
                                    pos2(row_rect.max.x - 8.0, row_rect.center().y),
                                    egui::Align2::RIGHT_CENTER,
                                    right_text,
                                    egui::FontId::monospace(9.5),
                                    badge_col,
                                );

                                if row_resp.clicked() {
                                    let prev_mode = active_theme.mode;
                                    *active_theme = theme.clone();
                                    active_theme.mode = prev_mode;
                                    changed = true;
                                    ui.memory_mut(|m| m.close_popup());
                                }
                                ui.add_space(2.0);
                            }
                        }

                        if !any_rendered {
                            ui.add_space(16.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new("No matching hardware themes")
                                        .size(12.0)
                                        .color(Color32::from_gray(150)),
                                );
                            });
                        }
                    });
            },
        );

        changed
    }

    /// Native Windows 8 Metro Device Switcher Dropdown.
    ///
    /// Keeps the top command bar to a single crisp line while exposing all showcase
    /// synths, guitar pedals, rack FX, and digital mixers with class filters and search.
    ///
    /// Returns `Some(index)` into `devices` when the user selects a device.
    pub fn metro_device_dropdown(
        ui: &mut Ui,
        id_source: impl std::hash::Hash,
        devices: &[MetroDeviceOption<'_>],
        active_model: &str,
        active_class: DeviceClass,
        accent_color: Color32,
        state: &mut MetroDeviceDropdownState,
    ) -> Option<usize> {
        let popup_id = ui.make_persistent_id(id_source);
        let is_open = ui.memory(|m| m.is_popup_open(popup_id));
        let class_color = device_class_color(active_class);

        let trigger_size = vec2(236.0, 30.0);
        let (rect, trigger_resp) = ui.allocate_exact_size(trigger_size, Sense::click());

        if trigger_resp.clicked() {
            ui.memory_mut(|m| m.toggle_popup(popup_id));
        }

        let painter = ui.painter();
        let bg_fill = if is_open {
            Color32::from_rgb(24, 24, 30)
        } else if trigger_resp.hovered() {
            Color32::from_black_alpha(170)
        } else {
            Color32::from_black_alpha(120)
        };
        let border_stroke = if is_open || trigger_resp.hovered() {
            Stroke::new(2.0f32, accent_color)
        } else {
            Stroke::new(1.5f32, Color32::from_white_alpha(110))
        };

        painter.rect_filled(rect, Rounding::ZERO, bg_fill);
        painter.rect_stroke(rect, Rounding::ZERO, border_stroke);

        // Left class color bar
        painter.rect_filled(
            Rect::from_min_size(rect.min, vec2(6.0, rect.height())),
            Rounding::ZERO,
            class_color,
        );

        painter.text(
            pos2(rect.min.x + 14.0, rect.min.y + 8.5),
            egui::Align2::LEFT_CENTER,
            format!("DEVICE · {}", active_class.short_badge()),
            egui::FontId::monospace(8.5),
            Color32::from_gray(165),
        );
        let display_model = if active_model.len() > 22 {
            format!("{}…", &active_model[..21])
        } else {
            active_model.to_string()
        };
        painter.text(
            pos2(rect.min.x + 14.0, rect.min.y + 20.5),
            egui::Align2::LEFT_CENTER,
            display_model,
            egui::FontId::proportional(12.0),
            Color32::WHITE,
        );

        let caret = if is_open { "▲" } else { "▼" };
        painter.text(
            pos2(rect.max.x - 12.0, rect.center().y),
            egui::Align2::CENTER_CENTER,
            caret,
            egui::FontId::proportional(10.0),
            if is_open { accent_color } else { Color32::from_gray(200) },
        );

        let mut picked = None;

        egui::popup::popup_below_widget(
            ui,
            popup_id,
            &trigger_resp,
            egui::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_min_width(340.0);
                ui.set_max_width(340.0);

                let query = state.search.trim().to_lowercase();

                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("HARDWARE STUDIO DEVICES")
                            .monospace()
                            .strong()
                            .size(11.0)
                            .color(Color32::WHITE),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!(" {} UNITS ", devices.len()))
                                .monospace()
                                .strong()
                                .size(10.0)
                                .color(Color32::WHITE)
                                .background_color(class_color),
                        );
                    });
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let has_search = !state.search.is_empty();
                    let edit = egui::TextEdit::singleline(&mut state.search)
                        .hint_text("Filter hardware (Juno, BigSky, H3000, 02R, d8b)...")
                        .desired_width(if has_search { 296.0 } else { 326.0 });
                    ui.add(edit);

                    if has_search {
                        let clear_btn = egui::Button::new(
                            egui::RichText::new("✕").strong().size(11.0).color(Color32::WHITE),
                        )
                        .fill(Color32::from_gray(55))
                        .rounding(Rounding::ZERO)
                        .min_size(vec2(24.0, 22.0));
                        if ui.add(clear_btn).clicked() {
                            state.search.clear();
                        }
                    }
                });

                ui.add_space(6.0);
                // Class filter tabs
                ui.horizontal(|ui| {
                    let tabs: [(Option<DeviceClass>, &str); 5] = [
                        (None, "ALL"),
                        (Some(DeviceClass::Synthesizer), "SYNTH"),
                        (Some(DeviceClass::GuitarPedal), "PEDAL"),
                        (Some(DeviceClass::RackEffects), "FX"),
                        (Some(DeviceClass::DigitalMixer), "MIXER"),
                    ];
                    let tab_w = (326.0 - 12.0) / 5.0;
                    for (cls_opt, lbl) in tabs {
                        let selected = state.filter_class == cls_opt;
                        let (fill, fg) = if selected {
                            (Color32::WHITE, Color32::BLACK)
                        } else {
                            (Color32::from_rgb(32, 32, 40), Color32::from_gray(205))
                        };
                        let btn = egui::Button::new(
                            egui::RichText::new(lbl).monospace().strong().size(9.5).color(fg),
                        )
                        .fill(fill)
                        .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(45)))
                        .rounding(Rounding::ZERO)
                        .min_size(vec2(tab_w, 24.0));
                        if ui.add(btn).clicked() {
                            state.filter_class = cls_opt;
                        }
                    }
                });

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);

                egui::ScrollArea::vertical()
                    .id_salt(Id::new("metro_device_dropdown_scroll").with(popup_id))
                    .max_height(340.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (idx, dev) in devices.iter().enumerate() {
                            if let Some(cls) = state.filter_class {
                                let matches_cls = match cls {
                                    DeviceClass::Synthesizer => matches!(
                                        dev.class,
                                        DeviceClass::Synthesizer | DeviceClass::DrumMachine
                                    ),
                                    other => dev.class == other,
                                };
                                if !matches_cls {
                                    continue;
                                }
                            }
                            if !query.is_empty()
                                && !dev.model.to_lowercase().contains(&query)
                                && !dev.manufacturer.to_lowercase().contains(&query)
                            {
                                continue;
                            }

                            let is_active = dev.model == active_model;
                            let row_w = ui.available_width();
                            let (row_rect, row_resp) =
                                ui.allocate_exact_size(vec2(row_w, 28.0), Sense::click());

                            let rp = ui.painter();
                            let row_bg = if is_active {
                                Color32::WHITE
                            } else if row_resp.hovered() {
                                Color32::from_rgb(42, 42, 54)
                            } else {
                                Color32::from_rgb(22, 22, 28)
                            };
                            rp.rect_filled(row_rect, Rounding::ZERO, row_bg);

                            let tag_col = device_class_color(dev.class);
                            rp.rect_filled(
                                Rect::from_min_size(row_rect.min, vec2(4.0, row_rect.height())),
                                Rounding::ZERO,
                                tag_col,
                            );

                            let text_col = if is_active { Color32::BLACK } else { Color32::WHITE };
                            rp.text(
                                pos2(row_rect.min.x + 12.0, row_rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                format!("{}  {}", dev.manufacturer.to_uppercase(), dev.model),
                                egui::FontId::proportional(12.0),
                                text_col,
                            );

                            let right_badge = if is_active {
                                "LOADED"
                            } else {
                                dev.class.short_badge()
                            };
                            rp.text(
                                pos2(row_rect.max.x - 8.0, row_rect.center().y),
                                egui::Align2::RIGHT_CENTER,
                                right_badge,
                                egui::FontId::monospace(9.5),
                                if is_active { Color32::BLACK } else { tag_col },
                            );

                            if row_resp.clicked() {
                                picked = Some(idx);
                                ui.memory_mut(|m| m.close_popup());
                            }
                            ui.add_space(2.0);
                        }
                    });
            },
        );

        picked
    }

    /// Native Windows 8 Metro Slider
    /// Thick colored accent track, filled region, rectangular thumb with hover lift,
    /// and Segoe UI Light digit readout.
    pub fn metro_slider(
        ui: &mut Ui,
        label: &str,
        value: &mut i64,
        min: i64,
        max: i64,
        accent_color: Color32,
        unit: Option<&str>,
    ) -> Response {
        ui.vertical(|ui| {
            // Label and Readout header
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(label).strong().size(12.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let text = match unit {
                        Some(u) => format!("{}{}", value, u),
                        None => format!("{}", value),
                    };
                    ui.label(
                        egui::RichText::new(text)
                            .monospace()
                            .strong()
                            .size(12.0)
                            .color(Color32::WHITE)
                            .background_color(accent_color),
                    );
                });
            });

            ui.add_space(3.0);

            // Slider Track Geometry
            let desired_size = vec2(ui.available_width(), 16.0);
            let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());

            let painter = ui.painter();
            let track_height = 8.0;
            let track_y = rect.center().y - (track_height / 2.0);
            let track_rect = Rect::from_min_size(pos2(rect.min.x, track_y), vec2(rect.width(), track_height));

            // Background track (dark groove)
            painter.rect_filled(track_rect, Rounding::ZERO, Color32::from_black_alpha(100));

            // Handle user interaction
            if (response.clicked() || response.dragged()) && rect.width() > 0.0 {
                if let Some(mouse_pos) = response.interact_pointer_pos() {
                    let pct = ((mouse_pos.x - rect.min.x) / rect.width()).clamp(0.0, 1.0);
                    let new_val = (min + (pct as f64 * (max - min) as f64).round() as i64).clamp(min, max);
                    if new_val != *value {
                        *value = new_val;
                        response.mark_changed();
                    }
                }
            }

            // Fill proportion
            let pct = if max > min {
                ((*value - min) as f32 / (max - min) as f32).clamp(0.0, 1.0)
            } else {
                0.5
            };

            // Filled accent track
            let fill_width = rect.width() * pct;
            let fill_rect = Rect::from_min_size(pos2(rect.min.x, track_y), vec2(fill_width, track_height));
            painter.rect_filled(fill_rect, Rounding::ZERO, Color32::WHITE);

            // Rectangular Metro Thumb (12x22px)
            let thumb_width = 12.0;
            let thumb_height = 22.0;
            let thumb_x = rect.min.x + fill_width - (thumb_width / 2.0);
            let thumb_y = rect.center().y - (thumb_height / 2.0);
            let thumb_rect = Rect::from_min_size(pos2(thumb_x, thumb_y), vec2(thumb_width, thumb_height));

            let thumb_fill = if response.hovered() || response.dragged() {
                Color32::WHITE
            } else {
                Color32::from_gray(240)
            };
            painter.rect_filled(thumb_rect, Rounding::ZERO, thumb_fill);
            painter.rect_stroke(thumb_rect, Rounding::ZERO, Stroke::new(2.0f32, Color32::BLACK));

            ui.add_space(6.0);
            response
        })
        .inner
    }

    /// Native Windows 8 WinRT Toggle Switch
    pub fn metro_toggle(
        ui: &mut Ui,
        label: &str,
        value: &mut bool,
        _accent_color: Color32,
    ) -> Response {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(label).strong().size(12.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let box_size = vec2(46.0, 22.0);
                let (rect, mut response) = ui.allocate_exact_size(box_size, Sense::click());

                if response.clicked() {
                    *value = !*value;
                    response.mark_changed();
                }

                let painter = ui.painter();
                let (bg_color, thumb_x, thumb_color) = if *value {
                    (Color32::WHITE, rect.max.x - 14.0, Color32::BLACK)
                } else {
                    (Color32::from_black_alpha(80), rect.min.x + 2.0, Color32::WHITE)
                };

                // Border Box
                painter.rect_filled(rect, Rounding::ZERO, bg_color);
                painter.rect_stroke(rect, Rounding::ZERO, Stroke::new(2.0f32, Color32::WHITE));

                // Sliding Thumb
                let thumb_rect = Rect::from_min_size(pos2(thumb_x, rect.min.y + 2.0), vec2(12.0, 18.0));
                painter.rect_filled(thumb_rect, Rounding::ZERO, thumb_color);

                let status_text = if *value { "ON" } else { "OFF" };
                ui.label(egui::RichText::new(status_text).strong().size(11.0));
                response
            })
            .inner
        })
        .inner
    }

    /// Native Metro Segmented Button Group; returns `true` if selection changed
    pub fn metro_segmented_buttons(
        ui: &mut Ui,
        label: &str,
        options: &[String],
        selected_idx: &mut usize,
        _accent_color: Color32,
    ) -> bool {
        let mut changed = false;
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(label).strong().size(11.0).color(Color32::from_gray(210)));
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let btn_width = (ui.available_width() - ((options.len().max(1) - 1) as f32 * 2.0))
                    / options.len().max(1) as f32;
                for (idx, opt) in options.iter().enumerate() {
                    let is_active = idx == *selected_idx;
                    let (fill, text_color, stroke) = if is_active {
                        (Color32::WHITE, Color32::BLACK, Stroke::new(2.0f32, Color32::WHITE))
                    } else {
                        (Color32::from_black_alpha(60), Color32::WHITE, Stroke::new(1.0f32, Color32::from_gray(100)))
                    };

                    let btn = egui::Button::new(
                        egui::RichText::new(opt).strong().size(12.0).color(text_color),
                    )
                    .fill(fill)
                    .stroke(stroke)
                    .rounding(Rounding::ZERO)
                    .min_size(vec2(btn_width, 28.0));

                    if ui.add(btn).clicked() && *selected_idx != idx {
                        *selected_idx = idx;
                        changed = true;
                    }
                }
            });
            ui.add_space(6.0);
        });
        changed
    }

    /// Native Interactive ADSR Envelope Canvas
    /// Decomposes the fill into convex segments so concave decay-to-sustain dips render cleanly.
    pub fn metro_envelope_curve(
        ui: &mut Ui,
        att: i64,
        dec: i64,
        sus: i64,
        rel: i64,
        curve_color: Color32,
    ) {
        let desired_size = vec2(ui.available_width(), 85.0);
        let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());
        let painter = ui.painter();

        // Background card
        painter.rect_filled(rect, Rounding::ZERO, Color32::from_black_alpha(80));
        painter.rect_stroke(rect, Rounding::ZERO, Stroke::new(1.5f32, curve_color));

        let pad = 8.0;
        let w = (rect.width() - (pad * 2.0)).max(1.0);
        let h = (rect.height() - (pad * 2.0)).max(1.0);
        let base_y = rect.max.y - pad;

        let att_n = (att.clamp(0, 127) as f32) / 127.0;
        let dec_n = (dec.clamp(0, 127) as f32) / 127.0;
        let sus_n = (sus.clamp(0, 127) as f32) / 127.0;
        let rel_n = (rel.clamp(0, 127) as f32) / 127.0;

        let a_x = rect.min.x + pad + (att_n * (w * 0.25));
        let d_x = a_x + (dec_n * (w * 0.25));
        let s_y = base_y - (sus_n * h);
        let r_start_x = (rect.max.x - pad - (rel_n * (w * 0.35))).max(d_x);

        let p_start = pos2(rect.min.x + pad, base_y);
        let p_peak = pos2(a_x, rect.min.y + pad);
        let p_a_base = pos2(a_x, base_y);
        let p_sus_start = pos2(d_x, s_y);
        let p_d_base = pos2(d_x, base_y);
        let p_sus_end = pos2(r_start_x, s_y);
        let p_r_base = pos2(r_start_x, base_y);
        let p_end = pos2(rect.max.x - pad, base_y);

        // Convex segment fills (avoids concave polygon artifacts when sustain < 127)
        let fill_color = Color32::from_white_alpha(40);
        painter.add(egui::epaint::PathShape::convex_polygon(
            vec![p_start, p_peak, p_a_base],
            fill_color,
            Stroke::NONE,
        ));
        painter.add(egui::epaint::PathShape::convex_polygon(
            vec![p_a_base, p_peak, p_sus_start, p_d_base],
            fill_color,
            Stroke::NONE,
        ));
        painter.add(egui::epaint::PathShape::convex_polygon(
            vec![p_d_base, p_sus_start, p_sus_end, p_r_base],
            fill_color,
            Stroke::NONE,
        ));
        painter.add(egui::epaint::PathShape::convex_polygon(
            vec![p_r_base, p_sus_end, p_end],
            fill_color,
            Stroke::NONE,
        ));

        // Draw crisp white envelope outline
        painter.line_segment([p_start, p_peak], Stroke::new(3.0f32, Color32::WHITE));
        painter.line_segment([p_peak, p_sus_start], Stroke::new(3.0f32, Color32::WHITE));
        painter.line_segment([p_sus_start, p_sus_end], Stroke::new(3.0f32, Color32::WHITE));
        painter.line_segment([p_sus_end, p_end], Stroke::new(3.0f32, Color32::WHITE));
    }

    /// Native Metro Step Sequencer Grid (for arpeggiator / rhythm steps)
    pub fn metro_step_sequencer(
        ui: &mut Ui,
        id: &str,
        label: &str,
        steps: usize,
        store: &ParameterStore,
    ) {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(label).strong().size(11.0).color(Color32::from_gray(220)));
            ui.add_space(4.0);
            let cols = 8usize;
            let rows = steps.div_ceil(cols);
            let cell_w = ((ui.available_width() - ((cols - 1) as f32 * 4.0)) / cols as f32).max(24.0);

            for row in 0..rows {
                ui.horizontal(|ui| {
                    for c in 0..cols {
                        let step_idx = row * cols + c;
                        if step_idx >= steps {
                            break;
                        }
                        let step_key = format!("{}_step_{}", id, step_idx);
                        let is_active = store.get_bool(&step_key).unwrap_or(step_idx.is_multiple_of(4));
                        let (fill, text_color) = if is_active {
                            (Color32::WHITE, Color32::BLACK)
                        } else {
                            (Color32::from_black_alpha(90), Color32::WHITE)
                        };
                        let btn = egui::Button::new(
                            egui::RichText::new(format!("{}", step_idx + 1))
                                .monospace()
                                .strong()
                                .size(11.0)
                                .color(text_color),
                        )
                        .fill(fill)
                        .stroke(Stroke::new(1.0f32, Color32::from_gray(140)))
                        .rounding(Rounding::ZERO)
                        .min_size(vec2(cell_w, 28.0));

                        if ui.add(btn).clicked() {
                            store.set_bool(&step_key, !is_active);
                        }
                    }
                });
                ui.add_space(3.0);
            }
            ui.add_space(6.0);
        });
    }

    /// Native Metro Vertical Channel Fader Strip (for Digital Mixers)
    /// Includes vertical fader track, segmented LED dB meter, Pan slider, Mute (Red) & Solo (Amber).
    #[allow(clippy::too_many_arguments)]
    pub fn metro_fader_strip(
        ui: &mut Ui,
        id: &str,
        label: &str,
        channel_num: u8,
        min_db: i64,
        max_db: i64,
        pan_id: &str,
        mute_id: &str,
        solo_id: &str,
        meter_level: u8,
        default_db: i64,
        store: &ParameterStore,
    ) {
        let mut db_val = store.get_i64(id).unwrap_or(default_db);
        let muted = store.get_bool(mute_id).unwrap_or(false);
        let soloed = store.get_bool(solo_id).unwrap_or(false);
        let mut pan = store.get_i64(pan_id).unwrap_or(0);

        egui::Frame::none()
            .fill(Color32::from_black_alpha(95))
            .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(45)))
            .inner_margin(egui::Margin::same(8.0))
            .rounding(Rounding::ZERO)
            .show(ui, |ui| {
                ui.set_width(74.0);
                ui.vertical_centered(|ui| {
                    // Channel badge & name
                    ui.label(
                        egui::RichText::new(format!("CH {:02}", channel_num))
                            .monospace()
                            .size(10.0)
                            .color(Color32::from_gray(190)),
                    );
                    ui.label(
                        egui::RichText::new(label)
                            .strong()
                            .size(11.0)
                            .color(Color32::WHITE),
                    );
                    ui.add_space(4.0);

                    // Mute & Solo buttons
                    ui.horizontal(|ui| {
                        let m_fill = if muted { Color32::from_rgb(220, 38, 38) } else { Color32::from_black_alpha(120) };
                        let m_btn = egui::Button::new(egui::RichText::new("M").strong().size(11.0).color(Color32::WHITE))
                            .fill(m_fill)
                            .stroke(Stroke::new(1.0f32, Color32::from_gray(120)))
                            .rounding(Rounding::ZERO)
                            .min_size(vec2(26.0, 22.0));
                        if ui.add(m_btn).clicked() {
                            store.set_bool(mute_id, !muted);
                        }

                        let s_fill = if soloed { Color32::from_rgb(234, 179, 8) } else { Color32::from_black_alpha(120) };
                        let s_txt = if soloed { Color32::BLACK } else { Color32::WHITE };
                        let s_btn = egui::Button::new(egui::RichText::new("S").strong().size(11.0).color(s_txt))
                            .fill(s_fill)
                            .stroke(Stroke::new(1.0f32, Color32::from_gray(120)))
                            .rounding(Rounding::ZERO)
                            .min_size(vec2(26.0, 22.0));
                        if ui.add(s_btn).clicked() {
                            store.set_bool(solo_id, !soloed);
                        }
                    });
                    ui.add_space(4.0);

                    // Compact Pan bar (-64..63)
                    let (pan_rect, pan_resp) = ui.allocate_exact_size(vec2(58.0, 12.0), Sense::click_and_drag());
                    if (pan_resp.clicked() || pan_resp.dragged()) && pan_rect.width() > 0.0 {
                        if let Some(pos) = pan_resp.interact_pointer_pos() {
                            let pct = ((pos.x - pan_rect.min.x) / pan_rect.width()).clamp(0.0, 1.0);
                            pan = (-64 + (pct * 127.0).round() as i64).clamp(-64, 63);
                            store.set_i64(pan_id, pan);
                        }
                    }
                    let p_painter = ui.painter();
                    p_painter.rect_filled(pan_rect, Rounding::ZERO, Color32::from_black_alpha(140));
                    let pan_cx = pan_rect.min.x + ((pan + 64) as f32 / 127.0) * pan_rect.width();
                    p_painter.rect_filled(
                        Rect::from_center_size(pos2(pan_cx, pan_rect.center().y), vec2(5.0, 12.0)),
                        Rounding::ZERO,
                        Color32::from_rgb(56, 189, 248),
                    );
                    let pan_lbl = if pan == 0 {
                        "C".to_string()
                    } else if pan < 0 {
                        format!("L{}", -pan)
                    } else {
                        format!("R{}", pan)
                    };
                    ui.label(egui::RichText::new(pan_lbl).monospace().size(9.0).color(Color32::from_gray(200)));
                    ui.add_space(4.0);

                    // Vertical Fader + Segmented LED Meter side-by-side
                    let fader_h = 180.0;
                    let (fader_area, resp) = ui.allocate_exact_size(vec2(58.0, fader_h), Sense::click_and_drag());
                    if (resp.clicked() || resp.dragged()) && fader_area.height() > 0.0 {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            let pct = (1.0 - ((pos.y - fader_area.min.y) / fader_area.height())).clamp(0.0, 1.0);
                            let new_db = (min_db + (pct as f64 * (max_db - min_db) as f64).round() as i64).clamp(min_db, max_db);
                            if new_db != db_val {
                                db_val = new_db;
                                store.set_i64(id, db_val);
                            }
                        }
                    }

                    let painter = ui.painter();
                    // Fader groove on left half
                    let track_x = fader_area.min.x + 18.0;
                    let track_rect = Rect::from_min_size(pos2(track_x - 3.0, fader_area.min.y), vec2(6.0, fader_h));
                    painter.rect_filled(track_rect, Rounding::ZERO, Color32::from_black_alpha(180));

                    // Unity 0 dB tick line
                    let unity_pct = if max_db > min_db {
                        ((0 - min_db) as f32 / (max_db - min_db) as f32).clamp(0.0, 1.0)
                    } else {
                        0.85
                    };
                    let unity_y = fader_area.max.y - (unity_pct * fader_h);
                    painter.line_segment(
                        [pos2(track_x - 10.0, unity_y), pos2(track_x + 10.0, unity_y)],
                        Stroke::new(1.5f32, Color32::from_rgb(250, 204, 21)),
                    );

                    // Fader rectangular cap
                    let val_pct = if max_db > min_db {
                        ((db_val - min_db) as f32 / (max_db - min_db) as f32).clamp(0.0, 1.0)
                    } else {
                        0.5
                    };
                    let cap_y = (fader_area.max.y - (val_pct * fader_h)).clamp(fader_area.min.y + 8.0, fader_area.max.y - 8.0);
                    let cap_rect = Rect::from_center_size(pos2(track_x, cap_y), vec2(24.0, 14.0));
                    painter.rect_filled(cap_rect, Rounding::ZERO, Color32::WHITE);
                    painter.rect_stroke(cap_rect, Rounding::ZERO, Stroke::new(1.5f32, Color32::BLACK));
                    painter.line_segment(
                        [pos2(cap_rect.min.x + 3.0, cap_y), pos2(cap_rect.max.x - 3.0, cap_y)],
                        Stroke::new(1.5f32, Color32::BLACK),
                    );

                    // Segmented LED meter bar on right half
                    let meter_x = fader_area.min.x + 42.0;
                    let segments = 14usize;
                    let seg_h = (fader_h - (segments as f32 * 2.0)) / segments as f32;
                    let effective_pct = if muted {
                        0.0
                    } else {
                        ((meter_level as f32 / 100.0) * val_pct).clamp(0.0, 1.0)
                    };
                    let lit = (effective_pct * segments as f32).round() as usize;
                    for s in 0..segments {
                        let y = fader_area.max.y - ((s + 1) as f32 * (seg_h + 2.0));
                        let seg_rect = Rect::from_min_size(pos2(meter_x, y), vec2(10.0, seg_h));
                        let seg_color = if s < lit {
                            if s >= 12 {
                                Color32::from_rgb(239, 68, 68) // Red clip
                            } else if s >= 9 {
                                Color32::from_rgb(234, 179, 8) // Amber hot
                            } else {
                                Color32::from_rgb(34, 197, 94) // Emerald nominal
                            }
                        } else {
                            Color32::from_black_alpha(120)
                        };
                        painter.rect_filled(seg_rect, Rounding::ZERO, seg_color);
                    }

                    ui.add_space(4.0);
                    let db_txt = if db_val <= min_db {
                        "-∞ dB".to_string()
                    } else if db_val > 0 {
                        format!("+{} dB", db_val)
                    } else {
                        format!("{} dB", db_val)
                    };
                    ui.label(egui::RichText::new(db_txt).monospace().strong().size(11.0).color(Color32::WHITE));
                });
            });
    }

    /// Native Metro Guitar Pedal Stomp Footswitch with LED status bar
    pub fn metro_footswitch(
        ui: &mut Ui,
        label: &str,
        caption: &str,
        led_hex: &str,
        active: &mut bool,
    ) -> Response {
        let desired_size = vec2(ui.available_width(), 58.0);
        let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());

        if response.clicked() {
            *active = !*active;
            response.mark_changed();
        }

        let painter = ui.painter();
        let led_color = hex_to_color32(led_hex);
        let bg = if *active {
            Color32::from_black_alpha(150)
        } else {
            Color32::from_black_alpha(70)
        };
        let border_col = if *active { led_color } else { Color32::from_white_alpha(90) };

        painter.rect_filled(rect, Rounding::ZERO, bg);
        painter.rect_stroke(rect, Rounding::ZERO, Stroke::new(2.0f32, border_col));

        // Top LED light bar
        let led_bar = Rect::from_min_size(rect.min, vec2(rect.width(), 6.0));
        painter.rect_filled(
            led_bar,
            Rounding::ZERO,
            if *active { led_color } else { Color32::from_black_alpha(140) },
        );

        // Stomp cap circle on right
        let stomp_center = pos2(rect.max.x - 26.0, rect.center().y + 3.0);
        painter.circle_filled(stomp_center, 14.0, Color32::from_gray(200));
        painter.circle_stroke(stomp_center, 14.0, Stroke::new(2.0f32, Color32::BLACK));
        painter.circle_filled(stomp_center, 6.0, if *active { led_color } else { Color32::from_gray(90) });

        // Text labels on left
        painter.text(
            pos2(rect.min.x + 12.0, rect.min.y + 20.0),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(14.0),
            Color32::WHITE,
        );
        let state_str = if *active { format!("{} · ENGAGED", caption) } else { format!("{} · BYPASSED", caption) };
        painter.text(
            pos2(rect.min.x + 12.0, rect.min.y + 40.0),
            egui::Align2::LEFT_CENTER,
            state_str,
            egui::FontId::monospace(10.0),
            if *active { led_color } else { Color32::from_gray(180) },
        );

        ui.add_space(6.0);
        response
    }

    /// Native Interactive 4-Band Parametric EQ Response Curve Canvas
    pub fn metro_parametric_eq(
        ui: &mut Ui,
        low_db: i64,
        low_mid_db: i64,
        high_mid_db: i64,
        high_db: i64,
        accent: Color32,
    ) {
        let desired_size = vec2(ui.available_width(), 110.0);
        let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());
        let painter = ui.painter();

        painter.rect_filled(rect, Rounding::ZERO, Color32::from_black_alpha(120));
        painter.rect_stroke(rect, Rounding::ZERO, Stroke::new(1.5f32, accent));

        let pad = 10.0;
        let w = (rect.width() - pad * 2.0).max(1.0);
        let h = (rect.height() - pad * 2.0).max(1.0);
        let mid_y = rect.min.y + pad + (h * 0.5);

        // 0 dB horizontal reference line & vertical frequency grid
        painter.line_segment(
            [pos2(rect.min.x + pad, mid_y), pos2(rect.max.x - pad, mid_y)],
            Stroke::new(1.0f32, Color32::from_white_alpha(70)),
        );
        for frac in [0.15f32, 0.38, 0.65, 0.88] {
            let gx = rect.min.x + pad + (w * frac);
            painter.line_segment(
                [pos2(gx, rect.min.y + pad), pos2(gx, rect.max.y - pad)],
                Stroke::new(1.0f32, Color32::from_white_alpha(30)),
            );
        }

        // Compute smooth 4-band summed Gaussian EQ response (-15..+15 dB)
        let bands = [
            (0.15f32, low_db.clamp(-15, 15) as f32, 0.14f32),
            (0.38f32, low_mid_db.clamp(-15, 15) as f32, 0.14f32),
            (0.65f32, high_mid_db.clamp(-15, 15) as f32, 0.14f32),
            (0.88f32, high_db.clamp(-15, 15) as f32, 0.14f32),
        ];

        let samples = 40usize;
        let mut pts = Vec::with_capacity(samples + 1);
        for i in 0..=samples {
            let x_norm = i as f32 / samples as f32;
            let mut db_sum = 0.0f32;
            for &(center, gain, width) in &bands {
                let d = (x_norm - center) / width;
                db_sum += gain * (-0.5 * d * d).exp();
            }
            let clamped = db_sum.clamp(-15.0, 15.0);
            let x = rect.min.x + pad + (x_norm * w);
            let y = mid_y - ((clamped / 15.0) * (h * 0.45));
            pts.push(pos2(x, y));
        }

        for pair in pts.windows(2) {
            painter.line_segment([pair[0], pair[1]], Stroke::new(2.5f32, Color32::WHITE));
        }

        // Draw control dots for the 4 bands
        for &(center, gain, _) in &bands {
            let bx = rect.min.x + pad + (center * w);
            let by = mid_y - ((gain / 15.0) * (h * 0.45));
            painter.circle_filled(pos2(bx, by), 4.0, accent);
            painter.circle_stroke(pos2(bx, by), 4.0, Stroke::new(1.5f32, Color32::WHITE));
        }

        // Frequency axis labels
        for (frac, lbl) in [(0.15f32, "80Hz"), (0.38, "350Hz"), (0.65, "2.5kHz"), (0.88, "10kHz")] {
            painter.text(
                pos2(rect.min.x + pad + w * frac, rect.max.y - 6.0),
                egui::Align2::CENTER_BOTTOM,
                lbl,
                egui::FontId::monospace(9.0),
                Color32::from_gray(200),
            );
        }

        ui.add_space(6.0);
    }

    /// Native Metro Signal Routing Diagram & Topology Selector (for Rack FX & Multi-FX)
    pub fn metro_routing_matrix(
        ui: &mut Ui,
        label: &str,
        topologies: &[String],
        selected_idx: &mut usize,
        accent: Color32,
    ) -> bool {
        let mut changed = false;
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(label).strong().size(11.0).color(Color32::from_gray(220)));
            ui.add_space(4.0);

            // Live Signal Flow Diagram Canvas
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 82.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(rect, Rounding::ZERO, Color32::from_black_alpha(120));
            painter.rect_stroke(rect, Rounding::ZERO, Stroke::new(1.5f32, Color32::from_white_alpha(80)));

            let cy = rect.center().y;
            let in_pt = pos2(rect.min.x + 22.0, cy);
            let out_pt = pos2(rect.max.x - 24.0, cy);
            let is_parallel = *selected_idx % 2 == 1;

            // IN and OUT badges
            painter.text(in_pt, egui::Align2::CENTER_CENTER, "IN", egui::FontId::monospace(10.0), Color32::WHITE);
            painter.text(out_pt, egui::Align2::CENTER_CENTER, "OUT", egui::FontId::monospace(10.0), Color32::WHITE);

            if is_parallel {
                // Parallel A || B
                let box_a = Rect::from_center_size(pos2(rect.center().x, cy - 18.0), vec2(84.0, 24.0));
                let box_b = Rect::from_center_size(pos2(rect.center().x, cy + 18.0), vec2(84.0, 24.0));
                let split_x = rect.min.x + 44.0;
                let merge_x = rect.max.x - 46.0;
                let wire = Stroke::new(2.0f32, Color32::WHITE);
                painter.line_segment([pos2(in_pt.x + 12.0, cy), pos2(split_x, cy)], wire);
                painter.line_segment([pos2(split_x, cy - 18.0), pos2(split_x, cy + 18.0)], wire);
                painter.line_segment([pos2(split_x, cy - 18.0), pos2(box_a.min.x, cy - 18.0)], wire);
                painter.line_segment([pos2(split_x, cy + 18.0), pos2(box_b.min.x, cy + 18.0)], wire);
                painter.line_segment([pos2(box_a.max.x, cy - 18.0), pos2(merge_x, cy - 18.0)], wire);
                painter.line_segment([pos2(box_b.max.x, cy + 18.0), pos2(merge_x, cy + 18.0)], wire);
                painter.line_segment([pos2(merge_x, cy - 18.0), pos2(merge_x, cy + 18.0)], wire);
                painter.line_segment([pos2(merge_x, cy), pos2(out_pt.x - 14.0, cy)], wire);

                painter.rect_filled(box_a, Rounding::ZERO, accent);
                painter.rect_stroke(box_a, Rounding::ZERO, Stroke::new(1.5f32, Color32::WHITE));
                painter.text(box_a.center(), egui::Align2::CENTER_CENTER, "DSP ENGINE A", egui::FontId::monospace(10.0), Color32::WHITE);

                painter.rect_filled(box_b, Rounding::ZERO, Color32::from_rgb(51, 65, 85));
                painter.rect_stroke(box_b, Rounding::ZERO, Stroke::new(1.5f32, Color32::WHITE));
                painter.text(box_b.center(), egui::Align2::CENTER_CENTER, "DSP ENGINE B", egui::FontId::monospace(10.0), Color32::WHITE);
            } else {
                // Series A -> B
                let box_a = Rect::from_center_size(pos2(rect.center().x - 46.0, cy), vec2(74.0, 28.0));
                let box_b = Rect::from_center_size(pos2(rect.center().x + 46.0, cy), vec2(74.0, 28.0));
                let wire = Stroke::new(2.0f32, Color32::WHITE);
                painter.line_segment([pos2(in_pt.x + 12.0, cy), pos2(box_a.min.x, cy)], wire);
                painter.line_segment([pos2(box_a.max.x, cy), pos2(box_b.min.x, cy)], wire);
                painter.line_segment([pos2(box_b.max.x, cy), pos2(out_pt.x - 14.0, cy)], wire);

                painter.rect_filled(box_a, Rounding::ZERO, accent);
                painter.rect_stroke(box_a, Rounding::ZERO, Stroke::new(1.5f32, Color32::WHITE));
                painter.text(box_a.center(), egui::Align2::CENTER_CENTER, "ENGINE A", egui::FontId::monospace(10.0), Color32::WHITE);

                painter.rect_filled(box_b, Rounding::ZERO, Color32::from_rgb(51, 65, 85));
                painter.rect_stroke(box_b, Rounding::ZERO, Stroke::new(1.5f32, Color32::WHITE));
                painter.text(box_b.center(), egui::Align2::CENTER_CENTER, "ENGINE B", egui::FontId::monospace(10.0), Color32::WHITE);
            }

            ui.add_space(6.0);
            if metro_segmented_buttons(ui, "Topology Mode", topologies, selected_idx, accent) {
                changed = true;
            }
        });
        changed
    }

    /// Renders a single Metro panoramic column natively
    pub fn render_native_column(
        ui: &mut Ui,
        col: &MetroColumn,
        _theme: &MetroTheme,
        store: &ParameterStore,
    ) {
        let col_bg = hex_to_color32(&col.color);
        let text_color = hex_to_color32(&col.text_color);

        let frame = egui::Frame::none()
            .fill(col_bg)
            .inner_margin(egui::Margin::same(16.0))
            .rounding(Rounding::ZERO);

        frame.show(ui, |ui| {
            ui.set_width(col.width_px as f32);
            ui.set_min_height(480.0);

            // Column Header
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(&col.title)
                        .size(22.0)
                        .color(text_color)
                        .strong(),
                );
                if let Some(sub) = &col.subtitle {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(sub)
                                .monospace()
                                .size(11.0)
                                .color(text_color),
                        );
                    });
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            // Render parameters inside column (group consecutive FaderStrips horizontally like a real console bay)
            let mut idx = 0;
            while idx < col.parameters.len() {
                if matches!(col.parameters[idx].widget, WidgetType::FaderStrip { .. }) {
                    ui.horizontal(|ui| {
                        while idx < col.parameters.len() {
                            if let WidgetType::FaderStrip {
                                channel_num,
                                min_db,
                                max_db,
                                pan_id,
                                mute_id,
                                solo_id,
                                meter_level,
                            } = &col.parameters[idx].widget
                            {
                                let param = &col.parameters[idx];
                                let default_db = param.default_value.as_i64().unwrap_or(0);
                                metro_fader_strip(
                                    ui,
                                    &param.id,
                                    &param.name,
                                    *channel_num,
                                    *min_db,
                                    *max_db,
                                    pan_id,
                                    mute_id,
                                    solo_id,
                                    *meter_level,
                                    default_db,
                                    store,
                                );
                                ui.add_space(6.0);
                                idx += 1;
                            } else {
                                break;
                            }
                        }
                    });
                    continue;
                }

                let param = &col.parameters[idx];
                match &param.widget {
                    WidgetType::Slider { min, max, unit, .. } => {
                        let mut val = store.get_i64(&param.id).unwrap_or(
                            param.default_value.as_i64().unwrap_or(*min),
                        );
                        if metro_slider(ui, &param.name, &mut val, *min, *max, col_bg, unit.as_deref()).changed() {
                            store.set_i64(&param.id, val);
                        }
                    }
                    WidgetType::Toggle { .. } => {
                        let mut val = store.get_bool(&param.id).unwrap_or(
                            param.default_value.as_bool().unwrap_or(true),
                        );
                        if metro_toggle(ui, &param.name, &mut val, col_bg).changed() {
                            store.set_bool(&param.id, val);
                        }
                    }
                    WidgetType::SegmentGroup { options } => {
                        let default_idx = param
                            .default_value
                            .as_str()
                            .and_then(|s| options.iter().position(|o| o == s))
                            .or_else(|| param.default_value.as_u64().map(|n| n as usize))
                            .unwrap_or(0);
                        let mut sel = store
                            .get_i64(&param.id)
                            .map(|v| (v as usize).min(options.len().saturating_sub(1)))
                            .unwrap_or(default_idx);
                        if metro_segmented_buttons(ui, &param.name, options, &mut sel, col_bg) {
                            store.set_i64(&param.id, sel as i64);
                        }
                    }
                    WidgetType::Envelope { attack_id, decay_id, sustain_id, release_id, .. } => {
                        let att = store.get_i64(attack_id).unwrap_or(15);
                        let dec = store.get_i64(decay_id).unwrap_or(65);
                        let sus = store.get_i64(sustain_id).unwrap_or(95);
                        let rel = store.get_i64(release_id).unwrap_or(45);
                        metro_envelope_curve(ui, att, dec, sus, rel, col_bg);
                        ui.add_space(8.0);
                    }
                    WidgetType::StepSequencer { steps, .. } => {
                        metro_step_sequencer(ui, &param.id, &param.name, *steps, store);
                    }
                    WidgetType::ValueTile { unit, caption } => {
                        let val = store.get_i64(&param.id).unwrap_or(
                            param.default_value.as_i64().unwrap_or(0),
                        );
                        let readout = match unit {
                            Some(u) => format!("{}{}", val, u),
                            None => format!("{}", val),
                        };
                        ui.label(egui::RichText::new(&param.name).strong().size(12.0).color(text_color));
                        ui.label(egui::RichText::new(readout).monospace().size(36.0).color(text_color));
                        if let Some(cap) = caption {
                            ui.label(egui::RichText::new(cap).size(11.0).color(text_color));
                        }
                        ui.add_space(8.0);
                    }
                    WidgetType::Footswitch { led_color, caption, .. } => {
                        let mut active = store.get_bool(&param.id).unwrap_or(
                            param.default_value.as_bool().unwrap_or(true),
                        );
                        if metro_footswitch(ui, &param.name, caption, led_color, &mut active).changed() {
                            store.set_bool(&param.id, active);
                        }
                    }
                    WidgetType::ParametricEq {
                        low_gain_id,
                        low_mid_gain_id,
                        high_mid_gain_id,
                        high_gain_id,
                    } => {
                        let l = store.get_i64(low_gain_id).unwrap_or(2);
                        let lm = store.get_i64(low_mid_gain_id).unwrap_or(-2);
                        let hm = store.get_i64(high_mid_gain_id).unwrap_or(3);
                        let h = store.get_i64(high_gain_id).unwrap_or(4);
                        metro_parametric_eq(ui, l, lm, hm, h, col_bg);
                    }
                    WidgetType::RoutingMatrix { topologies } => {
                        let default_idx = param
                            .default_value
                            .as_str()
                            .and_then(|s| topologies.iter().position(|o| o == s))
                            .or_else(|| param.default_value.as_u64().map(|n| n as usize))
                            .unwrap_or(0);
                        let mut sel = store
                            .get_i64(&param.id)
                            .map(|v| (v as usize).min(topologies.len().saturating_sub(1)))
                            .unwrap_or(default_idx);
                        if metro_routing_matrix(ui, &param.name, topologies, &mut sel, col_bg) {
                            store.set_i64(&param.id, sel as i64);
                        }
                    }
                    WidgetType::FaderStrip { .. } => {}
                }
                idx += 1;
            }

            // Footer
            if col.footer_labels.len() >= 2 {
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&col.footer_labels[0]).monospace().size(10.0).color(text_color));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(&col.footer_labels[1]).monospace().size(10.0).color(text_color));
                        });
                    });
                    ui.separator();
                });
            }
        });
    }

    /// Renders the complete Metro Hub natively in immediate mode
    pub fn render_native_hub(
        ui: &mut Ui,
        hub: &mut MetroHub,
        theme: &MetroTheme,
        store: &ParameterStore,
    ) {
        // Top Multi-Stripe Rainbow
        let stripe_height = 5.0;
        let stripe_w = ui.available_width() / theme.palette.stripes.len().max(1) as f32;
        let p_start = ui.cursor().min;
        let painter = ui.painter();
        for (i, col_hex) in theme.palette.stripes.iter().enumerate() {
            let col = hex_to_color32(col_hex);
            let r = Rect::from_min_size(
                pos2(p_start.x + (i as f32 * stripe_w), p_start.y),
                vec2(stripe_w, stripe_height),
            );
            painter.rect_filled(r, Rounding::ZERO, col);
        }
        ui.add_space(stripe_height + 12.0);

        // Header Title Strip
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(&hub.title)
                    .size(46.0)
                    .color(Color32::WHITE)
                    .strong(),
            );
            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(&hub.subtitle)
                    .size(20.0)
                    .monospace()
                    .color(Color32::from_gray(180)),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(&hub.active_patch_name)
                        .monospace()
                        .strong()
                        .size(15.0)
                        .color(Color32::WHITE)
                        .background_color(Color32::from_black_alpha(150)),
                );
            });
        });

        ui.add_space(8.0);

        // METRO PIVOT BAR: Only shows active capabilities (No clutter!)
        let active_pivots = hub.capabilities.active_pivots();
        ui.horizontal(|ui| {
            for pivot in active_pivots {
                let is_selected = hub.active_pivot == pivot;
                let text_color = if is_selected { Color32::WHITE } else { Color32::from_gray(140) };
                let btn = egui::Button::new(
                    egui::RichText::new(pivot.label())
                        .size(18.0)
                        .color(text_color)
                        .strong(),
                )
                .fill(Color32::TRANSPARENT)
                .rounding(Rounding::ZERO);

                if ui.add(btn).clicked() {
                    hub.active_pivot = pivot;
                }
                ui.add_space(14.0);
            }
        });

        ui.add_space(4.0);
        ui.separator();
        ui.add_space(8.0);

        // Horizontal Panoramic Scroll Area for Columns matching the active pivot
        egui::ScrollArea::horizontal().show(ui, |ui| {
            ui.horizontal(|ui| {
                for col in &hub.columns {
                    if let Some(pivot) = col.pivot_class {
                        if pivot != hub.active_pivot {
                            continue;
                        }
                    }
                    render_native_column(ui, col, theme, store);
                    ui.add_space(18.0);
                }
            });
        });
    }
}
