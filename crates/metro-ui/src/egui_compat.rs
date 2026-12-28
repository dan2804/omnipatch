#[cfg(feature = "native")]
pub mod native_ui {
    use egui::{
        pos2, vec2, Color32, Context, Id, Rect, Response, Rounding,
        Sense, Stroke, Ui, Visuals,
    };
    use omnipatch_core::throttle::PacingConfig;
    use omnipatch_midi::{
        ChannelMap, EmagicUnitorSysEx, HardwareInterfaceFamily, MidiRouter, MotuExpressSysEx,
        RolandUm880SysEx, TransportKind,
    };
    use crate::layout::{DeviceClass, MetroColumn, MetroHub};
    use crate::store::ParameterStore;
    use crate::studio::{
        DeviceConnectionStatus, StudioDevice, StudioFilter, StudioGroupBy, StudioViewMode,
        StudioWorkspace,
    };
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

            ui.add_space(7.0);

            // Slider Track Geometry
            let desired_size = vec2(ui.available_width(), 22.0);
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

            // Rectangular Metro Thumb (12x22px), flush-clamped inside track bounds
            let thumb_width = 12.0;
            let thumb_height = 22.0;
            let thumb_x = rect.min.x + pct * (rect.width() - thumb_width).max(0.0);
            let thumb_y = rect.center().y - (thumb_height / 2.0);
            let thumb_rect = Rect::from_min_size(pos2(thumb_x, thumb_y), vec2(thumb_width, thumb_height));

            let thumb_fill = if response.hovered() || response.dragged() {
                Color32::WHITE
            } else {
                Color32::from_gray(240)
            };
            painter.rect_filled(thumb_rect, Rounding::ZERO, thumb_fill);
            painter.rect_stroke(thumb_rect, Rounding::ZERO, Stroke::new(2.0f32, Color32::BLACK));

            ui.add_space(8.0);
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
                    WidgetType::FilterCurve { cutoff_id, resonance_id, filter_type, slope_db } => {
                        let cut = store.get_i64(cutoff_id).unwrap_or(80).clamp(0, 127) as f32 / 127.0;
                        let res = store.get_i64(resonance_id).unwrap_or(32).clamp(0, 127) as f32 / 127.0;
                        metro_filter_curve(ui, &param.name, filter_type, *slope_db, cut, res, col_bg);
                        ui.add_space(8.0);
                    }
                    WidgetType::FmAlgorithm { algorithm_id, feedback_id, operator_count } => {
                        let alg = store.get_i64(algorithm_id).unwrap_or(1).clamp(1, 32);
                        let fb = store.get_i64(feedback_id).unwrap_or(0).clamp(0, 7);
                        metro_fm_algorithm(ui, &param.name, alg, fb, *operator_count, col_bg);
                        ui.add_space(8.0);
                    }
                    WidgetType::DrawbarBank { drawbar_ids, drawbar_labels, drawbar_colors } => {
                        metro_drawbar_bank(ui, &param.name, drawbar_ids, drawbar_labels, drawbar_colors, store);
                        ui.add_space(8.0);
                    }
                    WidgetType::XyPad { x_id, y_id, x_label, y_label } => {
                        metro_xy_pad(ui, &param.name, (x_id, y_id), (x_label, y_label), store, col_bg);
                        ui.add_space(8.0);
                    }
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

    fn metro_filter_curve(
        ui: &mut Ui,
        label: &str,
        filter_type: &str,
        slope_db: u8,
        cutoff_norm: f32,
        res_norm: f32,
        accent: Color32,
    ) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(label).strong().size(11.0).color(Color32::WHITE));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{filter_type} · {slope_db} dB/OCT"))
                        .monospace()
                        .size(10.0)
                        .color(Color32::from_gray(200)),
                );
            });
        });
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 74.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, Rounding::ZERO, Color32::from_black_alpha(120));
        p.rect_stroke(rect, Rounding::ZERO, Stroke::new(1.0f32, Color32::from_white_alpha(60)));
        let base_y = rect.min.y + rect.height() * 0.45;
        let cut_x = rect.min.x + 16.0 + cutoff_norm * (rect.width() - 48.0);
        let peak_y = (base_y - res_norm * (rect.height() * 0.36)).max(rect.min.y + 6.0);
        let pts = vec![
            pos2(rect.min.x + 4.0, base_y),
            pos2((cut_x - 18.0).max(rect.min.x + 8.0), base_y),
            pos2(cut_x, peak_y),
            pos2((cut_x + 28.0).min(rect.max.x - 4.0), rect.max.y - 6.0),
            pos2(rect.max.x - 4.0, rect.max.y - 6.0),
        ];
        p.add(egui::Shape::line(pts, Stroke::new(2.5f32, Color32::WHITE)));
        p.rect_filled(Rect::from_center_size(pos2(cut_x, peak_y), vec2(7.0, 7.0)), Rounding::ZERO, accent);
    }

    fn metro_fm_algorithm(
        ui: &mut Ui,
        label: &str,
        alg: i64,
        feedback: i64,
        op_count: u8,
        accent: Color32,
    ) {
        let spec = crate::fm_algorithms::dx7_algorithm(alg.clamp(1, 32) as u8);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(label).strong().size(11.0).color(Color32::WHITE));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{op_count}-OP · ALG {:02} · FB {feedback}", spec.id))
                        .monospace()
                        .size(10.0)
                        .color(Color32::from_gray(210)),
                );
            });
        });
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 108.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, Rounding::ZERO, Color32::from_black_alpha(135));
        p.rect_stroke(rect, Rounding::ZERO, Stroke::new(1.0f32, Color32::from_white_alpha(60)));

        let max_col = spec.coords.iter().map(|&(c, _)| c).max().unwrap_or(5).max(3) as f32;
        let pad_x = 24.0;
        let pad_y = 18.0;
        let usable_w = (rect.width() - pad_x * 2.0).max(40.0);
        let usable_h = (rect.height() - pad_y * 2.0 - 12.0).max(40.0);
        let box_w = 32.0;
        let box_h = 16.0;

        let op_center = |op_idx: u8| -> egui::Pos2 {
            let (c, r) = spec.coords[(op_idx.clamp(1, 6) - 1) as usize];
            let x = rect.min.x + pad_x + (c as f32 / max_col) * usable_w;
            let y = rect.min.y + pad_y + (r as f32 / 3.0) * usable_h;
            pos2(x, y)
        };

        // Draw directed modulator -> target edges
        for &(src, dst) in spec.edges {
            let a = op_center(src);
            let b = op_center(dst);
            p.line_segment(
                [pos2(a.x, a.y + box_h * 0.5), pos2(b.x, b.y - box_h * 0.5)],
                Stroke::new(1.6f32, Color32::from_white_alpha(200)),
            );
        }

        // Draw amber feedback loop around feedback_op
        let fb_c = op_center(spec.feedback_op);
        let fb_pts = vec![
            pos2(fb_c.x + box_w * 0.5, fb_c.y),
            pos2(fb_c.x + box_w * 0.5 + 10.0, fb_c.y),
            pos2(fb_c.x + box_w * 0.5 + 10.0, fb_c.y - box_h * 0.5 - 6.0),
            pos2(fb_c.x, fb_c.y - box_h * 0.5 - 6.0),
            pos2(fb_c.x, fb_c.y - box_h * 0.5),
        ];
        p.add(egui::Shape::line(fb_pts, Stroke::new(1.5f32, Color32::from_rgb(245, 158, 11))));

        // Draw output bus bar along bottom
        let bus_y = rect.max.y - 8.0;
        p.line_segment(
            [pos2(rect.min.x + 12.0, bus_y), pos2(rect.max.x - 12.0, bus_y)],
            Stroke::new(2.0f32, accent),
        );

        // Draw operator boxes (carriers white, modulators dark slate, feedback amber border)
        for op in 1u8..=6 {
            let center = op_center(op);
            let is_carrier = spec.carriers.contains(&op);
            if is_carrier {
                p.line_segment(
                    [pos2(center.x, center.y + box_h * 0.5), pos2(center.x, bus_y)],
                    Stroke::new(1.5f32, accent),
                );
            }
            let r = Rect::from_center_size(center, vec2(box_w, box_h));
            let fill = if is_carrier { Color32::WHITE } else { Color32::from_rgb(28, 38, 54) };
            let fg = if is_carrier { Color32::BLACK } else { Color32::WHITE };
            let border = if op == spec.feedback_op {
                Color32::from_rgb(245, 158, 11)
            } else if is_carrier {
                Color32::WHITE
            } else {
                Color32::from_gray(145)
            };
            p.rect_filled(r, Rounding::ZERO, fill);
            p.rect_stroke(r, Rounding::ZERO, Stroke::new(1.3f32, border));
            p.text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                format!("OP{op}"),
                egui::FontId::monospace(9.5),
                fg,
            );
        }

        // Algorithm name caption top-left inside box
        p.text(
            pos2(rect.min.x + 6.0, rect.min.y + 4.0),
            egui::Align2::LEFT_TOP,
            spec.name,
            egui::FontId::monospace(9.0),
            Color32::from_gray(190),
        );
    }

    fn metro_drawbar_bank(
        ui: &mut Ui,
        label: &str,
        ids: &[String],
        labels: &[String],
        colors: &[String],
        store: &ParameterStore,
    ) {
        ui.label(egui::RichText::new(label).strong().size(11.0).color(Color32::WHITE));
        let count = ids.len().max(1);
        let col_w = ((ui.available_width() - 8.0) / count as f32).max(24.0);
        ui.horizontal(|ui| {
            for (i, id) in ids.iter().enumerate() {
                let mut val = store.get_i64(id).unwrap_or(if i < 3 { 8 } else { 0 }).clamp(0, 8);
                let tip_col = colors.get(i).map(|h| hex_to_color32(h)).unwrap_or(Color32::WHITE);
                let foot = labels.get(i).map(String::as_str).unwrap_or("");
                ui.vertical(|ui| {
                    ui.set_width(col_w - 4.0);
                    ui.label(egui::RichText::new(foot).monospace().size(9.0).color(Color32::WHITE));
                    let (rect, resp) = ui.allocate_exact_size(vec2(col_w - 6.0, 74.0), Sense::click_and_drag());
                    if resp.clicked() || resp.dragged() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            let frac = ((pos.y - rect.min.y) / rect.height()).clamp(0.0, 1.0);
                            val = (frac * 8.0).round() as i64;
                            store.set_i64(id, val);
                        }
                    }
                    let p = ui.painter();
                    p.rect_filled(rect, Rounding::ZERO, Color32::from_black_alpha(120));
                    let pull_h = (val as f32 / 8.0) * (rect.height() - 12.0);
                    p.rect_filled(
                        Rect::from_min_size(pos2(rect.min.x + 2.0, rect.min.y), vec2(rect.width() - 4.0, pull_h)),
                        Rounding::ZERO,
                        Color32::from_gray(200),
                    );
                    p.rect_filled(
                        Rect::from_min_size(pos2(rect.min.x, rect.min.y + pull_h), vec2(rect.width(), 12.0)),
                        Rounding::ZERO,
                        tip_col,
                    );
                    ui.label(egui::RichText::new(format!("{val}")).monospace().strong().size(10.0).color(Color32::WHITE));
                });
            }
        });
    }

    fn metro_xy_pad(
        ui: &mut Ui,
        label: &str,
        ids: (&str, &str),
        axis_labels: (&str, &str),
        store: &ParameterStore,
        accent: Color32,
    ) {
        let (x_id, y_id) = ids;
        let (x_label, y_label) = axis_labels;
        let mut vx = store.get_i64(x_id).unwrap_or(64).clamp(0, 127);
        let mut vy = store.get_i64(y_id).unwrap_or(64).clamp(0, 127);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(label).strong().size(11.0).color(Color32::WHITE));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("X:{vx} · Y:{vy}"))
                        .monospace()
                        .size(10.0)
                        .color(Color32::from_gray(210)),
                );
            });
        });
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 116.0), Sense::click_and_drag());
        if resp.clicked() || resp.dragged() {
            if let Some(pos) = resp.interact_pointer_pos() {
                vx = (((pos.x - rect.min.x) / rect.width()).clamp(0.0, 1.0) * 127.0).round() as i64;
                vy = ((1.0 - ((pos.y - rect.min.y) / rect.height()).clamp(0.0, 1.0)) * 127.0).round() as i64;
                store.set_i64(x_id, vx);
                store.set_i64(y_id, vy);
            }
        }
        let p = ui.painter();
        p.rect_filled(rect, Rounding::ZERO, Color32::from_black_alpha(130));
        p.rect_stroke(rect, Rounding::ZERO, Stroke::new(1.0f32, Color32::from_white_alpha(70)));
        p.line_segment([pos2(rect.center().x, rect.min.y), pos2(rect.center().x, rect.max.y)], Stroke::new(1.0f32, Color32::from_white_alpha(40)));
        p.line_segment([pos2(rect.min.x, rect.center().y), pos2(rect.max.x, rect.center().y)], Stroke::new(1.0f32, Color32::from_white_alpha(40)));
        let px = rect.min.x + (vx as f32 / 127.0) * rect.width();
        let py = rect.max.y - (vy as f32 / 127.0) * rect.height();
        p.rect_filled(Rect::from_center_size(pos2(px, py), vec2(10.0, 10.0)), Rounding::ZERO, Color32::WHITE);
        p.rect_stroke(Rect::from_center_size(pos2(px, py), vec2(10.0, 10.0)), Rounding::ZERO, Stroke::new(1.5f32, accent));
        p.text(pos2(rect.min.x + 6.0, rect.max.y - 6.0), egui::Align2::LEFT_BOTTOM, x_label, egui::FontId::monospace(9.0), Color32::from_gray(190));
        p.text(pos2(rect.max.x - 6.0, rect.min.y + 6.0), egui::Align2::RIGHT_TOP, y_label, egui::FontId::monospace(9.0), Color32::from_gray(190));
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

        // Header Title Strip + Patch Actions (Init / Randomize)
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(&hub.title)
                    .size(44.0)
                    .color(Color32::WHITE)
                    .strong(),
            );
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(&hub.subtitle)
                    .size(16.0)
                    .monospace()
                    .color(Color32::from_gray(185)),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let accent = hex_to_color32(&theme.palette.accent_primary);
                if ui
                    .add(
                        egui::Button::new(egui::RichText::new(" ⚄ RANDOM ").monospace().strong().size(11.0).color(Color32::WHITE))
                            .fill(Color32::from_black_alpha(150))
                            .rounding(Rounding::ZERO),
                    )
                    .clicked()
                {
                    let seed = ui.input(|i| (i.time * 10000.0) as u64);
                    store.randomize_from_hub(hub, seed);
                }
                if ui
                    .add(
                        egui::Button::new(egui::RichText::new(" ↺ INIT ").monospace().strong().size(11.0).color(Color32::WHITE))
                            .fill(Color32::from_black_alpha(150))
                            .rounding(Rounding::ZERO),
                    )
                    .clicked()
                {
                    store.reset_from_hub(hub);
                }
                // Compare A/B live buffer toggle stored in egui persistent memory per device title
                let ab_state_id = egui::Id::new(("omnipatch_compare_ab_flag", hub.title.clone()));
                let ab_buf_id = egui::Id::new(("omnipatch_compare_ab_buf", hub.title.clone()));
                let is_b = ui.data(|d| d.get_temp::<bool>(ab_state_id).unwrap_or(false));
                let ab_label = if is_b { " ⇄ COMPARE [B] " } else { " ⇄ COMPARE [A] " };
                let ab_fill = if is_b { accent } else { Color32::from_black_alpha(150) };
                let ab_fg = if is_b { contrast_text_for(accent) } else { Color32::WHITE };
                if ui
                    .add(
                        egui::Button::new(egui::RichText::new(ab_label).monospace().strong().size(11.0).color(ab_fg))
                            .fill(ab_fill)
                            .rounding(Rounding::ZERO),
                    )
                    .clicked()
                {
                    let current_snap = store.snapshot();
                    let other_snap: Option<std::collections::HashMap<String, crate::store::ParamValue>> =
                        ui.data(|d| d.get_temp(ab_buf_id));
                    ui.data_mut(|d| {
                        d.insert_temp(ab_buf_id, current_snap);
                        d.insert_temp(ab_state_id, !is_b);
                    });
                    if let Some(prev) = other_snap {
                        store.restore_snapshot(&prev);
                    }
                }
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(format!("  {}  ", hub.active_patch_name))
                        .monospace()
                        .strong()
                        .size(14.0)
                        .color(contrast_text_for(accent))
                        .background_color(accent),
                );
            });
        });

        // Hardware Specs & SysEx Strip
        if !hub.hardware_specs.is_empty() || !hub.sysex_summary.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for spec in &hub.hardware_specs {
                    ui.label(
                        egui::RichText::new(format!(" {spec} "))
                            .monospace()
                            .size(10.0)
                            .color(Color32::WHITE)
                            .background_color(Color32::from_black_alpha(130)),
                    );
                }
                if !hub.sysex_summary.is_empty() {
                    ui.label(
                        egui::RichText::new(format!(" {} ", hub.sysex_summary))
                            .monospace()
                            .strong()
                            .size(10.0)
                            .color(hex_to_color32(&theme.palette.accent_primary))
                            .background_color(Color32::from_black_alpha(160)),
                    );
                }
            });
        }

        ui.add_space(6.0);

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

    /// Actions returned by [`render_native_studio`] when the user interacts with studio gear.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum StudioUiAction {
        None,
        OpenHub(String),
        SyncDevice(String),
        RescanMidi,
    }

    /// Computes high-contrast button text color (`BLACK` vs `WHITE`) for a given RGB fill.
    fn contrast_text_for(bg: Color32) -> Color32 {
        let luma = (0.299 * bg.r() as f32) + (0.587 * bg.g() as f32) + (0.114 * bg.b() as f32);
        if luma > 145.0 {
            Color32::BLACK
        } else {
            Color32::WHITE
        }
    }

    /// Paints a crisp flat-vector Metro mini hardware chassis silhouette matching the device's class
    /// and signature hardware accent color (synths, drums, pedals, rack FX, digital mixers).
    fn paint_mini_hardware_chassis(
        painter: &egui::Painter,
        rect: Rect,
        class: DeviceClass,
        accent: Color32,
    ) {
        painter.rect_filled(rect, Rounding::ZERO, Color32::from_rgb(10, 11, 16));
        painter.rect_stroke(
            rect,
            Rounding::ZERO,
            Stroke::new(1.0f32, Color32::from_white_alpha(26)),
        );

        let pad_x = 10.0;
        let pad_y = 6.0;
        let inner = rect.shrink2(vec2(pad_x, pad_y));
        if inner.width() < 20.0 || inner.height() < 12.0 {
            return;
        }

        // Chassis body
        painter.rect_filled(inner, Rounding::ZERO, Color32::from_rgb(28, 31, 40));
        painter.rect_stroke(inner, Rounding::ZERO, Stroke::new(1.0f32, Color32::from_gray(75)));

        match class {
            DeviceClass::DigitalMixer => {
                // Top LCD + meter bridge
                let lcd = Rect::from_min_size(
                    pos2(inner.min.x + 4.0, inner.min.y + 3.0),
                    vec2(inner.width() * 0.34, inner.height() * 0.32),
                );
                painter.rect_filled(lcd, Rounding::ZERO, accent);
                // Motorized fader bank
                let faders = 8usize;
                let step = (inner.width() - 10.0) / faders as f32;
                let track_top = inner.min.y + inner.height() * 0.48;
                let track_h = (inner.max.y - track_top - 3.0).max(4.0);
                for i in 0..faders {
                    let fx = inner.min.x + 5.0 + (i as f32 + 0.5) * step;
                    painter.line_segment(
                        [pos2(fx, track_top), pos2(fx, track_top + track_h)],
                        Stroke::new(1.5f32, Color32::from_gray(110)),
                    );
                    let knob_y = track_top + track_h * (0.25 + ((i * 37) % 60) as f32 / 100.0);
                    painter.rect_filled(
                        Rect::from_center_size(pos2(fx, knob_y), vec2(5.0, 3.0)),
                        Rounding::ZERO,
                        Color32::WHITE,
                    );
                }
            }
            DeviceClass::GuitarPedal => {
                // Stompbox colored enclosure
                let stomp = inner.shrink2(vec2(inner.width() * 0.16, 1.0));
                painter.rect_filled(stomp, Rounding::ZERO, accent);
                painter.rect_stroke(stomp, Rounding::ZERO, Stroke::new(1.0f32, Color32::BLACK));
                // Top knobs
                for frac in [0.22f32, 0.5, 0.78] {
                    let c = pos2(stomp.min.x + stomp.width() * frac, stomp.min.y + stomp.height() * 0.32);
                    painter.circle_filled(c, 3.5, Color32::from_rgb(20, 20, 26));
                    painter.circle_stroke(c, 3.5, Stroke::new(1.0f32, Color32::WHITE));
                }
                // Footswitch caps
                for frac in [0.28f32, 0.72] {
                    let c = pos2(stomp.min.x + stomp.width() * frac, stomp.max.y - stomp.height() * 0.25);
                    painter.circle_filled(c, 3.0, Color32::from_gray(225));
                }
            }
            DeviceClass::RackEffects => {
                // 1U Rack ears + wide LCD display + encoder dial
                let ear_w = 5.0;
                painter.rect_filled(
                    Rect::from_min_size(inner.min, vec2(ear_w, inner.height())),
                    Rounding::ZERO,
                    Color32::from_gray(55),
                );
                painter.rect_filled(
                    Rect::from_min_size(pos2(inner.max.x - ear_w, inner.min.y), vec2(ear_w, inner.height())),
                    Rounding::ZERO,
                    Color32::from_gray(55),
                );
                let lcd = Rect::from_min_size(
                    pos2(inner.min.x + 12.0, inner.min.y + inner.height() * 0.24),
                    vec2(inner.width() * 0.42, inner.height() * 0.52),
                );
                painter.rect_filled(lcd, Rounding::ZERO, Color32::from_rgb(8, 22, 18));
                painter.rect_stroke(lcd, Rounding::ZERO, Stroke::new(1.0f32, accent));
                let dial_c = pos2(inner.max.x - 18.0, inner.center().y);
                painter.circle_filled(dial_c, 6.0, Color32::from_gray(40));
                painter.circle_stroke(dial_c, 6.0, Stroke::new(1.5f32, accent));
            }
            DeviceClass::DrumMachine => {
                // Accent stripe + 16 step trigger keys (classic 808/909 rhythm bar)
                painter.rect_filled(
                    Rect::from_min_size(inner.min, vec2(inner.width(), 4.0)),
                    Rounding::ZERO,
                    accent,
                );
                let steps = 8usize;
                let step_w = (inner.width() - 12.0) / steps as f32;
                let colors = [
                    Color32::from_rgb(220, 38, 38),
                    Color32::from_rgb(220, 38, 38),
                    Color32::from_rgb(249, 115, 22),
                    Color32::from_rgb(249, 115, 22),
                    Color32::from_rgb(250, 204, 21),
                    Color32::from_rgb(250, 204, 21),
                    Color32::WHITE,
                    Color32::WHITE,
                ];
                let key_y = inner.max.y - inner.height() * 0.42;
                let key_h = (inner.height() * 0.34).max(5.0);
                for (i, &c) in colors.iter().enumerate() {
                    let r = Rect::from_min_size(
                        pos2(inner.min.x + 6.0 + i as f32 * step_w, key_y),
                        vec2((step_w - 2.0).max(3.0), key_h),
                    );
                    painter.rect_filled(r, Rounding::ZERO, c);
                }
            }
            _ => {
                // Synthesizer: top accent panel stripe + crisp keyboard bed
                painter.rect_filled(
                    Rect::from_min_size(inner.min, vec2(inner.width(), 4.0)),
                    Rounding::ZERO,
                    accent,
                );
                let kb_top = inner.min.y + inner.height() * 0.48;
                let kb_rect = Rect::from_min_max(
                    pos2(inner.min.x + 6.0, kb_top),
                    pos2(inner.max.x - 6.0, inner.max.y - 2.0),
                );
                painter.rect_filled(kb_rect, Rounding::ZERO, Color32::WHITE);
                let white_keys = 12usize;
                let kw = kb_rect.width() / white_keys as f32;
                for i in 1..white_keys {
                    let kx = kb_rect.min.x + i as f32 * kw;
                    painter.line_segment(
                        [pos2(kx, kb_rect.min.y), pos2(kx, kb_rect.max.y)],
                        Stroke::new(0.8f32, Color32::from_gray(190)),
                    );
                    if !matches!(i % 7, 3 | 0) {
                        painter.rect_filled(
                            Rect::from_min_size(
                                pos2(kx - kw * 0.32, kb_rect.min.y),
                                vec2(kw * 0.64, kb_rect.height() * 0.58),
                            ),
                            Rounding::ZERO,
                            Color32::from_rgb(15, 17, 24),
                        );
                    }
                }
            }
        }
    }

    fn status_color(status: DeviceConnectionStatus) -> Color32 {
        match status {
            DeviceConnectionStatus::Online => Color32::from_rgb(52, 211, 153),
            DeviceConnectionStatus::Syncing => Color32::from_rgb(251, 191, 36),
            DeviceConnectionStatus::Offline => Color32::from_rgb(148, 163, 184),
            DeviceConnectionStatus::Virtual => Color32::from_rgb(96, 165, 250),
        }
    }

    /// Renders a calm dark Metro Studio Card (matching Hardware Library discipline).
    fn render_studio_card(
        ui: &mut Ui,
        dev: &StudioDevice,
        card_width: f32,
        action: &mut StudioUiAction,
    ) {
        let dev_accent = hex_to_color32(&dev.accent_color_hex());
        let is_offline = dev.connection_status == DeviceConnectionStatus::Offline;
        let bg = if is_offline {
            Color32::from_rgb(20, 21, 28)
        } else {
            Color32::from_rgb(24, 25, 34)
        };

        let frame = egui::Frame::none()
            .fill(bg)
            .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(40)))
            .inner_margin(egui::Margin {
                left: 14.0,
                right: 12.0,
                top: 10.0,
                bottom: 10.0,
            })
            .rounding(Rounding::ZERO);

        let resp = frame.show(ui, |ui| {
            ui.set_width((card_width - 26.0).max(160.0));

            // Top row: Brand badge + Class + Status LED
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!(" {} ", dev.manufacturer.to_uppercase()))
                        .monospace()
                        .strong()
                        .size(10.0)
                        .color(Color32::WHITE)
                        .background_color(Color32::from_rgb(9, 10, 15)),
                );
                ui.label(
                    egui::RichText::new(dev.device_class.short_badge())
                        .monospace()
                        .size(9.5)
                        .color(Color32::from_gray(155)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let sc = status_color(dev.connection_status);
                    ui.label(
                        egui::RichText::new(format!("■ {}", dev.connection_status.badge_text()))
                            .monospace()
                            .strong()
                            .size(9.5)
                            .color(sc),
                    );
                });
            });

            ui.add_space(6.0);

            // Framed hardware silhouette bay
            let (bay_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::hover());
            paint_mini_hardware_chassis(ui.painter(), bay_rect, dev.device_class, dev_accent);

            ui.add_space(7.0);

            // Alias + Active Patch/Scene
            let name_col = if is_offline { Color32::from_gray(185) } else { Color32::WHITE };
            ui.label(egui::RichText::new(&dev.user_alias).strong().size(14.0).color(name_col));
            ui.label(
                egui::RichText::new(&dev.active_patch_name)
                    .monospace()
                    .size(10.5)
                    .color(Color32::from_gray(180)),
            );

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(4.0);

            // Footer: MIDI Route + SYNC / OPEN HUB buttons
            ui.horizontal(|ui| {
                let short_port = dev.midi_in_port.split(" (").next().unwrap_or(&dev.midi_in_port);
                ui.label(
                    egui::RichText::new(format!("CH {:02} · {}", dev.midi_channel, short_port))
                        .monospace()
                        .size(10.0)
                        .color(Color32::from_gray(195)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let open_btn = egui::Button::new(
                        egui::RichText::new("OPEN HUB")
                            .monospace()
                            .strong()
                            .size(10.0)
                            .color(contrast_text_for(dev_accent)),
                    )
                    .fill(dev_accent)
                    .rounding(Rounding::ZERO)
                    .min_size(vec2(68.0, 22.0));
                    if ui.add(open_btn).clicked() {
                        *action = StudioUiAction::OpenHub(dev.id.clone());
                    }

                    let sync_btn = egui::Button::new(
                        egui::RichText::new("SYNC")
                            .monospace()
                            .strong()
                            .size(10.0)
                            .color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgb(38, 40, 52))
                    .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(55)))
                    .rounding(Rounding::ZERO)
                    .min_size(vec2(44.0, 22.0));
                    if ui.add(sync_btn).clicked() {
                        *action = StudioUiAction::SyncDevice(dev.id.clone());
                    }
                });
            });
        });

        // Paint the signature 4px left hardware color rail over the card's left edge
        let rail = Rect::from_min_size(resp.response.rect.min, vec2(4.0, resp.response.rect.height()));
        ui.painter().rect_filled(rail, Rounding::ZERO, dev_accent);
    }

    /// Renders a compact 1U horizontal Rack Strip row (built for 20-50+ MIDI devices).
    fn render_studio_rack_strip(ui: &mut Ui, dev: &StudioDevice, action: &mut StudioUiAction) {
        let dev_accent = hex_to_color32(&dev.accent_color_hex());
        let is_offline = dev.connection_status == DeviceConnectionStatus::Offline;
        let bg = if is_offline {
            Color32::from_rgb(20, 21, 28)
        } else {
            Color32::from_rgb(24, 25, 34)
        };

        let frame = egui::Frame::none()
            .fill(bg)
            .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(32)))
            .inner_margin(egui::Margin {
                left: 12.0,
                right: 10.0,
                top: 5.0,
                bottom: 5.0,
            })
            .rounding(Rounding::ZERO);

        let resp = frame.show(ui, |ui| {
            ui.set_width((ui.available_width() - 22.0).max(640.0));
            ui.horizontal(|ui| {
                // Mini hardware silhouette
                let (mini_rect, _) = ui.allocate_exact_size(vec2(72.0, 30.0), Sense::hover());
                paint_mini_hardware_chassis(ui.painter(), mini_rect, dev.device_class, dev_accent);
                ui.add_space(6.0);

                // Device alias & model
                ui.allocate_ui_with_layout(
                    vec2(175.0, 30.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        let name_col = if is_offline { Color32::from_gray(180) } else { Color32::WHITE };
                        ui.label(egui::RichText::new(&dev.user_alias).strong().size(12.5).color(name_col));
                        ui.label(
                            egui::RichText::new(format!("{} · {}", dev.manufacturer.to_uppercase(), dev.model))
                                .monospace()
                                .size(9.5)
                                .color(Color32::from_gray(145)),
                        );
                    },
                );

                // Class badge
                ui.allocate_ui_with_layout(
                    vec2(76.0, 30.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.label(
                            egui::RichText::new(format!(" {} ", dev.device_class.short_badge()))
                                .monospace()
                                .strong()
                                .size(9.5)
                                .color(Color32::WHITE)
                                .background_color(Color32::from_rgb(9, 10, 15)),
                        );
                    },
                );

                // MIDI Port
                ui.allocate_ui_with_layout(
                    vec2(165.0, 30.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.label(
                            egui::RichText::new(&dev.midi_in_port)
                                .monospace()
                                .size(10.5)
                                .color(Color32::from_gray(215)),
                        );
                    },
                );

                // Routing pill (CH XX · ID YY)
                ui.allocate_ui_with_layout(
                    vec2(106.0, 30.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.label(
                            egui::RichText::new(format!(" CH {:02} · ID {:02} ", dev.midi_channel, dev.sysex_device_id))
                                .monospace()
                                .strong()
                                .size(10.0)
                                .color(Color32::from_rgb(251, 191, 36))
                                .background_color(Color32::from_rgb(12, 13, 20)),
                        );
                    },
                );

                // Active patch / scene
                ui.label(
                    egui::RichText::new(&dev.active_patch_name)
                        .monospace()
                        .size(10.5)
                        .color(Color32::from_gray(195)),
                );

                // Right side: Status + SYNC + OPEN
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let open_btn = egui::Button::new(
                        egui::RichText::new("OPEN")
                            .monospace()
                            .strong()
                            .size(10.0)
                            .color(contrast_text_for(dev_accent)),
                    )
                    .fill(dev_accent)
                    .rounding(Rounding::ZERO)
                    .min_size(vec2(52.0, 22.0));
                    if ui.add(open_btn).clicked() {
                        *action = StudioUiAction::OpenHub(dev.id.clone());
                    }

                    let sync_btn = egui::Button::new(
                        egui::RichText::new("SYNC")
                            .monospace()
                            .strong()
                            .size(10.0)
                            .color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgb(38, 40, 52))
                    .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(55)))
                    .rounding(Rounding::ZERO)
                    .min_size(vec2(44.0, 22.0));
                    if ui.add(sync_btn).clicked() {
                        *action = StudioUiAction::SyncDevice(dev.id.clone());
                    }

                    ui.add_space(10.0);
                    let sc = status_color(dev.connection_status);
                    ui.label(
                        egui::RichText::new(format!("■ {}", dev.connection_status.badge_text()))
                            .monospace()
                            .strong()
                            .size(9.5)
                            .color(sc),
                    );
                });
            });
        });

        let rail = Rect::from_min_size(resp.response.rect.min, vec2(5.0, resp.response.rect.height()));
        ui.painter().rect_filled(rail, Rounding::ZERO, dev_accent);
    }

    /// Renders the scalable redesigned **My Studio** workspace natively in `egui`.
    ///
    /// Supports instant search, device-class filtering, grouping (`ByCategory`, `ByMidiPort`, `Flat`),
    /// and view density switching (`Cards` vs compact 1U `RackStrips`).
    pub fn render_native_studio(
        ui: &mut Ui,
        studio: &StudioWorkspace,
        filter: &mut StudioFilter,
        theme: &MetroTheme,
    ) -> StudioUiAction {
        let mut action = StudioUiAction::None;

        // Top Multi-Stripe Accent Ribbon
        let stripe_height = 5.0;
        let stripe_w = ui.available_width() / theme.palette.stripes.len().max(1) as f32;
        let p_start = ui.cursor().min;
        let painter = ui.painter();
        for (i, col_hex) in theme.palette.stripes.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(p_start.x + (i as f32 * stripe_w), p_start.y),
                vec2(stripe_w, stripe_height),
            );
            painter.rect_filled(r, Rounding::ZERO, hex_to_color32(col_hex));
        }
        ui.add_space(stripe_height + 10.0);

        // Studio Header Row
        let (online, syncing, other) = studio.status_counts();
        let ports = studio.port_count();
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("my studio")
                    .size(40.0)
                    .color(Color32::WHITE)
                    .strong(),
            );
            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(format!(" ■ {} ONLINE ", online))
                    .monospace()
                    .strong()
                    .size(10.5)
                    .color(Color32::from_rgb(52, 211, 153))
                    .background_color(Color32::from_rgb(24, 26, 36)),
            );
            if syncing > 0 {
                ui.label(
                    egui::RichText::new(format!(" ■ {} SYNCING ", syncing))
                        .monospace()
                        .strong()
                        .size(10.5)
                        .color(Color32::from_rgb(251, 191, 36))
                        .background_color(Color32::from_rgb(24, 26, 36)),
                );
            }
            if other > 0 {
                ui.label(
                    egui::RichText::new(format!(" ■ {} OFFLINE ", other))
                        .monospace()
                        .strong()
                        .size(10.5)
                        .color(Color32::from_rgb(148, 163, 184))
                        .background_color(Color32::from_rgb(24, 26, 36)),
                );
            }
            ui.label(
                egui::RichText::new(format!(" {} MIDI PORTS ", ports))
                    .monospace()
                    .size(10.5)
                    .color(Color32::from_gray(205))
                    .background_color(Color32::from_rgb(24, 26, 36)),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let rescan = egui::Button::new(
                    egui::RichText::new("RESCAN MIDI")
                        .monospace()
                        .strong()
                        .size(10.5)
                        .color(Color32::WHITE),
                )
                .fill(Color32::from_rgb(27, 29, 40))
                .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(80)))
                .rounding(Rounding::ZERO)
                .min_size(vec2(104.0, 28.0));
                if ui.add(rescan).clicked() {
                    action = StudioUiAction::RescanMidi;
                }
            });
        });

        ui.add_space(8.0);

        // Structured Studio Toolbar (Search + Group By + View Mode + Class Tabs)
        egui::Frame::none()
            .fill(Color32::from_rgb(16, 17, 24))
            .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(40)))
            .inner_margin(egui::Margin::symmetric(12.0, 10.0))
            .rounding(Rounding::ZERO)
            .show(ui, |ui| {
                // Row 1: Filter search + Group By + View Density
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("FILTER STUDIO:")
                            .monospace()
                            .strong()
                            .size(10.5)
                            .color(Color32::from_rgb(251, 191, 36)),
                    );
                    let search_w = (ui.available_width() - 470.0).clamp(180.0, 460.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut filter.query)
                            .hint_text("Search name, port, channel (e.g. DM2000, USB MIDI 1, CH 10)...")
                            .desired_width(search_w),
                    );
                    let clear_btn = egui::Button::new(
                        egui::RichText::new("CLEAR").monospace().strong().size(10.0).color(Color32::BLACK),
                    )
                    .fill(Color32::WHITE)
                    .rounding(Rounding::ZERO)
                    .min_size(vec2(52.0, 22.0));
                    if ui.add(clear_btn).clicked() {
                        filter.query.clear();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // View mode toggle
                        for (mode, lbl) in [
                            (StudioViewMode::RackStrips, "RACK STRIPS"),
                            (StudioViewMode::Cards, "CARDS"),
                        ] {
                            let active = filter.view_mode == mode;
                            let (fill, fg) = if active {
                                (Color32::WHITE, Color32::BLACK)
                            } else {
                                (Color32::from_rgb(24, 26, 36), Color32::from_gray(200))
                            };
                            let btn = egui::Button::new(
                                egui::RichText::new(lbl).monospace().strong().size(9.5).color(fg),
                            )
                            .fill(fill)
                            .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(55)))
                            .rounding(Rounding::ZERO)
                            .min_size(vec2(76.0, 24.0));
                            if ui.add(btn).clicked() {
                                filter.view_mode = mode;
                            }
                        }
                        ui.label(
                            egui::RichText::new("VIEW:")
                                .monospace()
                                .strong()
                                .size(9.5)
                                .color(Color32::from_gray(145)),
                        );

                        ui.add_space(10.0);

                        // Group By toggle
                        for (grp, lbl) in [
                            (StudioGroupBy::Flat, "FLAT"),
                            (StudioGroupBy::ByMidiPort, "BY MIDI PORT"),
                            (StudioGroupBy::ByCategory, "BY CATEGORY"),
                        ] {
                            let active = filter.group_by == grp;
                            let (fill, fg) = if active {
                                (Color32::WHITE, Color32::BLACK)
                            } else {
                                (Color32::from_rgb(24, 26, 36), Color32::from_gray(200))
                            };
                            let btn = egui::Button::new(
                                egui::RichText::new(lbl).monospace().strong().size(9.5).color(fg),
                            )
                            .fill(fill)
                            .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(55)))
                            .rounding(Rounding::ZERO)
                            .min_size(vec2(72.0, 24.0));
                            if ui.add(btn).clicked() {
                                filter.group_by = grp;
                            }
                        }
                        ui.label(
                            egui::RichText::new("GROUP:")
                                .monospace()
                                .strong()
                                .size(9.5)
                                .color(Color32::from_gray(145)),
                        );
                    });
                });

                ui.add_space(8.0);

                // Row 2: Class Filter Tabs + Filtered Count
                let sections = studio.filtered_sections(filter);
                let shown_count: usize = sections.iter().map(|s| s.devices.len()).sum();

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("CLASS:")
                            .monospace()
                            .strong()
                            .size(9.5)
                            .color(Color32::from_gray(145)),
                    );

                    let class_tabs: [(Option<DeviceClass>, String); 6] = [
                        (None, format!("ALL ({})", studio.device_count())),
                        (
                            Some(DeviceClass::Synthesizer),
                            format!("SYNTHS ({})", studio.devices_by_class(DeviceClass::Synthesizer).len()),
                        ),
                        (
                            Some(DeviceClass::DrumMachine),
                            format!("DRUMS ({})", studio.devices_by_class(DeviceClass::DrumMachine).len()),
                        ),
                        (
                            Some(DeviceClass::GuitarPedal),
                            format!("PEDALS ({})", studio.devices_by_class(DeviceClass::GuitarPedal).len()),
                        ),
                        (
                            Some(DeviceClass::RackEffects),
                            format!("RACK FX ({})", studio.devices_by_class(DeviceClass::RackEffects).len()),
                        ),
                        (
                            Some(DeviceClass::DigitalMixer),
                            format!("MIXERS ({})", studio.devices_by_class(DeviceClass::DigitalMixer).len()),
                        ),
                    ];

                    for (cls_opt, lbl) in class_tabs {
                        let active = filter.class_filter == cls_opt;
                        let (fill, fg) = if active {
                            (Color32::WHITE, Color32::BLACK)
                        } else {
                            (Color32::from_rgb(20, 21, 30), Color32::from_gray(210))
                        };
                        let btn = egui::Button::new(
                            egui::RichText::new(lbl).monospace().strong().size(10.0).color(fg),
                        )
                        .fill(fill)
                        .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(50)))
                        .rounding(Rounding::ZERO)
                        .min_size(vec2(64.0, 23.0));
                        if ui.add(btn).clicked() {
                            filter.class_filter = cls_opt;
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "SHOWING {} OF {} CONFIGURED MIDI DEVICES",
                                shown_count,
                                studio.device_count()
                            ))
                            .monospace()
                            .size(10.0)
                            .color(Color32::from_gray(150)),
                        );
                    });
                });
            });

        ui.add_space(12.0);

        // Scrollable Studio Content (Sections in Cards or Rack Strips density)
        let sections = studio.filtered_sections(filter);
        egui::ScrollArea::vertical()
            .id_salt("metro_native_studio_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if sections.is_empty() {
                    ui.add_space(32.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("NO MATCHING STUDIO DEVICES")
                                .monospace()
                                .strong()
                                .size(13.0)
                                .color(Color32::from_gray(150)),
                        );
                    });
                    return;
                }

                for sec in &sections {
                    let sec_accent = hex_to_color32(&sec.accent_hex);

                    // Section Header Strip
                    let header_resp = egui::Frame::none()
                        .fill(Color32::from_white_alpha(12))
                        .inner_margin(egui::Margin {
                            left: 12.0,
                            right: 10.0,
                            top: 5.0,
                            bottom: 5.0,
                        })
                        .rounding(Rounding::ZERO)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(&sec.title)
                                        .monospace()
                                        .strong()
                                        .size(11.0)
                                        .color(Color32::WHITE),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} UNITS · {} ONLINE",
                                            sec.devices.len(),
                                            sec.online_count
                                        ))
                                        .monospace()
                                        .size(10.0)
                                        .color(Color32::from_gray(165)),
                                    );
                                });
                            });
                        });
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            header_resp.response.rect.min,
                            vec2(4.0, header_resp.response.rect.height()),
                        ),
                        Rounding::ZERO,
                        sec_accent,
                    );

                    ui.add_space(8.0);

                    match filter.view_mode {
                        StudioViewMode::Cards => {
                            let avail = ui.available_width();
                            let gap = 12.0;
                            let cols = if avail >= 1180.0 {
                                4usize
                            } else if avail >= 860.0 {
                                3usize
                            } else {
                                2usize
                            };
                            let card_w = ((avail - gap * (cols - 1) as f32) / cols as f32).max(220.0);

                            for row_chunk in sec.devices.chunks(cols) {
                                ui.horizontal(|ui| {
                                    for (idx, dev) in row_chunk.iter().enumerate() {
                                        render_studio_card(ui, dev, card_w, &mut action);
                                        if idx + 1 < row_chunk.len() {
                                            ui.add_space(gap);
                                        }
                                    }
                                });
                                ui.add_space(10.0);
                            }
                        }
                        StudioViewMode::RackStrips => {
                            for dev in &sec.devices {
                                render_studio_rack_strip(ui, dev, &mut action);
                                ui.add_space(4.0);
                            }
                            ui.add_space(8.0);
                        }
                    }

                    ui.add_space(10.0);
                }
            });

        action
    }

    /// Status feedback returned by [`render_native_patchbay`] when user triggers a routing action.
    #[derive(Debug, Clone, Default)]
    pub struct PatchbayUiAction {
        pub status_message: Option<String>,
    }

    fn transport_badge_color(kind: TransportKind) -> Color32 {
        match kind {
            TransportKind::OsNative => Color32::from_rgb(0, 120, 215),
            TransportKind::SerialMidi => Color32::from_rgb(217, 119, 6),
            TransportKind::RtpMidi => Color32::from_rgb(16, 185, 129),
            TransportKind::LegacyUsb => Color32::from_rgb(168, 85, 247),
            TransportKind::Virtual => Color32::from_rgb(100, 116, 139),
        }
    }

    fn format_hex_bytes(bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|b| format!("{:02X}", b))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Renders the Windows 8 Metro N×M MIDI Patchbay Matrix, Route Inspector, and
    /// Hardware Patchbay SysEx Controller natively in `egui`.
    pub fn render_native_patchbay(
        ui: &mut Ui,
        router: &mut MidiRouter,
        selected_route_id: &mut Option<String>,
        theme: &MetroTheme,
    ) -> PatchbayUiAction {
        let mut action = PatchbayUiAction::default();
        let accent = hex_to_color32(&theme.palette.accent_primary);

        // Top Multi-Stripe Accent Ribbon
        let stripe_height = 5.0;
        let stripe_w = ui.available_width() / theme.palette.stripes.len().max(1) as f32;
        let p_start = ui.cursor().min;
        let painter = ui.painter();
        for (i, col_hex) in theme.palette.stripes.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(p_start.x + (i as f32 * stripe_w), p_start.y),
                vec2(stripe_w, stripe_height),
            );
            painter.rect_filled(r, Rounding::ZERO, hex_to_color32(col_hex));
        }
        ui.add_space(stripe_height + 10.0);

        let inputs = router.list_inputs();
        let outputs = router.list_outputs();
        let active_routes = router.active_route_count();

        // Header Row
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("midi patchbay")
                    .size(40.0)
                    .color(Color32::WHITE)
                    .strong(),
            );
            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(format!(" {} INPUTS ", inputs.len()))
                    .monospace()
                    .strong()
                    .size(10.5)
                    .color(Color32::from_rgb(56, 189, 248))
                    .background_color(Color32::from_rgb(24, 26, 36)),
            );
            ui.label(
                egui::RichText::new(format!(" {} OUTPUTS ", outputs.len()))
                    .monospace()
                    .strong()
                    .size(10.5)
                    .color(Color32::from_rgb(52, 211, 153))
                    .background_color(Color32::from_rgb(24, 26, 36)),
            );
            ui.label(
                egui::RichText::new(format!(" {} ACTIVE ROUTES ", active_routes))
                    .monospace()
                    .strong()
                    .size(10.5)
                    .color(Color32::from_rgb(251, 191, 36))
                    .background_color(Color32::from_rgb(24, 26, 36)),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let panic_btn = egui::Button::new(
                    egui::RichText::new("■ PANIC (ALL NOTES OFF)")
                        .monospace()
                        .strong()
                        .size(10.5)
                        .color(Color32::WHITE),
                )
                .fill(Color32::from_rgb(185, 28, 28))
                .rounding(Rounding::ZERO)
                .min_size(vec2(170.0, 28.0));
                if ui.add(panic_btn).clicked() {
                    let sent = router.send_global_panic();
                    action.status_message = Some(format!(
                        "GLOBAL MIDI PANIC · {} ALL-NOTES-OFF MESSAGES SENT",
                        sent
                    ));
                }

                ui.add_space(8.0);

                let test_btn = egui::Button::new(
                    egui::RichText::new("▶ SEND TEST NOTE")
                        .monospace()
                        .strong()
                        .size(10.5)
                        .color(Color32::BLACK),
                )
                .fill(Color32::from_rgb(251, 191, 36))
                .rounding(Rounding::ZERO)
                .min_size(vec2(138.0, 28.0));
                if ui.add(test_btn).clicked() {
                    if let Some(first_in) = inputs.first() {
                        let delivered = router
                            .process_incoming(&first_in.id, &[0x90, 60, 108])
                            .unwrap_or(0);
                        action.status_message = Some(format!(
                            "TEST NOTE C4 SENT FROM '{}' → {} DESTINATION PORT(S)",
                            first_in.name, delivered
                        ));
                    }
                }
            });
        });

        ui.add_space(10.0);

        egui::ScrollArea::vertical()
            .id_salt("metro_native_patchbay_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // 1. N×M INTERACTIVE METRO ROUTING MATRIX
                egui::Frame::none()
                    .fill(Color32::from_rgb(16, 17, 24))
                    .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(40)))
                    .inner_margin(egui::Margin::same(12.0))
                    .rounding(Rounding::ZERO)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("N×M MIDI ROUTING MATRIX")
                                    .monospace()
                                    .strong()
                                    .size(11.5)
                                    .color(accent),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "Click any cell to connect / toggle route · Right-click to inspect without toggling",
                                )
                                .size(11.0)
                                .color(Color32::from_gray(155)),
                            );
                        });
                        ui.add_space(8.0);

                        let row_hdr_w = 275.0;
                        let cell_w = 132.0;
                        let cell_h = 38.0;

                        egui::ScrollArea::horizontal()
                            .id_salt("metro_patchbay_matrix_hscroll")
                            .show(ui, |ui| {
                                // Column Header Row (Destination Output Ports)
                                ui.horizontal(|ui| {
                                    ui.allocate_exact_size(vec2(row_hdr_w, 54.0), Sense::hover());
                                    for out_port in &outputs {
                                        let tx_cnt = router
                                            .telemetry
                                            .get(&out_port.id)
                                            .map(|t| t.tx_messages)
                                            .unwrap_or(0);
                                        egui::Frame::none()
                                            .fill(Color32::from_rgb(22, 24, 34))
                                            .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(30)))
                                            .inner_margin(egui::Margin::symmetric(6.0, 4.0))
                                            .rounding(Rounding::ZERO)
                                            .show(ui, |ui| {
                                                ui.set_width(cell_w - 14.0);
                                                ui.set_height(46.0);
                                                ui.horizontal(|ui| {
                                                    let tcol = transport_badge_color(out_port.transport);
                                                    ui.label(
                                                        egui::RichText::new(out_port.transport.short_badge())
                                                            .monospace()
                                                            .strong()
                                                            .size(8.5)
                                                            .color(Color32::WHITE)
                                                            .background_color(tcol),
                                                    );
                                                    ui.label(
                                                        egui::RichText::new(out_port.interface_family.display_badge())
                                                            .monospace()
                                                            .size(8.5)
                                                            .color(Color32::from_gray(175)),
                                                    );
                                                });
                                                let short_name: String = out_port.name.chars().take(18).collect();
                                                ui.label(
                                                    egui::RichText::new(short_name)
                                                        .strong()
                                                        .size(10.0)
                                                        .color(Color32::WHITE),
                                                );
                                                ui.label(
                                                    egui::RichText::new(format!("TX {}", tx_cnt))
                                                        .monospace()
                                                        .size(9.0)
                                                        .color(if tx_cnt > 0 {
                                                            Color32::from_rgb(52, 211, 153)
                                                        } else {
                                                            Color32::from_gray(120)
                                                        }),
                                                );
                                            });
                                        ui.add_space(4.0);
                                    }
                                });

                                ui.add_space(6.0);

                                // Matrix Rows (Source Input Ports × Destination Output Ports)
                                for in_port in &inputs {
                                    let rx_cnt = router
                                        .telemetry
                                        .get(&in_port.id)
                                        .map(|t| t.rx_messages)
                                        .unwrap_or(0);
                                    ui.horizontal(|ui| {
                                        // Row header (Source Port)
                                        egui::Frame::none()
                                            .fill(Color32::from_rgb(22, 24, 34))
                                            .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(30)))
                                            .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                                            .rounding(Rounding::ZERO)
                                            .show(ui, |ui| {
                                                ui.set_width(row_hdr_w - 18.0);
                                                ui.set_height(cell_h - 8.0);
                                                ui.horizontal(|ui| {
                                                    let tcol = transport_badge_color(in_port.transport);
                                                    ui.label(
                                                        egui::RichText::new(in_port.transport.short_badge())
                                                            .monospace()
                                                            .strong()
                                                            .size(8.5)
                                                            .color(Color32::WHITE)
                                                            .background_color(tcol),
                                                    );
                                                    ui.label(
                                                        egui::RichText::new(in_port.interface_family.display_badge())
                                                            .monospace()
                                                            .size(8.5)
                                                            .color(Color32::from_gray(165)),
                                                    );
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(egui::Align::Center),
                                                        |ui| {
                                                            ui.label(
                                                                egui::RichText::new(format!("RX {}", rx_cnt))
                                                                    .monospace()
                                                                    .size(9.0)
                                                                    .color(if rx_cnt > 0 {
                                                                        Color32::from_rgb(56, 189, 248)
                                                                    } else {
                                                                        Color32::from_gray(120)
                                                                    }),
                                                            );
                                                        },
                                                    );
                                                });
                                                let short_in: String = in_port.name.chars().take(36).collect();
                                                ui.label(
                                                    egui::RichText::new(short_in)
                                                        .strong()
                                                        .size(10.5)
                                                        .color(Color32::WHITE),
                                                );
                                            });

                                        // Intersection Cells
                                        for out_port in &outputs {
                                            let existing = router.find_route(&in_port.id, &out_port.id).cloned();
                                            let is_enabled = existing.as_ref().is_some_and(|r| r.enabled);
                                            let is_selected = existing
                                                .as_ref()
                                                .is_some_and(|r| selected_route_id.as_deref() == Some(r.id.as_str()));

                                            let (cell_rect, resp) = ui.allocate_exact_size(
                                                vec2(cell_w, cell_h),
                                                Sense::click(),
                                            );
                                            let p = ui.painter();
                                            let bg = if is_enabled {
                                                accent
                                            } else if resp.hovered() {
                                                Color32::from_rgb(36, 39, 54)
                                            } else {
                                                Color32::from_rgb(20, 21, 30)
                                            };
                                            let stroke = if is_selected {
                                                Stroke::new(2.0f32, Color32::WHITE)
                                            } else {
                                                Stroke::new(1.0f32, Color32::from_white_alpha(38))
                                            };

                                            p.rect_filled(cell_rect, Rounding::ZERO, bg);
                                            p.rect_stroke(cell_rect, Rounding::ZERO, stroke);

                                            if let Some(ref r) = existing {
                                                let txt_col = if is_enabled {
                                                    contrast_text_for(accent)
                                                } else {
                                                    Color32::from_gray(145)
                                                };
                                                let mut label = r.channel_map.matrix_label();
                                                if r.filter.pass_clock {
                                                    label.push_str(" · CLK");
                                                }
                                                let display = if is_enabled {
                                                    label
                                                } else {
                                                    format!("OFF ({})", label)
                                                };
                                                p.text(
                                                    cell_rect.center(),
                                                    egui::Align2::CENTER_CENTER,
                                                    display,
                                                    egui::FontId::monospace(10.0),
                                                    txt_col,
                                                );
                                            } else {
                                                p.text(
                                                    cell_rect.center(),
                                                    egui::Align2::CENTER_CENTER,
                                                    "·",
                                                    egui::FontId::monospace(14.0),
                                                    Color32::from_gray(85),
                                                );
                                            }

                                            if resp.secondary_clicked() {
                                                if let Some(ref r) = existing {
                                                    *selected_route_id = Some(r.id.clone());
                                                }
                                            } else if resp.clicked() {
                                                let id = router.toggle_matrix_cell(&in_port.id, &out_port.id);
                                                *selected_route_id = Some(id);
                                                action.status_message = Some(format!(
                                                    "PATCHBAY UPDATED · {} → {}",
                                                    in_port.name, out_port.name
                                                ));
                                            }
                                            ui.add_space(4.0);
                                        }
                                    });
                                    ui.add_space(4.0);
                                }
                            });
                    });

                ui.add_space(12.0);

                // 2. BOTTOM SPLIT: ROUTE INSPECTOR (LEFT) + HARDWARE PATCHBAY SYSEX CONTROL (RIGHT)
                ui.columns(2, |cols| {
                    // Left: Selected Route Inspector
                    egui::Frame::none()
                        .fill(Color32::from_rgb(16, 17, 24))
                        .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(40)))
                        .inner_margin(egui::Margin::same(12.0))
                        .rounding(Rounding::ZERO)
                        .show(&mut cols[0], |ui| {
                            ui.label(
                                egui::RichText::new("SELECTED ROUTE INSPECTOR")
                                    .monospace()
                                    .strong()
                                    .size(11.0)
                                    .color(accent),
                            );
                            ui.add_space(6.0);

                            let sel_id = selected_route_id.clone().or_else(|| {
                                router.routes.first().map(|r| r.id.clone())
                            });
                            if selected_route_id.is_none() {
                                *selected_route_id = sel_id.clone();
                            }

                            if let Some(ref route_id) = sel_id {
                                let mut remove_clicked = false;
                                if let Some(route) = router.get_route_mut(route_id) {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(&route.name)
                                                .strong()
                                                .size(13.0)
                                                .color(Color32::WHITE),
                                        );
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let en_btn = egui::Button::new(
                                                egui::RichText::new(if route.enabled { "ENABLED" } else { "BYPASSED" })
                                                    .monospace()
                                                    .strong()
                                                    .size(10.0)
                                                    .color(if route.enabled { Color32::BLACK } else { Color32::WHITE }),
                                            )
                                            .fill(if route.enabled {
                                                Color32::from_rgb(52, 211, 153)
                                            } else {
                                                Color32::from_gray(60)
                                            })
                                            .rounding(Rounding::ZERO);
                                            if ui.add(en_btn).clicked() {
                                                route.enabled = !route.enabled;
                                            }
                                        });
                                    });
                                    ui.add_space(6.0);

                                    // Channel Map selector
                                    ui.label(
                                        egui::RichText::new("CHANNEL MAPPING:")
                                            .monospace()
                                            .size(10.0)
                                            .color(Color32::from_gray(165)),
                                    );
                                    ui.add_space(3.0);
                                    ui.horizontal_wrapped(|ui| {
                                        let presets: [(ChannelMap, &str); 7] = [
                                            (ChannelMap::PassAll, "PASS ALL"),
                                            (ChannelMap::RemapTo(1), "→ CH 01"),
                                            (ChannelMap::RemapTo(2), "→ CH 02"),
                                            (ChannelMap::RemapTo(5), "→ CH 05"),
                                            (ChannelMap::RemapTo(10), "→ CH 10"),
                                            (ChannelMap::RemapTo(11), "→ CH 11"),
                                            (ChannelMap::RemapTo(16), "→ CH 16"),
                                        ];
                                        for (cm, lbl) in presets {
                                            let active = route.channel_map == cm;
                                            let btn = egui::Button::new(
                                                egui::RichText::new(lbl)
                                                    .monospace()
                                                    .strong()
                                                    .size(9.5)
                                                    .color(if active { Color32::BLACK } else { Color32::WHITE }),
                                            )
                                            .fill(if active { Color32::WHITE } else { Color32::from_rgb(28, 30, 42) })
                                            .rounding(Rounding::ZERO);
                                            if ui.add(btn).clicked() {
                                                route.channel_map = cm;
                                            }
                                        }
                                    });

                                    ui.add_space(8.0);
                                    ui.label(
                                        egui::RichText::new("MESSAGE FILTERS:")
                                            .monospace()
                                            .size(10.0)
                                            .color(Color32::from_gray(165)),
                                    );
                                    ui.add_space(3.0);
                                    ui.horizontal_wrapped(|ui| {
                                        let flags: [(&str, &mut bool); 6] = [
                                            ("NOTES / CC", &mut route.filter.pass_notes_and_cc),
                                            ("PROG CHG", &mut route.filter.pass_program_change),
                                            ("SYSEX", &mut route.filter.pass_sysex),
                                            ("CLOCK", &mut route.filter.pass_clock),
                                            ("TRANSPORT", &mut route.filter.pass_transport),
                                            ("ACT SENSE", &mut route.filter.pass_active_sensing),
                                        ];
                                        for (lbl, flag) in flags {
                                            let btn = egui::Button::new(
                                                egui::RichText::new(lbl)
                                                    .monospace()
                                                    .strong()
                                                    .size(9.5)
                                                    .color(if *flag { Color32::BLACK } else { Color32::from_gray(170) }),
                                            )
                                            .fill(if *flag {
                                                Color32::from_rgb(251, 191, 36)
                                            } else {
                                                Color32::from_rgb(28, 30, 42)
                                            })
                                            .rounding(Rounding::ZERO);
                                            if ui.add(btn).clicked() {
                                                *flag = !*flag;
                                            }
                                        }
                                    });

                                    ui.add_space(8.0);
                                    let del = egui::Button::new(
                                        egui::RichText::new("REMOVE ROUTE")
                                            .monospace()
                                            .strong()
                                            .size(9.5)
                                            .color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(127, 29, 29))
                                    .rounding(Rounding::ZERO);
                                    if ui.add(del).clicked() {
                                        remove_clicked = true;
                                    }
                                }
                                if remove_clicked {
                                    router.remove_route(route_id);
                                    *selected_route_id = router.routes.first().map(|r| r.id.clone());
                                }
                            } else {
                                ui.label(
                                    egui::RichText::new("Click any cell in the matrix above to create & inspect a MIDI route.")
                                        .size(11.5)
                                        .color(Color32::from_gray(150)),
                                );
                            }
                        });

                    // Right: Hardware Patchbay SysEx Controller (Unitor8 / MOTU / Roland UM-880)
                    egui::Frame::none()
                        .fill(Color32::from_rgb(16, 17, 24))
                        .stroke(Stroke::new(1.0f32, Color32::from_white_alpha(40)))
                        .inner_margin(egui::Margin::same(12.0))
                        .rounding(Rounding::ZERO)
                        .show(&mut cols[1], |ui| {
                            ui.label(
                                egui::RichText::new("HARDWARE PATCHBAY SYSEX CONTROL")
                                    .monospace()
                                    .strong()
                                    .size(11.0)
                                    .color(Color32::from_rgb(56, 189, 248)),
                            );
                            ui.add_space(6.0);

                            // Emagic Unitor8 / AMT8
                            let unitor_port = outputs
                                .iter()
                                .find(|p| p.interface_family == HardwareInterfaceFamily::EmagicUnitor)
                                .map(|p| p.id.clone());
                            ui.label(
                                egui::RichText::new("EMAGIC UNITOR8 / AMT8 (F0 00 20 31 64 ...)")
                                    .monospace()
                                    .size(10.0)
                                    .color(Color32::from_gray(190)),
                            );
                            ui.horizontal_wrapped(|ui| {
                                for patch_idx in 0u8..4 {
                                    let btn = egui::Button::new(
                                        egui::RichText::new(format!("PATCH {}", patch_idx + 1))
                                            .monospace()
                                            .strong()
                                            .size(9.5)
                                            .color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(30, 64, 175))
                                    .rounding(Rounding::ZERO);
                                    if ui.add(btn).clicked() {
                                        let bytes = EmagicUnitorSysEx::recall_patch(0, patch_idx);
                                        if let Some(ref pid) = unitor_port {
                                            let _ = router.send_direct(pid, &bytes, &PacingConfig::default());
                                        }
                                        action.status_message = Some(format!(
                                            "UNITOR8 PATCH {} SENT · {}",
                                            patch_idx + 1,
                                            format_hex_bytes(&bytes)
                                        ));
                                    }
                                }
                                let panic_u = egui::Button::new(
                                    egui::RichText::new("UNITOR PANIC")
                                        .monospace()
                                        .strong()
                                        .size(9.5)
                                        .color(Color32::WHITE),
                                )
                                .fill(Color32::from_rgb(153, 27, 27))
                                .rounding(Rounding::ZERO);
                                if ui.add(panic_u).clicked() {
                                    let bytes = EmagicUnitorSysEx::all_notes_off_panic(0);
                                    if let Some(ref pid) = unitor_port {
                                        let _ = router.send_direct(pid, &bytes, &PacingConfig::default());
                                    }
                                    action.status_message = Some(format!(
                                        "UNITOR8 PANIC SENT · {}",
                                        format_hex_bytes(&bytes)
                                    ));
                                }
                            });

                            ui.add_space(8.0);

                            // MOTU Express XT / MTP AV
                            let motu_port = outputs
                                .iter()
                                .find(|p| p.interface_family == HardwareInterfaceFamily::MotuExpress)
                                .map(|p| p.id.clone());
                            ui.label(
                                egui::RichText::new("MOTU MIDI EXPRESS XT / MTP AV (F0 00 00 3B ...)")
                                    .monospace()
                                    .size(10.0)
                                    .color(Color32::from_gray(190)),
                            );
                            ui.horizontal_wrapped(|ui| {
                                for preset in 1u8..=4 {
                                    let btn = egui::Button::new(
                                        egui::RichText::new(format!("PRESET {}", preset))
                                            .monospace()
                                            .strong()
                                            .size(9.5)
                                            .color(Color32::BLACK),
                                    )
                                    .fill(Color32::from_rgb(245, 158, 11))
                                    .rounding(Rounding::ZERO);
                                    if ui.add(btn).clicked() {
                                        let bytes = MotuExpressSysEx::recall_preset(preset);
                                        if let Some(ref pid) = motu_port {
                                            let _ = router.send_direct(pid, &bytes, &PacingConfig::default());
                                        }
                                        action.status_message = Some(format!(
                                            "MOTU PRESET {} SENT · {}",
                                            preset,
                                            format_hex_bytes(&bytes)
                                        ));
                                    }
                                }
                            });

                            ui.add_space(8.0);

                            // Roland UM-880
                            let fallback_out = outputs.first().map(|p| p.id.clone());
                            ui.label(
                                egui::RichText::new("ROLAND UM-880 / UM-550 (F0 41 10 00 4D 12 ...)")
                                    .monospace()
                                    .size(10.0)
                                    .color(Color32::from_gray(190)),
                            );
                            ui.horizontal_wrapped(|ui| {
                                for patch in 1u8..=4 {
                                    let btn = egui::Button::new(
                                        egui::RichText::new(format!("MEM {}", patch))
                                            .monospace()
                                            .strong()
                                            .size(9.5)
                                            .color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(234, 88, 12))
                                    .rounding(Rounding::ZERO);
                                    if ui.add(btn).clicked() {
                                        let bytes = RolandUm880SysEx::recall_patch(0x10, patch);
                                        if let Some(ref pid) = fallback_out {
                                            let _ = router.send_direct(pid, &bytes, &PacingConfig::default());
                                        }
                                        action.status_message = Some(format!(
                                            "ROLAND UM-880 MEM {} SENT · {}",
                                            patch,
                                            format_hex_bytes(&bytes)
                                        ));
                                    }
                                }
                            });
                        });
                });
            });

        action
    }
}
