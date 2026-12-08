#[cfg(feature = "native")]
pub mod native_ui {
    use egui::{
        pos2, vec2, Color32, Context, Rect, Response, Rounding,
        Sense, Stroke, Ui, Visuals,
    };
    use crate::layout::{MetroColumn, MetroHub};
    use crate::store::ParameterStore;
    use crate::theme::{MetroTheme, VibrancyMode};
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

        let page_bg = hex_to_color32(&theme.palette.page_bg);
        let accent = hex_to_color32(&theme.palette.accent_primary);

        visuals.panel_fill = page_bg;
        visuals.window_fill = page_bg;
        visuals.selection.bg_fill = accent;

        ctx.set_visuals(visuals);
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

            // Render parameters inside column
            for param in &col.parameters {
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
                }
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
