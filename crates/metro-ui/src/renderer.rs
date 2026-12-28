use omnipatch_midi::{MidiRouter, TransportKind};
use crate::layout::{DeviceClass, MetroColumn, MetroHub, TileSize};
use crate::studio::StudioWorkspace;
use crate::theme::{MetroTheme, VibrancyMode};
use crate::widget::{ParameterDef, WidgetType};

/// Universal HTML/CSS/JS renderer for Windows 8 Metro UI
pub struct MetroHtmlRenderer;

impl MetroHtmlRenderer {
    /// Compiles a MetroHub and MetroTheme into a self-contained, interactive HTML5 application
    pub fn render_to_html(hub: &MetroHub, theme: &MetroTheme) -> String {
        let mode_class = match theme.mode {
            VibrancyMode::SolidColor => "mode-solid",
            VibrancyMode::SurfaceLight => "mode-light",
            VibrancyMode::NeonDark => "mode-dark",
        };

        let mut columns_html = String::new();
        for (idx, col) in hub.columns.iter().enumerate() {
            columns_html.push_str(&Self::render_column(col, idx + 1));
        }

        let mut tiles_html = String::new();
        for tile in &hub.tiles {
            let (span_class, size_label) = match tile.size {
                TileSize::Square1x1 => ("", "1x1"),
                TileSize::Wide2x1 => ("col-span-2", "2x1"),
                TileSize::Large2x2 => ("col-span-2 row-span-2 p-6", "2x2"),
            };

            let badge_html = tile.badge.as_deref().map(|b| {
                format!(r#"<span class="text-xs font-black uppercase tracking-widest bg-black text-white px-2 py-0.5 font-mono">{}</span>"#, b)
            }).unwrap_or_default();

            let graphic_html = if let Some(hw) = tile.hardware_graphic {
                let (w, h) = match tile.size {
                    TileSize::Square1x1 => (128, 52),
                    TileSize::Wide2x1 => (160, 64),
                    TileSize::Large2x2 => (220, 88),
                };
                format!(r#"<div class="my-auto py-1 opacity-95">{}</div>"#, hw.to_svg(w, h))
            } else if let Some(g) = tile.glyph {
                format!(r#"<div class="my-auto py-1 opacity-90">{}</div>"#, g.to_svg(42, "currentColor"))
            } else {
                String::new()
            };

            let value_html = tile.live_value.as_deref().map(|v| {
                format!(r#"<div class="text-4xl font-light font-mono my-2">{}</div>"#, v)
            }).unwrap_or_default();

            tiles_html.push_str(&format!(
                r#"
                <div class="metro-tile {span_class}" style="background-color: {bg}; color: {text};" onclick="{action}">
                  <div class="flex justify-between items-start">
                    {badge_html}
                    <span class="text-[10px] font-mono font-bold opacity-75">{size_label}</span>
                  </div>
                  {graphic_html}
                  <div>
                    {value_html}
                    <div class="text-2xl font-light leading-tight">{title}</div>
                    <div class="text-xs opacity-90 mt-1">{subtitle}</div>
                  </div>
                </div>
                "#,
                span_class = span_class,
                bg = tile.bg_color,
                text = tile.text_color,
                action = tile.action.as_deref().unwrap_or(""),
                badge_html = badge_html,
                graphic_html = graphic_html,
                size_label = size_label,
                value_html = value_html,
                title = tile.title,
                subtitle = tile.subtitle.as_deref().unwrap_or(""),
            ));
        }

        let stripes_html: String = theme.palette.stripes.iter().map(|c| {
            format!(r#"<span style="background-color: {}; flex: 1;"></span>"#, c)
        }).collect();

        // Serialize grouped built-in themes for the interactive Metro Theme Dropdown
        let grouped_themes_json = {
            let payload: Vec<serde_json::Value> = MetroTheme::grouped_builtin()
                .iter()
                .map(|(group, themes)| {
                    serde_json::json!({
                        "group": group.short_label(),
                        "label": group.label(),
                        "themes": themes.iter().map(|t| serde_json::json!({
                            "id": t.id,
                            "name": t.name,
                            "badge": t.manufacturer_badge,
                            "page_bg": t.palette.page_bg,
                            "accent": t.palette.accent_primary,
                            "cols": [
                                [t.palette.col1, t.palette.col1_text],
                                [t.palette.col2, t.palette.col2_text],
                                [t.palette.col3, t.palette.col3_text],
                                [t.palette.col4, t.palette.col4_text],
                                [t.palette.col5, t.palette.col5_text],
                            ],
                            "stripes": t.palette.stripes,
                        })).collect::<Vec<_>>()
                    })
                })
                .collect();
            serde_json::to_string(&payload).unwrap_or_else(|_| "[]".to_string())
        };

        let active_swatches_html = format!(
            r#"<span class="metro-dd-swatches"><span style="background:{c1}"></span><span style="background:{c2}"></span><span style="background:{c3}"></span><span style="background:{c4}"></span></span>"#,
            c1 = theme.palette.col1,
            c2 = theme.palette.col2,
            c3 = theme.palette.col3,
            c4 = theme.palette.col4,
        );

        // RENDER ONLY THE ACTIVE CAPABILITY PIVOTS (No dummy/empty tabs for missing features!)
        let active_pivots = hub.capabilities.active_pivots();
        let initial_pivot = active_pivots
            .first()
            .map(|p| p.id_str())
            .unwrap_or("voice");
        let mut pivot_nav_html = String::new();
        for (idx, pivot) in active_pivots.iter().enumerate() {
            let is_first = idx == 0;
            let active_class = if is_first { "is-active" } else { "" };
            pivot_nav_html.push_str(&format!(
                r#"<button class="metro-pivot-btn {active_class}" data-pivot-btn="{id}" onclick="selectPivot('{id}', this)">{label}</button>"#,
                id = pivot.id_str(),
                label = pivot.label(),
                active_class = active_class,
            ));
        }
        // Add an "all modules" panorama toggle when there are multiple pivots
        if active_pivots.len() > 1 {
            pivot_nav_html.push_str(
                r#"<button class="metro-pivot-btn" data-pivot-btn="all" onclick="selectPivot('all', this)">all modules</button>"#,
            );
        }

        // Custom photo-verified Windows 8 Metro hardware icon for this exact instrument!
        let hw_icon_svg = crate::icon::SynthHardwareGraphic::svg_for_device(
            &hub.device_manufacturer,
            &hub.device_model,
            150,
            60,
        );

        let specs_html: String = hub
            .hardware_specs
            .iter()
            .map(|s| format!(r#"<span class="ed-spec-pill">{s}</span>"#))
            .collect();

        let banks_options_html: String = if hub.patch_banks.is_empty() {
            r#"<option>User Bank A</option>"#.to_string()
        } else {
            hub.patch_banks
                .iter()
                .map(|b| format!(r#"<option>{b}</option>"#))
                .collect()
        };

        let presets_json = serde_json::to_string(&hub.preset_names).unwrap_or_else(|_| "[]".to_string());
        let dx7_algs_json = crate::fm_algorithms::dx7_algorithms_json();
        let sysex_banner = if hub.sysex_summary.is_empty() {
            "MIDI CC / SYSEX".to_string()
        } else {
            hub.sysex_summary.clone()
        };

        format!(
            r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title} — OmniPatch Metro Editor</title>
  <style>
    * {{
      border-radius: 0px !important;
      box-sizing: border-box;
      -webkit-font-smoothing: antialiased;
    }}

    body {{
      font-family: 'Segoe UI', -apple-system, BlinkMacSystemFont, sans-serif;
      user-select: none;
      overflow-x: auto;
      transition: background-color 0.15s ease, color 0.15s ease;
    }}

    .font-mono-code {{ font-family: 'JetBrains Mono', monospace; }}

    /* Typography */
    .metro-title-huge {{
      font-size: 52px;
      font-weight: 200;
      letter-spacing: -0.03em;
      line-height: 1;
    }}

    /* Vibrancy Modes */
    body.mode-solid {{
      background-color: var(--page-bg);
      color: #ffffff;
    }}
    body.mode-solid .metro-col-surface {{
      background-color: var(--col-bg);
      color: var(--col-text);
    }}
    body.mode-solid .metro-card-panel {{
      background-color: rgba(0, 0, 0, 0.2);
      border: 1px solid rgba(255, 255, 255, 0.2);
    }}

    body.mode-light {{
      background-color: #f4f4f7;
      color: #111116;
    }}
    body.mode-light .metro-col-surface {{
      background-color: #ffffff;
      color: #111116;
      border-top: 8px solid var(--col-bg);
      box-shadow: 0 4px 14px rgba(0,0,0,0.06);
    }}
    body.mode-light .metro-card-panel {{
      background-color: #f9f9fb;
      border: 1px solid #e2e2e8;
    }}
    body.mode-light .ed-hero {{ border-bottom-color: rgba(17,17,22,0.16); }}
    body.mode-light .ed-pivot-bar {{ border-bottom-color: rgba(17,17,22,0.16); }}
    body.mode-light .metro-pivot-btn {{ color: rgba(17,17,22,0.52); }}
    body.mode-light .metro-pivot-btn:hover {{ color: #111116; }}
    body.mode-light .metro-pivot-btn.is-active {{ color: #111116; border-bottom-color: var(--accent); }}
    body.mode-light .ed-col-head {{ border-bottom-color: rgba(17,17,22,0.18); }}
    body.mode-light .ed-col-foot {{ border-top-color: rgba(17,17,22,0.14); }}
    body.mode-light .metro-slider-bar {{ background: rgba(17,17,22,0.16); border-color: rgba(17,17,22,0.22); }}
    body.mode-light .metro-slider-fill {{ background: var(--col-bg); }}
    body.mode-light .ed-seg-btn {{ background: #f2f3f7; border-color: rgba(17,17,22,0.28); color: #111116; }}
    body.mode-light .ed-seg-btn.is-active {{ background: #111116; border-color: #111116; color: #ffffff; }}
    body.mode-light .ed-cc-tag {{ background: rgba(17,17,22,0.1); border-color: rgba(17,17,22,0.2); color: #111116; }}
    body.mode-light .ed-viz-box {{ background: #161822 !important; color: #ffffff; border-color: #161822; }}

    body.mode-dark {{
      background-color: #0b0c10;
      color: #ffffff;
    }}
    body.mode-dark .metro-col-surface {{
      background-color: #13141c;
      color: #ffffff;
      border-top: 6px solid var(--col-bg);
      border-bottom: 4px solid var(--col-bg);
    }}
    body.mode-dark .metro-card-panel {{
      background-color: #1b1c26;
      border: 1px solid #282a3a;
    }}

    /* Sliders */
    .metro-slider-bar {{
      height: 8px;
      margin: 11px 0 8px 0;
      background: rgba(0, 0, 0, 0.38);
      position: relative;
      cursor: pointer;
      border: 1px solid rgba(255, 255, 255, 0.22);
    }}
    .metro-slider-fill {{
      height: 100%;
      background: #ffffff;
      transition: width 0.05s ease;
    }}
    .metro-slider-thumb {{
      width: 12px;
      height: 22px;
      background: #ffffff;
      border: 2px solid #000000;
      position: absolute;
      top: -8px;
      box-shadow: 0 2px 5px rgba(0,0,0,0.42);
      pointer-events: none;
    }}

    /* WinRT Toggle */
    .metro-toggle-box {{
      width: 48px;
      height: 22px;
      border: 2px solid currentColor;
      background: rgba(0, 0, 0, 0.25);
      position: relative;
      cursor: pointer;
      transition: all 0.12s ease;
    }}
    .metro-toggle-box .thumb {{
      width: 12px;
      height: 14px;
      background: #ffffff;
      position: absolute;
      top: 2px;
      left: 2px;
      transition: all 0.12s cubic-bezier(0.1, 0.9, 0.2, 1);
    }}
    .metro-toggle-box.is-on {{
      background: #ffffff;
    }}
    .metro-toggle-box.is-on .thumb {{
      background: #000000;
      left: 30px;
    }}

    /* Tiles */
    .metro-tile {{
      cursor: pointer;
      position: relative;
      display: flex;
      flex-direction: column;
      justify-content: space-between;
      padding: 16px;
      transition: transform 0.08s ease, outline 0.08s ease;
    }}
    .metro-tile:hover {{
      outline: 3px solid #ffffff;
      z-index: 10;
    }}
    .metro-tile:active {{
      transform: perspective(600px) scale(0.97) rotateX(2deg);
    }}

    /* Self-contained Windows 8 Metro Theme Dropdown (works 100% offline) */
    .metro-dd-wrap {{ position: relative; display: inline-block; }}
    .metro-dd-trigger {{
      display: flex; align-items: center; gap: 10px; min-width: 268px;
      padding: 5px 10px; background: rgba(16, 16, 20, 0.78); color: #ffffff;
      border: 2px solid rgba(255, 255, 255, 0.45); cursor: pointer; text-align: left;
      font-family: inherit;
    }}
    .metro-dd-trigger:hover {{ background: rgba(24, 24, 30, 0.96); border-color: var(--accent); }}
    .metro-dd-swatches {{ display: inline-flex; height: 16px; border: 1px solid rgba(255,255,255,0.4); flex-shrink: 0; }}
    .metro-dd-swatches > span {{ display: block; width: 6px; height: 100%; }}
    .metro-dd-label-col {{ display: flex; flex-direction: column; flex: 1; min-width: 0; line-height: 1.15; }}
    .metro-dd-micro {{ font-size: 9px; font-family: 'JetBrains Mono', monospace; letter-spacing: 0.12em; color: rgba(255,255,255,0.62); text-transform: uppercase; }}
    .metro-dd-active-name {{ font-size: 12px; font-weight: 700; color: #ffffff; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
    .metro-dd-caret {{ font-size: 10px; color: rgba(255,255,255,0.8); font-family: 'JetBrains Mono', monospace; padding-left: 4px; }}
    .metro-dd-menu {{
      position: absolute; left: 0; top: calc(100% + 4px); width: 376px;
      background: #101014; border: 2px solid var(--accent); padding: 10px;
      z-index: 60; color: #ffffff;
    }}
    .metro-dd-menu.is-hidden {{ display: none; }}
    .metro-dd-head {{ display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px; }}
    .metro-dd-title {{ font-size: 11px; font-family: 'JetBrains Mono', monospace; font-weight: 700; letter-spacing: 0.1em; }}
    .metro-dd-count {{ font-size: 10px; font-family: 'JetBrains Mono', monospace; font-weight: 700; padding: 2px 6px; background: var(--accent); color: #000000; }}
    .metro-dd-search {{
      width: 100%; padding: 6px 8px; margin-bottom: 8px; font-size: 12px;
      background: #1c1c24; border: 1px solid rgba(255,255,255,0.28); color: #ffffff; outline: none;
    }}
    .metro-dd-search:focus {{ border-color: #ffffff; }}
    .metro-dd-tabs {{ display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; margin-bottom: 8px; }}
    .metro-dd-tab {{
      padding: 5px 4px; font-size: 10px; font-family: 'JetBrains Mono', monospace; font-weight: 700;
      text-transform: uppercase; border: 1px solid rgba(255,255,255,0.18); cursor: pointer;
      background: #202028; color: rgba(255,255,255,0.82);
    }}
    .metro-dd-tab:hover {{ background: #2d2d38; }}
    .metro-dd-tab.is-active {{ background: #ffffff; color: #000000; border-color: #ffffff; }}
    .metro-dd-list {{ max-height: 350px; overflow-y: auto; border-top: 1px solid rgba(255,255,255,0.16); padding-top: 6px; padding-right: 4px; }}
    .metro-dd-group {{
      display: flex; justify-content: space-between; font-size: 10px; font-family: 'JetBrains Mono', monospace;
      font-weight: 700; letter-spacing: 0.08em; color: var(--accent); padding: 8px 2px 4px;
    }}
    .metro-dd-row {{
      width: 100%; display: flex; align-items: center; gap: 10px; padding: 6px 8px; margin-bottom: 3px;
      border: none; border-left: 4px solid transparent; cursor: pointer; text-align: left;
      background: #17171e; color: #ffffff; font-family: inherit;
    }}
    .metro-dd-row:hover {{ background: #2a2a36; }}
    .metro-dd-row.is-active {{ background: #ffffff; color: #000000; }}
    .metro-dd-row-name {{ font-size: 12px; font-weight: 600; flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
    .metro-dd-row-badge {{ font-size: 9.5px; font-family: 'JetBrains Mono', monospace; text-transform: uppercase; opacity: 0.65; }}
    .metro-dd-row.is-active .metro-dd-row-badge {{ opacity: 1; font-weight: 700; color: #000000; }}

    /* 100%-Offline Individual Hardware Editor Layout CSS */
    html, body {{ margin: 0; padding: 0; min-height: 100vh; }}
    .ed-ribbon {{ height: 6px; width: 100%; display: flex; }}
    .ed-topbar {{
      padding: 9px 24px; background: rgba(0,0,0,0.48); border-bottom: 1px solid rgba(255,255,255,0.12);
      display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px;
      position: relative; z-index: 40;
    }}
    .ed-topbar-left, .ed-topbar-right {{ display: flex; align-items: center; gap: 9px; flex-wrap: wrap; }}
    .ed-badge {{ font-size: 11px; font-weight: 900; letter-spacing: 0.12em; text-transform: uppercase; padding: 4px 10px; color: #000000; font-family: 'JetBrains Mono', monospace; }}
    .ed-brand {{ font-size: 12px; font-weight: 700; letter-spacing: 0.14em; text-transform: uppercase; font-family: 'JetBrains Mono', monospace; color: rgba(255,255,255,0.82); }}
    .ed-btn-group {{ display: inline-flex; align-items: center; border: 1px solid rgba(255,255,255,0.22); background: rgba(0,0,0,0.34); padding: 2px; gap: 2px; }}
    .ed-btn-mode {{
      padding: 5px 10px; font-size: 11px; font-weight: 700; text-transform: uppercase; border: none;
      background: transparent; color: rgba(255,255,255,0.75); cursor: pointer; font-family: inherit;
    }}
    .ed-btn-mode.is-active, .ed-btn-mode:hover {{ background: #ffffff; color: #000000; }}
    .ed-main {{ flex: 1; padding: 18px 28px 28px; overflow-x: auto; }}
    .ed-hero {{
      display: flex; align-items: center; justify-content: space-between; gap: 18px; flex-wrap: wrap;
      border-bottom: 1px solid rgba(255,255,255,0.16); padding-bottom: 12px; margin-bottom: 12px;
    }}
    .ed-hero-left {{ display: flex; align-items: center; gap: 16px; min-width: 0; flex: 1 1 540px; }}
    .ed-hw-frame {{
      background: rgba(10,12,18,0.68); border: 1px solid rgba(255,255,255,0.2);
      padding: 6px 10px; display: flex; align-items: center; justify-content: center; flex-shrink: 0;
    }}
    .ed-title-block {{ display: flex; flex-direction: column; gap: 5px; min-width: 0; }}
    .ed-title-row {{ display: flex; align-items: baseline; gap: 12px; flex-wrap: wrap; }}
    .ed-subtitle {{ font-size: 12px; font-family: 'JetBrains Mono', monospace; text-transform: uppercase; opacity: 0.78; letter-spacing: 0.06em; }}
    .ed-specs {{ display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }}
    .ed-spec-pill {{
      font-size: 10px; font-family: 'JetBrains Mono', monospace; font-weight: 700; letter-spacing: 0.08em;
      padding: 2px 7px; background: rgba(0,0,0,0.42); border: 1px solid rgba(255,255,255,0.22); color: rgba(255,255,255,0.9);
    }}
    .ed-patch-dock {{
      display: flex; flex-direction: column; align-items: flex-end; gap: 8px;
    }}
    .ed-patch-bar {{
      display: flex; align-items: center; gap: 6px; background: rgba(0,0,0,0.48);
      border: 2px solid rgba(255,255,255,0.85); padding: 6px 10px;
    }}
    .ed-bank-select {{
      background: #141720; color: #ffffff; border: 1px solid rgba(255,255,255,0.28);
      padding: 4px 8px; font-size: 11px; font-family: 'JetBrains Mono', monospace; font-weight: 700;
    }}
    .ed-step-btn {{
      background: rgba(255,255,255,0.14); color: #ffffff; border: 1px solid rgba(255,255,255,0.3);
      padding: 4px 8px; font-size: 11px; font-weight: 900; cursor: pointer;
    }}
    .ed-step-btn:hover {{ background: #ffffff; color: #000000; }}
    .ed-patch-name {{ font-family: 'JetBrains Mono', monospace; font-size: 14px; font-weight: 700; padding: 0 8px; min-width: 190px; text-align: center; }}
    .ed-actions {{ display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }}
    .ed-action-btn {{
      padding: 4px 10px; font-size: 10.5px; font-family: 'JetBrains Mono', monospace; font-weight: 700;
      text-transform: uppercase; letter-spacing: 0.06em; cursor: pointer;
      background: rgba(0,0,0,0.42); color: #ffffff; border: 1px solid rgba(255,255,255,0.32);
    }}
    .ed-action-btn:hover, .ed-action-btn.is-active {{ background: var(--accent); color: #000000; border-color: var(--accent); }}
    .ed-midi-pill {{
      padding: 4px 10px; font-size: 10px; font-family: 'JetBrains Mono', monospace; font-weight: 700;
      background: #0c0e14; color: #38bdf8; border: 1px solid rgba(56,189,248,0.45);
    }}
    .ed-midi-io {{
      display: inline-flex; align-items: center; gap: 5px;
      border: 1px solid rgba(255,255,255,0.22); background: rgba(0,0,0,0.42); padding: 3px 6px;
    }}
    .ed-midi-btn {{
      padding: 4px 9px; font-size: 10px; font-family: 'JetBrains Mono', monospace; font-weight: 800;
      text-transform: uppercase; letter-spacing: 0.06em; cursor: pointer;
      background: #1e293b; color: #38bdf8; border: 1px solid rgba(56,189,248,0.5);
    }}
    .ed-midi-btn:hover {{ background: #38bdf8; color: #000000; }}
    .ed-midi-btn.is-live {{ background: #15803d; color: #ffffff; border-color: #22c55e; }}
    .ed-midi-sel {{
      background: #11131a; color: #ffffff; border: 1px solid rgba(255,255,255,0.22);
      padding: 3px 5px; font-size: 10px; font-family: 'JetBrains Mono', monospace; max-width: 112px;
    }}
    .ed-pivot-bar {{
      display: flex; align-items: center; gap: 26px; border-bottom: 1px solid rgba(255,255,255,0.14);
      padding-bottom: 4px; margin-bottom: 16px; flex-wrap: wrap;
    }}
    .metro-pivot-btn {{
      background: transparent; border: none; border-bottom: 4px solid transparent; padding: 0 0 8px 0;
      font-size: 20px; font-weight: 300; letter-spacing: -0.02em; text-transform: lowercase;
      color: rgba(255,255,255,0.62); cursor: pointer; font-family: inherit;
    }}
    .metro-pivot-btn:hover {{ color: #ffffff; }}
    .metro-pivot-btn.is-active {{ color: #ffffff; border-bottom-color: #ffffff; font-weight: 700; }}
    .ed-columns {{ display: flex; align-items: stretch; gap: 20px; padding-bottom: 18px; overflow-x: auto; }}
    .metro-col-surface {{ padding: 18px 20px; display: flex; flex-direction: column; justify-content: space-between; flex-shrink: 0; }}
    .ed-col-head {{
      display: flex; justify-content: space-between; align-items: baseline; gap: 10px;
      padding-bottom: 8px; margin-bottom: 14px; border-bottom: 1px solid rgba(255,255,255,0.28);
    }}
    .ed-col-title {{ font-size: 23px; font-weight: 300; letter-spacing: -0.02em; text-transform: lowercase; margin: 0; }}
    .ed-col-sub {{ font-size: 10px; font-family: 'JetBrains Mono', monospace; font-weight: 700; text-transform: uppercase; opacity: 0.8; }}
    .ed-col-body {{ display: flex; flex-direction: column; gap: 14px; }}
    .ed-col-foot {{
      margin-top: 16px; padding-top: 10px; border-top: 1px solid rgba(255,255,255,0.22);
      display: flex; justify-content: space-between; font-size: 10.5px; font-family: 'JetBrains Mono', monospace; opacity: 0.85;
    }}
    .ed-param-head {{ display: flex; justify-content: space-between; align-items: center; gap: 8px; font-size: 12px; font-weight: 700; margin-bottom: 4px; }}
    .ed-param-meta {{ display: inline-flex; align-items: center; gap: 6px; }}
    .ed-cc-tag {{
      font-size: 9px; font-family: 'JetBrains Mono', monospace; font-weight: 700; padding: 1px 5px;
      background: rgba(0,0,0,0.34); border: 1px solid rgba(255,255,255,0.25); opacity: 0.88;
    }}
    .ed-param-val {{ font-family: 'JetBrains Mono', monospace; font-size: 13px; font-weight: 900; }}
    .ed-toggle-row {{ display: flex; align-items: center; justify-content: space-between; padding: 9px 11px; }}
    .ed-seg-grid {{ display: grid; gap: 4px; }}
    .ed-seg-btn {{
      padding: 7px 6px; font-size: 11px; font-weight: 700; cursor: pointer; font-family: inherit;
      border: 1px solid currentColor; background: rgba(0,0,0,0.22); color: inherit;
      min-width: 0; overflow: hidden; text-overflow: ellipsis;
    }}
    .ed-seg-btn.is-active {{ border: 2px solid #ffffff; background: #ffffff; color: #000000; font-weight: 900; }}
    .ed-viz-box {{ padding: 10px 12px; color: #ffffff; background: rgba(0,0,0,0.34) !important; }}
    .ed-viz-head {{ display: flex; justify-content: space-between; align-items: center; gap: 8px; font-size: 10.5px; font-family: 'JetBrains Mono', monospace; font-weight: 700; text-transform: uppercase; margin-bottom: 8px; color: rgba(255,255,255,0.92); }}
    .ed-viz-head span:last-child {{ white-space: nowrap; flex-shrink: 0; }}
    .ed-fader-bank {{ display: grid; grid-template-columns: repeat(8, 1fr); gap: 8px; align-items: stretch; }}
    .ed-fader-strip {{
      background: rgba(0,0,0,0.36); border: 1px solid rgba(255,255,255,0.22); padding: 8px 6px;
      display: flex; flex-direction: column; align-items: center; gap: 7px; color: #ffffff;
    }}
    .ed-fader-ch {{ font-size: 10px; font-family: 'JetBrains Mono', monospace; font-weight: 900; letter-spacing: 0.06em; }}
    .ed-fader-btns {{ display: flex; gap: 3px; width: 100%; }}
    .ed-fader-btn {{
      flex: 1; padding: 3px 0; font-size: 9px; font-family: 'JetBrains Mono', monospace; font-weight: 900;
      border: 1px solid rgba(255,255,255,0.3); background: rgba(0,0,0,0.4); color: #ffffff; cursor: pointer;
    }}
    .ed-fader-btn.is-mute {{ background: #dc2626; border-color: #dc2626; }}
    .ed-fader-btn.is-solo {{ background: #eab308; color: #000000; border-color: #eab308; }}
    .ed-vfader-well {{ display: flex; align-items: stretch; justify-content: center; gap: 6px; height: 186px; width: 100%; padding: 4px 0; }}
    .ed-vfader-track {{ width: 10px; height: 100%; background: rgba(0,0,0,0.65); border: 1px solid rgba(255,255,255,0.22); position: relative; cursor: pointer; }}
    .ed-vfader-fill {{ position: absolute; left: 0; right: 0; bottom: 0; background: rgba(255,255,255,0.45); }}
    .ed-vfader-thumb {{ position: absolute; left: -6px; right: -6px; height: 16px; background: #ffffff; border: 2px solid #000000; pointer-events: none; }}
    .ed-vmeter {{ width: 7px; height: 100%; background: rgba(0,0,0,0.65); position: relative; overflow: hidden; }}
    .ed-vmeter-bar {{ position: absolute; left: 0; right: 0; bottom: 0; background: linear-gradient(to top, #22c55e 0%, #22c55e 68%, #eab308 86%, #ef4444 100%); }}
    .ed-fader-db {{ font-size: 10px; font-family: 'JetBrains Mono', monospace; font-weight: 700; opacity: 0.92; }}
    .ed-fader-row {{ display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 8px 10px; }}
    .ed-stomp-row {{ display: flex; align-items: center; justify-content: space-between; padding: 11px 12px; cursor: pointer; }}
    .ed-drawbars {{ display: grid; grid-template-columns: repeat(9, 1fr); gap: 5px; align-items: end; padding-top: 6px; }}
    .ed-drawbar-col {{ display: flex; flex-direction: column; align-items: center; gap: 4px; }}
    .ed-drawbar-track {{ width: 100%; height: 84px; background: rgba(0,0,0,0.42); border: 1px solid rgba(255,255,255,0.2); position: relative; cursor: pointer; }}
    .ed-drawbar-bar {{ position: absolute; left: 2px; right: 2px; top: 0; background: #cfd5de; }}
    .ed-drawbar-tip {{ position: absolute; left: 0; right: 0; height: 12px; border: 1px solid #000000; }}
    .ed-xypad {{ width: 100%; height: 132px; background: rgba(0,0,0,0.44); border: 1px solid rgba(255,255,255,0.28); position: relative; cursor: crosshair; }}
    .ed-seq-grid {{ display: grid; grid-template-columns: repeat(8, 1fr); gap: 4px; }}
    .ed-seq-pad {{ padding: 6px 2px; border: 1px solid currentColor; text-align: center; cursor: pointer; font-size: 10px; font-family: 'JetBrains Mono', monospace; }}
    .ed-tiles-grid {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 14px; }}
    .is-hidden {{ display: none !important; }}
  </style>
</head>
<body class="{mode_class}" id="metro-root" style="
  --page-bg: {page_bg};
  --accent: {accent};
  display: flex; flex-direction: column;
">

  <!-- Multi-Stripe Accent Ribbon -->
  <div class="ed-ribbon" id="metro-stripe-ribbon">
    {stripes_html}
  </div>

  <!-- Top Command Bar -->
  <header class="ed-topbar">
    <div class="ed-topbar-left">
      <div style="display:flex;align-items:center;gap:8px;">
        <span id="metro-header-badge" class="ed-badge" style="background-color: {accent}">{badge}</span>
        <span class="ed-brand">OMNIPATCH EDITOR</span>
      </div>

      <!-- Metro Theme Dropdown (all 61 hardware palettes) -->
      <div class="metro-dd-wrap" id="metro-theme-dropdown">
        <button id="metro-theme-trigger" type="button" onclick="toggleThemeMenu()" class="metro-dd-trigger">
          <span id="metro-theme-swatches">{active_swatches_html}</span>
          <span class="metro-dd-label-col">
            <span class="metro-dd-micro">THEME</span>
            <span id="metro-theme-active-name" class="metro-dd-active-name">{theme_name}</span>
          </span>
          <span id="metro-theme-caret" class="metro-dd-caret">▼</span>
        </button>

        <div id="metro-theme-menu" class="metro-dd-menu is-hidden">
          <div class="metro-dd-head">
            <span class="metro-dd-title">HARDWARE THEMES</span>
            <span id="metro-theme-count" class="metro-dd-count">61 PALETTES</span>
          </div>
          <input
            id="metro-theme-search"
            type="text"
            placeholder="Search themes (Juno, DM2000, Strymon, d8b)..."
            oninput="renderThemeList()"
            class="metro-dd-search"
          />
          <div class="metro-dd-tabs" id="metro-theme-tabs">
            <button type="button" data-group="ALL" onclick="setThemeGroup('ALL')" class="metro-dd-tab is-active">ALL</button>
            <button type="button" data-group="SYNTHS" onclick="setThemeGroup('SYNTHS')" class="metro-dd-tab">SYNTHS</button>
            <button type="button" data-group="PEDALS / FX" onclick="setThemeGroup('PEDALS / FX')" class="metro-dd-tab">PEDALS / FX</button>
            <button type="button" data-group="MIXERS" onclick="setThemeGroup('MIXERS')" class="metro-dd-tab">MIXERS</button>
          </div>
          <div id="metro-theme-list" class="metro-dd-list"></div>
        </div>
      </div>

      <!-- Live Bidirectional Web MIDI I/O Strip -->
      <div class="ed-midi-io" id="ed-midi-io">
        <button type="button" id="ed-midi-connect" class="ed-midi-btn" onclick="connectWebMidi()">MIDI CONNECT</button>
        <select id="ed-midi-out" class="ed-midi-sel" aria-label="MIDI Output" onchange="selectWebMidiOut(this.value)">
          <option value="">OUT: Offline Sim</option>
        </select>
        <select id="ed-midi-in" class="ed-midi-sel" aria-label="MIDI Input" onchange="selectWebMidiIn(this.value)">
          <option value="">IN: None</option>
        </select>
        <select id="ed-midi-ch" class="ed-midi-sel" aria-label="MIDI Channel" style="max-width:68px;" onchange="midiChannel = parseInt(this.value, 10) || 0">
          <option value="0">CH 01</option><option value="1">CH 02</option><option value="2">CH 03</option><option value="3">CH 04</option>
          <option value="4">CH 05</option><option value="5">CH 06</option><option value="6">CH 07</option><option value="7">CH 08</option>
          <option value="8">CH 09</option><option value="9">CH 10</option><option value="10">CH 11</option><option value="11">CH 12</option>
          <option value="12">CH 13</option><option value="13">CH 14</option><option value="14">CH 15</option><option value="15">CH 16</option>
        </select>
      </div>
    </div>

    <!-- Mode & View Switchers -->
    <div class="ed-topbar-right">
      <div class="ed-btn-group">
        <button class="ed-btn-mode is-active" onclick="setMode('solid', this)">Solid Color</button>
        <button class="ed-btn-mode" onclick="setMode('light', this)">Surface Light</button>
        <button class="ed-btn-mode" onclick="setMode('dark', this)">Neon Dark</button>
      </div>

      <div class="ed-btn-group">
        <button class="ed-btn-mode is-active" id="tab-hub" onclick="switchView('hub')">Editor Panorama</button>
        <button class="ed-btn-mode" id="tab-tiles" onclick="switchView('tiles')">Start Tiles</button>
      </div>
    </div>
  </header>

  <!-- Main Panoramic Editor Canvas -->
  <main class="ed-main">
    <div id="view-hub">
      <!-- Hardware Identity Hero + Patch & SysEx Strip -->
      <div class="ed-hero">
        <div class="ed-hero-left">
          <div class="ed-hw-frame">{hw_icon_svg}</div>
          <div class="ed-title-block">
            <div class="ed-title-row">
              <h1 class="metro-title-huge" style="margin:0;">{title}</h1>
              <span class="ed-subtitle">{subtitle}</span>
            </div>
            <div class="ed-specs">
              {specs_html}
              <span class="ed-spec-pill" style="border-color:var(--accent);color:var(--accent);">{sysex_banner}</span>
            </div>
          </div>
        </div>

        <div class="ed-patch-dock">
          <div class="ed-patch-bar">
            <select class="ed-bank-select" aria-label="Patch Bank">{banks_options_html}</select>
            <button type="button" class="ed-step-btn" onclick="stepPreset(-1)">◀</button>
            <span class="ed-patch-name" id="ed-active-patch">{active_patch}</span>
            <button type="button" class="ed-step-btn" onclick="stepPreset(1)">▶</button>
          </div>
          <div class="ed-actions">
            <button type="button" class="ed-action-btn" onclick="compareAB(this)">⇄ Compare A/B</button>
            <button type="button" class="ed-action-btn" onclick="initPatch()">↺ Init</button>
            <button type="button" class="ed-action-btn" onclick="randomizePatch()">⚄ Random</button>
            <button type="button" class="ed-action-btn" onclick="sendDump()">⤒ Send Dump</button>
            <button type="button" class="ed-action-btn" onclick="sendIdentify()">🔍 ID</button>
            <button type="button" class="ed-action-btn" onclick="sendPanic()" style="border-color:#ef4444;color:#fca5a5;">■ Panic</button>
            <span class="ed-midi-pill" id="ed-midi-tx">TX READY · {sysex_banner}</span>
          </div>
        </div>
      </div>

      <!-- METRO CAPABILITY PIVOT BAR -->
      <nav class="ed-pivot-bar" id="metro-pivot-bar">
        {pivot_nav_html}
      </nav>

      <!-- Panoramic Columns -->
      <div class="ed-columns" id="metro-columns-container">
        {columns_html}
      </div>
    </div>

    <!-- Start Screen Live Tiles -->
    <div id="view-tiles" class="is-hidden">
      <div class="ed-hero">
        <div class="ed-title-row">
          <h1 class="metro-title-huge" style="margin:0;">start screen</h1>
          <span class="ed-subtitle">interactive live tiles</span>
        </div>
      </div>
      <div class="ed-tiles-grid">
        {tiles_html}
      </div>
    </div>
  </main>

  <script>
    const PRESET_LIST = {presets_json};
    const DX7_ALGS = {dx7_algs_json};
    const PARAM_VALUES = {{}};
    let presetIndex = 0;
    let compareState = 'A';
    let bufferA = null;
    let bufferB = null;
    let midiAccess = null;
    let activeMidiOut = null;
    let activeMidiIn = null;
    let midiChannel = 0;
    const nrpnRx = {{ msb: null, lsb: null }};
    const initialPivot = "{initial_pivot}";

    function toHexBytes(arr) {{
      return Array.from(arr).map(b => (b & 0xFF).toString(16).toUpperCase().padStart(2, '0')).join(' ');
    }}

    function parseBindingAndSend(val, binding) {{
      if (!activeMidiOut || !binding) return null;
      const ch = midiChannel & 0x0F;
      const numVal = Math.max(0, Math.min(127, parseInt(val, 10) || 0));
      const b = String(binding).trim().toUpperCase();
      const ccMatch = b.match(/^CC\s+(\d+)/);
      if (ccMatch) {{
        const cc = parseInt(ccMatch[1], 10) & 0x7F;
        const bytes = [0xB0 | ch, cc, numVal];
        activeMidiOut.send(bytes);
        return bytes;
      }}
      const nrpnMatch = b.match(/^NRPN\s+(\d+)/);
      if (nrpnMatch) {{
        const nrpn = parseInt(nrpnMatch[1], 10);
        const msb = (nrpn >> 7) & 0x7F;
        const lsb = nrpn & 0x7F;
        activeMidiOut.send([0xB0 | ch, 99, msb]);
        activeMidiOut.send([0xB0 | ch, 98, lsb]);
        activeMidiOut.send([0xB0 | ch, 6, numVal]);
        activeMidiOut.send([0xB0 | ch, 38, 0]);
        return [0xB0 | ch, 99, msb, 0xB0 | ch, 98, lsb, 0xB0 | ch, 6, numVal];
      }}
      if (b === 'PC') {{
        const bytes = [0xC0 | ch, numVal];
        activeMidiOut.send(bytes);
        return bytes;
      }}
      return null;
    }}

    function logMidiTx(label, val, binding) {{
      const el = document.getElementById('ed-midi-tx');
      const sent = parseBindingAndSend(val, binding);
      if (!el) return;
      const hexVal = (Math.max(0, Math.min(127, parseInt(val, 10) || 0))).toString(16).toUpperCase().padStart(2, '0');
      const liveTag = sent ? `LIVE [${{toHexBytes(sent)}}]` : (binding ? `TX ${{binding}}` : 'TX');
      el.textContent = `${{liveTag}} · ${{label}} = ${{val}} (0x${{hexVal}})`;
    }}

    async function connectWebMidi() {{
      const btn = document.getElementById('ed-midi-connect');
      const status = document.getElementById('ed-midi-tx');
      if (!navigator.requestMIDIAccess) {{
        if (status) status.textContent = 'WEB MIDI UNAVAILABLE IN THIS BROWSER · OFFLINE SIM ACTIVE';
        return;
      }}
      try {{
        midiAccess = await navigator.requestMIDIAccess({{ sysex: true }});
        populateWebMidiPorts();
        midiAccess.onstatechange = populateWebMidiPorts;
        if (btn) {{ btn.textContent = 'MIDI LIVE'; btn.classList.add('is-live'); }}
        if (status) status.textContent = `WEB MIDI CONNECTED · ${{midiAccess.outputs.size}} OUT / ${{midiAccess.inputs.size}} IN`;
      }} catch (err) {{
        try {{
          midiAccess = await navigator.requestMIDIAccess({{ sysex: false }});
          populateWebMidiPorts();
          if (btn) {{ btn.textContent = 'MIDI CC LIVE'; btn.classList.add('is-live'); }}
          if (status) status.textContent = `WEB MIDI CONNECTED (CC MODE) · ${{midiAccess.outputs.size}} OUT`;
        }} catch (e2) {{
          if (status) status.textContent = 'MIDI PERMISSION DENIED · OFFLINE SIM ACTIVE';
        }}
      }}
    }}

    function populateWebMidiPorts() {{
      if (!midiAccess) return;
      const outSel = document.getElementById('ed-midi-out');
      const inSel = document.getElementById('ed-midi-in');
      if (outSel) {{
        const prev = outSel.value;
        outSel.innerHTML = '<option value="">OUT: Offline Sim</option>';
        midiAccess.outputs.forEach(p => {{
          const opt = document.createElement('option');
          opt.value = p.id; opt.textContent = 'OUT: ' + (p.name || p.id);
          outSel.appendChild(opt);
        }});
        if (prev && midiAccess.outputs.has(prev)) outSel.value = prev;
        else if (midiAccess.outputs.size > 0) {{
          const first = midiAccess.outputs.values().next().value;
          outSel.value = first.id; selectWebMidiOut(first.id);
        }}
      }}
      if (inSel) {{
        const prevIn = inSel.value;
        inSel.innerHTML = '<option value="">IN: None</option>';
        midiAccess.inputs.forEach(p => {{
          const opt = document.createElement('option');
          opt.value = p.id; opt.textContent = 'IN: ' + (p.name || p.id);
          inSel.appendChild(opt);
        }});
        if (prevIn && midiAccess.inputs.has(prevIn)) inSel.value = prevIn;
        else if (midiAccess.inputs.size > 0) {{
          const firstIn = midiAccess.inputs.values().next().value;
          inSel.value = firstIn.id; selectWebMidiIn(firstIn.id);
        }}
      }}
    }}

    function selectWebMidiOut(id) {{
      activeMidiOut = (midiAccess && id) ? (midiAccess.outputs.get(id) || null) : null;
    }}

    function selectWebMidiIn(id) {{
      if (activeMidiIn) activeMidiIn.onmidimessage = null;
      activeMidiIn = (midiAccess && id) ? (midiAccess.inputs.get(id) || null) : null;
      if (activeMidiIn) activeMidiIn.onmidimessage = onIncomingWebMidi;
    }}

    function applyIncomingBindingValue(bindingKey, midiVal) {{
      let matched = false;
      document.querySelectorAll('[data-slider-binding]').forEach(bar => {{
        if ((bar.getAttribute('data-slider-binding') || '').toUpperCase() === bindingKey) {{
          const id = bar.getAttribute('data-slider-id');
          const min = Number(bar.getAttribute('data-slider-min'));
          const max = Number(bar.getAttribute('data-slider-max'));
          const unit = bar.getAttribute('data-slider-unit') || '';
          const scaled = (min >= 0 && max <= 127)
            ? Math.max(min, Math.min(max, midiVal))
            : Math.round(min + (midiVal / 127) * (max - min));
          updateSliderVisual(id, min, max, scaled, unit);
          matched = true;
        }}
      }});
      if (matched) refreshVisualizers();
      return matched;
    }}

    function onIncomingWebMidi(ev) {{
      const d = ev.data;
      if (!d || !d.length) return;
      const statusEl = document.getElementById('ed-midi-tx');
      if (d[0] === 0xF0) {{
        if (statusEl) statusEl.textContent = `RX SYSEX (${{d.length}}B) · ${{toHexBytes(d.slice(0, 12))}}`;
        return;
      }}
      const st = d[0] & 0xF0;
      const ch = d[0] & 0x0F;
      if (st === 0xB0 && d.length >= 3 && ch === midiChannel) {{
        const cc = d[1] & 0x7F;
        const val = d[2] & 0x7F;
        if (cc === 99) {{ nrpnRx.msb = val; return; }}
        if (cc === 98) {{ nrpnRx.lsb = val; return; }}
        if (cc === 6 && nrpnRx.msb !== null && nrpnRx.lsb !== null) {{
          const nrpn = (nrpnRx.msb << 7) | nrpnRx.lsb;
          applyIncomingBindingValue(`NRPN ${{nrpn}}`, val);
          if (statusEl) statusEl.textContent = `RX NRPN ${{nrpn}} = ${{val}} [${{toHexBytes(d)}}]`;
          return;
        }}
        applyIncomingBindingValue(`CC ${{cc}}`, val);
        if (statusEl) statusEl.textContent = `RX CC ${{cc}} = ${{val}} [${{toHexBytes(d)}}]`;
      }}
    }}

    function sendIdentify() {{
      const req = [0xF0, 0x7E, 0x7F, 0x06, 0x01, 0xF7];
      if (activeMidiOut) activeMidiOut.send(req);
      const el = document.getElementById('ed-midi-tx');
      if (el) el.textContent = activeMidiOut ? 'LIVE SYSEX · DEVICE INQUIRY [F0 7E 7F 06 01 F7]' : 'TX SIM · DEVICE INQUIRY [F0 7E 7F 06 01 F7]';
    }}

    function sendPanic() {{
      const ch = midiChannel & 0x0F;
      if (activeMidiOut) {{
        activeMidiOut.send([0xB0 | ch, 123, 0]);
        activeMidiOut.send([0xB0 | ch, 120, 0]);
      }}
      const el = document.getElementById('ed-midi-tx');
      if (el) el.textContent = `PANIC · ALL NOTES OFF (CC 123 / 120) CH ${{ch + 1}}`;
    }}

    function stepPreset(delta) {{
      if (!PRESET_LIST.length) return;
      presetIndex = (presetIndex + delta + PRESET_LIST.length) % PRESET_LIST.length;
      const el = document.getElementById('ed-active-patch');
      if (el) el.textContent = PRESET_LIST[presetIndex];
      logMidiTx('PROGRAM', presetIndex, 'PC');
    }}

    function capturePatchState() {{
      const snap = {{ sliders: {{}}, toggles: {{}}, segments: {{}} }};
      document.querySelectorAll('[data-slider-id]').forEach(bar => {{
        const id = bar.getAttribute('data-slider-id');
        snap.sliders[id] = PARAM_VALUES[id] ?? Number(bar.getAttribute('data-slider-default'));
      }});
      document.querySelectorAll('.metro-toggle-box[data-toggle-id]').forEach(box => {{
        snap.toggles[box.getAttribute('data-toggle-id')] = box.classList.contains('is-on');
      }});
      document.querySelectorAll('.ed-seg-grid[data-seg-id]').forEach(grid => {{
        const btns = Array.from(grid.querySelectorAll('button'));
        snap.segments[grid.getAttribute('data-seg-id')] = Math.max(0, btns.findIndex(b => b.classList.contains('is-active')));
      }});
      return snap;
    }}

    function applyPatchState(snap) {{
      if (!snap) return;
      document.querySelectorAll('[data-slider-id]').forEach(bar => {{
        const id = bar.getAttribute('data-slider-id');
        if (id in snap.sliders) {{
          updateSliderVisual(
            id,
            Number(bar.getAttribute('data-slider-min')),
            Number(bar.getAttribute('data-slider-max')),
            snap.sliders[id],
            bar.getAttribute('data-slider-unit') || ''
          );
        }}
      }});
      document.querySelectorAll('.metro-toggle-box[data-toggle-id]').forEach(box => {{
        const id = box.getAttribute('data-toggle-id');
        if (id in snap.toggles) box.classList.toggle('is-on', !!snap.toggles[id]);
      }});
      document.querySelectorAll('.ed-seg-grid[data-seg-id]').forEach(grid => {{
        const id = grid.getAttribute('data-seg-id');
        if (id in snap.segments) {{
          const btns = Array.from(grid.querySelectorAll('button'));
          btns.forEach((b, i) => b.classList.toggle('is-active', i === snap.segments[id]));
        }}
      }});
      refreshVisualizers();
    }}

    function compareAB(btn) {{
      if (compareState === 'A') {{
        bufferA = capturePatchState();
        if (!bufferB) bufferB = capturePatchState();
        compareState = 'B';
        applyPatchState(bufferB);
      }} else {{
        bufferB = capturePatchState();
        compareState = 'A';
        applyPatchState(bufferA);
      }}
      btn.classList.toggle('is-active', compareState === 'B');
      btn.textContent = compareState === 'A' ? '⇄ Compare A/B' : '⇄ Buffer B (Live)';
      logMidiTx('COMPARE BUFFER', compareState === 'A' ? 0 : 1, 'BUF ' + compareState);
    }}

    function initPatch() {{
      document.querySelectorAll('[data-slider-default]').forEach(bar => {{
        const id = bar.getAttribute('data-slider-id');
        const min = Number(bar.getAttribute('data-slider-min'));
        const max = Number(bar.getAttribute('data-slider-max'));
        const def = Number(bar.getAttribute('data-slider-default'));
        updateSliderVisual(id, min, max, def, bar.getAttribute('data-slider-unit') || '');
      }});
      refreshVisualizers();
      logMidiTx('INIT PATCH', 0, 'SYSEX');
    }}

    function randomizePatch() {{
      document.querySelectorAll('[data-slider-default]').forEach(bar => {{
        const id = bar.getAttribute('data-slider-id');
        if (id.includes('master') || id === 'level' || id === 'vca_level') return;
        const min = Number(bar.getAttribute('data-slider-min'));
        const max = Number(bar.getAttribute('data-slider-max'));
        const rnd = Math.round(min + Math.random() * (max - min));
        updateSliderVisual(id, min, max, rnd, bar.getAttribute('data-slider-unit') || '');
      }});
      refreshVisualizers();
      logMidiTx('RANDOMIZE PATCH', 127, 'GEN');
    }}

    function sendDump() {{
      let count = 0;
      document.querySelectorAll('[data-slider-binding]').forEach(bar => {{
        const binding = bar.getAttribute('data-slider-binding') || '';
        if (!binding) return;
        const id = bar.getAttribute('data-slider-id');
        const min = Number(bar.getAttribute('data-slider-min'));
        const max = Number(bar.getAttribute('data-slider-max'));
        const raw = (id in PARAM_VALUES) ? PARAM_VALUES[id] : Number(bar.getAttribute('data-slider-default'));
        const v7 = (min >= 0 && max <= 127) ? raw : Math.round(((raw - min) / Math.max(1, max - min)) * 127);
        if (parseBindingAndSend(v7, binding)) count++;
      }});
      const el = document.getElementById('ed-midi-tx');
      if (el) {{
        el.textContent = activeMidiOut
          ? `LIVE PATCH DUMP TX · ${{count}} PARAMS SENT (CH ${{midiChannel + 1}})`
          : `BULK DUMP SIM · {sysex_banner} (CONNECT MIDI FOR LIVE TX)`;
      }}
    }}

    function getParamNorm(id, fallback) {{
      const bar = document.querySelector(`[data-slider-id="${{id}}"]`);
      if (!bar) return fallback;
      const min = Number(bar.getAttribute('data-slider-min'));
      const max = Number(bar.getAttribute('data-slider-max'));
      const val = (id in PARAM_VALUES) ? PARAM_VALUES[id] : Number(bar.getAttribute('data-slider-default'));
      return max > min ? Math.max(0, Math.min(1, (val - min) / (max - min))) : fallback;
    }}

    function getParamRaw(id, fallback) {{
      if (id in PARAM_VALUES) return PARAM_VALUES[id];
      const bar = document.querySelector(`[data-slider-id="${{id}}"]`);
      return bar ? Number(bar.getAttribute('data-slider-default')) : fallback;
    }}

    function renderFmSvg(svgEl, algId, fbVal, headerEl) {{
      if (!svgEl || !DX7_ALGS.length) return;
      const spec = DX7_ALGS[Math.max(0, Math.min(31, (parseInt(algId, 10) || 1) - 1))];
      if (headerEl) headerEl.textContent = `6-OP · ALG ${{String(spec.id).padStart(2,'0')}} · FB ${{fbVal}}`;
      const maxCol = Math.max(3, ...spec.coords.map(c => c[0]));
      const pos = (op) => {{
        const [c, r] = spec.coords[op - 1];
        return [28 + (c / maxCol) * 204, 18 + (r / 3) * 58];
      }};
      const out = [];
      out.push(`<text x="8" y="11" fill="rgba(255,255,255,0.68)" font-size="8.5" font-family="monospace">${{spec.name.toUpperCase()}}</text>`);
      for (const [src, dst] of spec.edges) {{
        const [x1, y1] = pos(src);
        const [x2, y2] = pos(dst);
        out.push(`<line x1="${{x1}}" y1="${{y1 + 8}}" x2="${{x2}}" y2="${{y2 - 8}}" stroke="#ffffff" stroke-width="1.6" />`);
      }}
      const [fx, fy] = pos(spec.feedback_op);
      out.push(`<polyline points="${{fx + 16}},${{fy}} ${{fx + 25}},${{fy}} ${{fx + 25}},${{fy - 13}} ${{fx}},${{fy - 13}} ${{fx}},${{fy - 8}}" fill="none" stroke="#f59e0b" stroke-width="1.6" />`);
      out.push(`<line x1="16" y1="90" x2="244" y2="90" stroke="#38bdf8" stroke-width="2" />`);
      for (let op = 1; op <= 6; op++) {{
        const [x, y] = pos(op);
        const isCar = spec.carriers.includes(op);
        const isFb = op === spec.feedback_op;
        if (isCar) out.push(`<line x1="${{x}}" y1="${{y + 8}}" x2="${{x}}" y2="90" stroke="#38bdf8" stroke-width="1.5" />`);
        const fill = isCar ? '#ffffff' : '#1e293b';
        const fg = isCar ? '#000000' : '#f8fafc';
        const stroke = isFb ? '#f59e0b' : (isCar ? '#ffffff' : '#94a3b8');
        out.push(`<rect x="${{x - 16}}" y="${{y - 8}}" width="32" height="16" fill="${{fill}}" stroke="${{stroke}}" stroke-width="1.4" />`);
        out.push(`<text x="${{x}}" y="${{y + 3.5}}" text-anchor="middle" fill="${{fg}}" font-size="9.5" font-family="monospace" font-weight="800">OP${{op}}</text>`);
      }}
      svgEl.innerHTML = out.join('');
    }}

    function refreshVisualizers() {{
      // 1. Live ADSR Envelopes
      document.querySelectorAll('[data-viz-type="envelope"]').forEach(el => {{
        const a = getParamNorm(el.getAttribute('data-env-att'), 0.12);
        const d = getParamNorm(el.getAttribute('data-env-dec'), 0.45);
        const s = getParamNorm(el.getAttribute('data-env-sus'), 0.72);
        const r = getParamNorm(el.getAttribute('data-env-rel'), 0.35);
        const x1 = 10 + Math.round(a * 64);
        const x2 = x1 + 14 + Math.round(d * 62);
        const sy = 68 - Math.round(s * 54);
        const x3 = Math.min(208, x2 + 44);
        const x4 = Math.min(252, x3 + 12 + Math.round(r * 44));
        const pts = `10,68 ${{x1}},12 ${{x2}},${{sy}} ${{x3}},${{sy}} ${{x4}},68`;
        const poly = el.querySelector('.env-poly');
        const line = el.querySelector('.env-line');
        const n1 = el.querySelector('.env-n1');
        const n2 = el.querySelector('.env-n2');
        const n3 = el.querySelector('.env-n3');
        if (poly) poly.setAttribute('points', pts);
        if (line) line.setAttribute('points', pts);
        if (n1) {{ n1.setAttribute('x', x1 - 3); n1.setAttribute('y', 9); }}
        if (n2) {{ n2.setAttribute('x', x2 - 3); n2.setAttribute('y', sy - 3); }}
        if (n3) {{ n3.setAttribute('x', x3 - 3); n3.setAttribute('y', sy - 3); }}
      }});

      // 2. Live Filter Frequency Response Curves
      document.querySelectorAll('[data-viz-type="filter"]').forEach(el => {{
        const cut = getParamNorm(el.getAttribute('data-flt-cut'), 0.65);
        const res = getParamNorm(el.getAttribute('data-flt-res'), 0.30);
        const cx = Math.round(32 + cut * 184);
        const py = Math.round(36 - res * 26);
        const knee = Math.max(12, cx - 22);
        const drop = Math.min(250, cx + 34);
        const strokeD = `M8,38 L${{knee}},38 Q${{cx - 8}},38 ${{cx}},${{py}} Q${{cx + 10}},38 ${{drop}},69 L252,70`;
        const fillD = strokeD + ` L252,76 L8,76 Z`;
        const fp = el.querySelector('.flt-fill');
        const sp = el.querySelector('.flt-stroke');
        const pk = el.querySelector('.flt-peak');
        if (fp) fp.setAttribute('d', fillD);
        if (sp) sp.setAttribute('d', strokeD);
        if (pk) {{ pk.setAttribute('x', cx - 3); pk.setAttribute('y', py - 3); }}
      }});

      // 3. Live 4-Band Parametric EQ Curves
      document.querySelectorAll('[data-viz-type="eq"]').forEach(el => {{
        const yFor = (id) => Math.round(64 - getParamNorm(id, 0.5) * 52);
        const y1 = yFor(el.getAttribute('data-eq-l'));
        const y2 = yFor(el.getAttribute('data-eq-lm'));
        const y3 = yFor(el.getAttribute('data-eq-hm'));
        const y4 = yFor(el.getAttribute('data-eq-h'));
        const line = el.querySelector('.eq-line');
        if (line) line.setAttribute('points', `8,38 48,${{y1}} 106,${{y2}} 168,${{y3}} 224,${{y4}} 252,38`);
      }});

      // 4. Live 32-Algorithm FM Routing Diagrams
      document.querySelectorAll('[data-viz-type="fm"]').forEach(el => {{
        const alg = getParamRaw(el.getAttribute('data-fm-alg'), 1);
        const fb = getParamRaw(el.getAttribute('data-fm-fb'), 0);
        renderFmSvg(el.querySelector('svg'), alg, fb, el.querySelector('.fm-badge'));
      }});
    }}

    function setMode(mode, btn) {{
      const r = document.getElementById('metro-root');
      r.className = r.className.replace(/mode-(solid|light|dark)/g, '').trim();
      r.classList.add('mode-' + mode);
      if (btn && btn.parentElement) {{
        btn.parentElement.querySelectorAll('button').forEach(b => b.classList.remove('is-active'));
        btn.classList.add('is-active');
      }}
    }}

    function switchView(view) {{
      const hub = document.getElementById('view-hub');
      const tiles = document.getElementById('view-tiles');
      const th = document.getElementById('tab-hub');
      const tt = document.getElementById('tab-tiles');
      if (view === 'hub') {{
        hub.classList.remove('is-hidden');
        tiles.classList.add('is-hidden');
        th.classList.add('is-active');
        tt.classList.remove('is-active');
      }} else {{
        hub.classList.add('is-hidden');
        tiles.classList.remove('is-hidden');
        tt.classList.add('is-active');
        th.classList.remove('is-active');
      }}
    }}

    function selectPivot(pivotId, btnEl) {{
      document.querySelectorAll('#metro-pivot-bar button').forEach(b => b.classList.remove('is-active'));
      if (btnEl) btnEl.classList.add('is-active');
      document.querySelectorAll('.metro-col-surface').forEach(col => {{
        const colPivot = col.getAttribute('data-pivot');
        if (!colPivot || colPivot === pivotId || pivotId === 'all') {{
          col.style.display = 'flex';
        }} else {{
          col.style.display = 'none';
        }}
      }});
    }}

    // Initialize default parameter map, active pivot, and live curves on load
    window.addEventListener('DOMContentLoaded', () => {{
      document.querySelectorAll('[data-slider-id]').forEach(bar => {{
        PARAM_VALUES[bar.getAttribute('data-slider-id')] = Number(bar.getAttribute('data-slider-default'));
      }});
      const firstBtn = document.querySelector('#metro-pivot-bar button[data-pivot-btn="' + initialPivot + '"]');
      if (firstBtn) selectPivot(initialPivot, firstBtn);
      refreshVisualizers();
    }});

    function toggleSwitch(el, label, binding) {{
      el.classList.toggle('is-on');
      const isOn = el.classList.contains('is-on');
      logMidiTx(label || 'TOGGLE', isOn ? 127 : 0, binding || '');
    }}

    function updateSliderVisual(id, min, max, val, unit) {{
      PARAM_VALUES[id] = val;
      const pct = max > min ? Math.max(0, Math.min(1, (val - min) / (max - min))) : 0.5;
      const fill = document.getElementById('fill-' + id);
      const thumb = document.getElementById('thumb-' + id);
      const label = document.getElementById('val-' + id);
      if (fill) fill.style.width = (pct * 100) + '%';
      if (thumb) thumb.style.left = 'calc(' + (pct * 100) + '% - ' + (pct * 12).toFixed(2) + 'px)';
      if (label) label.innerText = val + (unit || '');
    }}

    function applySliderPointer(barEl, clientX) {{
      const id = barEl.getAttribute('data-slider-id');
      const min = Number(barEl.getAttribute('data-slider-min'));
      const max = Number(barEl.getAttribute('data-slider-max'));
      const unit = barEl.getAttribute('data-slider-unit') || '';
      const binding = barEl.getAttribute('data-slider-binding') || '';
      const rect = barEl.getBoundingClientRect();
      const pct = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
      const val = Math.round(min + pct * (max - min));
      updateSliderVisual(id, min, max, val, unit);
      refreshVisualizers();
      logMidiTx(id.toUpperCase(), val, binding);
    }}

    function startSliderDrag(e, barEl) {{
      e.preventDefault();
      applySliderPointer(barEl, e.clientX);
      const onMove = (ev) => applySliderPointer(barEl, ev.clientX);
      const onUp = () => {{
        window.removeEventListener('pointermove', onMove);
        window.removeEventListener('pointerup', onUp);
      }};
      window.addEventListener('pointermove', onMove);
      window.addEventListener('pointerup', onUp);
    }}

    function selectSegment(groupEl, btnEl, label, binding) {{
      groupEl.querySelectorAll('button').forEach(b => b.classList.remove('is-active'));
      btnEl.classList.add('is-active');
      logMidiTx(label || 'OPTION', btnEl.textContent.trim(), binding || '');
    }}

    function applyDrawbarPointer(trackEl, barId, clientY) {{
      const rect = trackEl.getBoundingClientRect();
      const pct = Math.max(0, Math.min(1, (clientY - rect.top) / rect.height));
      const level = Math.round(pct * 8);
      const hPct = Math.round((level / 8) * 84);
      const bar = trackEl.querySelector('.ed-drawbar-bar');
      const tip = trackEl.querySelector('.ed-drawbar-tip');
      const num = document.getElementById('dbval-' + barId);
      if (bar) bar.style.height = hPct + '%';
      if (tip) tip.style.top = hPct + '%';
      if (num) num.textContent = level;
      logMidiTx(barId.toUpperCase(), level, 'DRAWBAR');
    }}

    function startDrawbarDrag(e, trackEl, barId) {{
      e.preventDefault();
      applyDrawbarPointer(trackEl, barId, e.clientY);
      const onMove = (ev) => applyDrawbarPointer(trackEl, barId, ev.clientY);
      const onUp = () => {{ window.removeEventListener('pointermove', onMove); window.removeEventListener('pointerup', onUp); }};
      window.addEventListener('pointermove', onMove);
      window.addEventListener('pointerup', onUp);
    }}

    function applyVertFaderPointer(trackEl, id, min, max, binding, clientY) {{
      const rect = trackEl.getBoundingClientRect();
      const pct = Math.max(0, Math.min(1, 1 - (clientY - rect.top) / rect.height));
      const val = Math.round(min + pct * (max - min));
      const fill = document.getElementById('vfill-' + id);
      const thumb = document.getElementById('vthumb-' + id);
      const label = document.getElementById('vval-' + id);
      if (fill) fill.style.height = (pct * 100) + '%';
      if (thumb) thumb.style.bottom = 'calc(' + (pct * 100) + '% - ' + (pct * 16).toFixed(2) + 'px)';
      if (label) label.innerText = val + ' dB';
      logMidiTx(id.toUpperCase(), val, binding || 'FADER');
    }}

    function startVertFaderDrag(e, trackEl, id, min, max, binding) {{
      e.preventDefault();
      applyVertFaderPointer(trackEl, id, min, max, binding, e.clientY);
      const onMove = (ev) => applyVertFaderPointer(trackEl, id, min, max, binding, ev.clientY);
      const onUp = () => {{ window.removeEventListener('pointermove', onMove); window.removeEventListener('pointerup', onUp); }};
      window.addEventListener('pointermove', onMove);
      window.addEventListener('pointerup', onUp);
    }}

    function toggleFaderBtn(btn, cls, label) {{
      btn.classList.toggle(cls);
      logMidiTx(label, btn.classList.contains(cls) ? 127 : 0, cls.toUpperCase());
    }}

    function applyXyPointer(padEl, padId, clientX, clientY) {{
      const rect = padEl.getBoundingClientRect();
      const px = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
      const py = Math.max(0, Math.min(1, (clientY - rect.top) / rect.height));
      const vx = Math.round(px * 127);
      const vy = Math.round((1 - py) * 127);
      const dot = document.getElementById('xydot-' + padId);
      const out = document.getElementById('xyval-' + padId);
      if (dot) {{ dot.style.left = (px * 100) + '%'; dot.style.top = (py * 100) + '%'; }}
      if (out) out.textContent = `X:${{vx}} · Y:${{vy}}`;
      logMidiTx('XY MORPH', vx, `X:${{vx}} Y:${{vy}}`);
    }}

    function startXyDrag(e, padEl, padId) {{
      e.preventDefault();
      applyXyPointer(padEl, padId, e.clientX, e.clientY);
      const onMove = (ev) => applyXyPointer(padEl, padId, ev.clientX, ev.clientY);
      const onUp = () => {{ window.removeEventListener('pointermove', onMove); window.removeEventListener('pointerup', onUp); }};
      window.addEventListener('pointermove', onMove);
      window.addEventListener('pointerup', onUp);
    }}

    // Metro Theme Dropdown (61 built-in hardware palettes)
    const METRO_THEME_GROUPS = {grouped_themes_json};
    let activeThemeId = "{theme_id}";
    let activeThemeGroup = "ALL";

    function toggleThemeMenu() {{
      const menu = document.getElementById('metro-theme-menu');
      const caret = document.getElementById('metro-theme-caret');
      const isHidden = menu.classList.contains('is-hidden');
      if (isHidden) {{
        menu.classList.remove('is-hidden');
        caret.textContent = '▲';
        renderThemeList();
        const input = document.getElementById('metro-theme-search');
        if (input) input.focus();
      }} else {{
        menu.classList.add('is-hidden');
        caret.textContent = '▼';
      }}
    }}

    function setThemeGroup(group) {{
      activeThemeGroup = group;
      document.querySelectorAll('#metro-theme-tabs button').forEach(b => {{
        if (b.getAttribute('data-group') === group) {{
          b.className = 'metro-dd-tab is-active';
        }} else {{
          b.className = 'metro-dd-tab';
        }}
      }});
      renderThemeList();
    }}

    function applyMetroTheme(theme) {{
      activeThemeId = theme.id;
      const root = document.getElementById('metro-root');
      root.style.setProperty('--page-bg', theme.page_bg);
      root.style.setProperty('--accent', theme.accent);

      const badge = document.getElementById('metro-header-badge');
      if (badge) badge.style.backgroundColor = theme.accent;

      const ribbon = document.getElementById('metro-stripe-ribbon');
      if (ribbon && theme.stripes) {{
        ribbon.innerHTML = theme.stripes.map(c => `<span style="background-color:${{c}};flex:1;"></span>`).join('');
      }}

      const swatches = document.getElementById('metro-theme-swatches');
      if (swatches) {{
        swatches.innerHTML = `<span class="metro-dd-swatches">${{theme.cols.slice(0,4).map(c => `<span style="background:${{c[0]}}"></span>`).join('')}}</span>`;
      }}

      const nameEl = document.getElementById('metro-theme-active-name');
      if (nameEl) nameEl.textContent = theme.name;

      document.querySelectorAll('.metro-col-surface').forEach((col, i) => {{
        const pair = theme.cols[i % theme.cols.length];
        col.style.setProperty('--col-bg', pair[0]);
        col.style.setProperty('--col-text', pair[1]);
      }});

      const menu = document.getElementById('metro-theme-menu');
      const caret = document.getElementById('metro-theme-caret');
      if (menu) menu.classList.add('is-hidden');
      if (caret) caret.textContent = '▼';
    }}

    function renderThemeList() {{
      const listEl = document.getElementById('metro-theme-list');
      const countEl = document.getElementById('metro-theme-count');
      const q = (document.getElementById('metro-theme-search')?.value || '').trim().toLowerCase();
      let total = 0;
      let shown = 0;
      const html = [];

      for (const grp of METRO_THEME_GROUPS) {{
        total += grp.themes.length;
        if (activeThemeGroup !== 'ALL' && grp.group !== activeThemeGroup) continue;
        const matches = grp.themes.filter(t =>
          !q || t.name.toLowerCase().includes(q) || t.badge.toLowerCase().includes(q) || t.id.toLowerCase().includes(q)
        );
        if (!matches.length) continue;
        shown += matches.length;
        html.push(`<div class="metro-dd-group"><span>${{grp.label}}</span><span style="opacity:0.55">(${{matches.length}})</span></div>`);
        for (const t of matches) {{
          const isActive = t.id === activeThemeId;
          const rowCls = isActive ? 'metro-dd-row is-active' : 'metro-dd-row';
          const sw = t.cols.slice(0,4).map(c => `<span style="background:${{c[0]}}"></span>`).join('');
          html.push(`<button type="button" data-theme-id="${{t.id}}" class="${{rowCls}}" style="border-left-color:${{t.cols[0][0]}}"><span class="metro-dd-swatches">${{sw}}</span><span class="metro-dd-row-name">${{t.name}}</span><span class="metro-dd-row-badge">${{isActive ? 'ACTIVE' : t.badge}}</span></button>`);
        }}
      }}

      if (!html.length) {{
        html.push('<div style="padding:20px 0;text-align:center;font-size:12px;opacity:0.55">No matching hardware themes</div>');
      }}

      listEl.innerHTML = html.join('');
      if (countEl) countEl.textContent = shown === total ? `${{total}} PALETTES` : `${{shown}} / ${{total}}`;

      listEl.querySelectorAll('button[data-theme-id]').forEach(btn => {{
        btn.addEventListener('click', () => {{
          const id = btn.getAttribute('data-theme-id');
          for (const grp of METRO_THEME_GROUPS) {{
            const found = grp.themes.find(t => t.id === id);
            if (found) {{
              applyMetroTheme(found);
              break;
            }}
          }}
        }});
      }});
    }}

    document.addEventListener('click', (e) => {{
      const dd = document.getElementById('metro-theme-dropdown');
      const menu = document.getElementById('metro-theme-menu');
      const caret = document.getElementById('metro-theme-caret');
      if (dd && menu && !menu.classList.contains('is-hidden') && !dd.contains(e.target)) {{
        menu.classList.add('is-hidden');
        if (caret) caret.textContent = '▼';
      }}
    }});
  </script>
</body>
</html>"##,
            title = hub.title,
            subtitle = hub.subtitle,
            badge = hub.manufacturer_badge,
            active_patch = hub.active_patch_name,
            mode_class = mode_class,
            page_bg = theme.palette.page_bg,
            accent = theme.palette.accent_primary,
            theme_id = theme.id,
            theme_name = theme.name,
            active_swatches_html = active_swatches_html,
            grouped_themes_json = grouped_themes_json,
            stripes_html = stripes_html,
            pivot_nav_html = pivot_nav_html,
            columns_html = columns_html,
            tiles_html = tiles_html,
            hw_icon_svg = hw_icon_svg,
            specs_html = specs_html,
            banks_options_html = banks_options_html,
            presets_json = presets_json,
            dx7_algs_json = dx7_algs_json,
            sysex_banner = sysex_banner,
            initial_pivot = initial_pivot,
        )
    }

    fn render_column(col: &MetroColumn, _col_num: usize) -> String {
        let mut params_html = String::new();
        let all_faders = !col.parameters.is_empty()
            && col
                .parameters
                .iter()
                .all(|p| matches!(p.widget, WidgetType::FaderStrip { .. }));

        if all_faders {
            params_html.push_str(r#"<div class="ed-fader-bank">"#);
            for param in &col.parameters {
                params_html.push_str(&Self::render_parameter(param));
            }
            params_html.push_str("</div>");
        } else {
            for param in &col.parameters {
                params_html.push_str(&Self::render_parameter(param));
            }
        }

        let footer_html = if col.footer_labels.len() >= 2 {
            format!(
                r#"<div class="ed-col-foot"><span>{}</span><span>{}</span></div>"#,
                col.footer_labels[0], col.footer_labels[1]
            )
        } else {
            String::new()
        };

        let pivot_id = col.pivot_class.map(|p| p.id_str()).unwrap_or("voice");

        format!(
            r#"
            <div class="metro-col-surface" data-pivot="{pivot_id}" style="--col-bg: {color}; --col-text: {text_color}; width: {width}px;">
              <div>
                <div class="ed-col-head">
                  <h2 class="ed-col-title">{title}</h2>
                  <span class="ed-col-sub">{sub}</span>
                </div>
                <div class="ed-col-body">
                  {params_html}
                </div>
              </div>
              {footer_html}
            </div>
            "#,
            pivot_id = pivot_id,
            color = col.color,
            text_color = col.text_color,
            width = col.width_px,
            title = col.title,
            sub = col.subtitle.as_deref().unwrap_or(""),
            params_html = params_html,
            footer_html = footer_html,
        )
    }

    fn render_parameter(param: &ParameterDef) -> String {
        let midi_badge_str = param.midi_badge().unwrap_or_default();
        let midi_badge_html = if midi_badge_str.is_empty() {
            String::new()
        } else {
            format!(r#"<span class="ed-cc-tag">{midi_badge_str}</span>"#)
        };

        match &param.widget {
            WidgetType::Slider { min, max, unit, .. } => {
                let default_val = param.default_value.as_i64().unwrap_or(*min);
                let pct_f = if *max > *min {
                    (((default_val - *min) as f64 / (*max - *min) as f64) * 100.0).clamp(0.0, 100.0)
                } else {
                    50.0
                };
                let pct = pct_f.round() as i64;
                let thumb_off = (pct_f / 100.0) * 12.0;
                let unit_str = unit.as_deref().unwrap_or("");

                format!(
                    r#"
                    <div>
                      <div class="ed-param-head">
                        <span>{name}</span>
                        <span class="ed-param-meta">{midi_badge_html}<span class="ed-param-val" id="val-{id}">{val}{unit}</span></span>
                      </div>
                      <div class="metro-slider-bar" data-slider-id="{id}" data-slider-min="{min}" data-slider-max="{max}" data-slider-default="{val}" data-slider-unit="{unit}" data-slider-binding="{midi_badge_str}" onpointerdown="startSliderDrag(event, this)">
                        <div class="metro-slider-fill" id="fill-{id}" style="width: {pct}%;"></div>
                        <div class="metro-slider-thumb" id="thumb-{id}" style="left: calc({pct}% - {thumb_off:.2}px);"></div>
                      </div>
                    </div>
                    "#,
                    name = param.name,
                    id = param.id,
                    val = default_val,
                    unit = unit_str,
                    min = min,
                    max = max,
                    pct = pct,
                    thumb_off = thumb_off,
                    midi_badge_html = midi_badge_html,
                    midi_badge_str = midi_badge_str,
                )
            }
            WidgetType::Toggle { on_label, .. } => {
                let is_on = param.default_value.as_bool().unwrap_or(true);
                let active_class = if is_on { "is-on" } else { "" };
                format!(
                    r#"
                    <div class="ed-toggle-row metro-card-panel">
                      <span style="font-size:12px;font-weight:700;">{name}</span>
                      <div style="display:flex;align-items:center;gap:8px;">
                        {midi_badge_html}
                        <div class="metro-toggle-box {active_class}" data-toggle-id="{id}" onclick="toggleSwitch(this, '{name}', '{midi_badge_str}')">
                          <div class="thumb"></div>
                        </div>
                        <span style="font-size:11px;font-weight:700;text-transform:uppercase;">{label}</span>
                      </div>
                    </div>
                    "#,
                    name = param.name,
                    id = param.id,
                    active_class = active_class,
                    label = on_label,
                    midi_badge_html = midi_badge_html,
                    midi_badge_str = midi_badge_str,
                )
            }
            WidgetType::SegmentGroup { options } => {
                let default_idx = param
                    .default_value
                    .as_str()
                    .and_then(|s| options.iter().position(|o| o == s))
                    .or_else(|| param.default_value.as_u64().map(|n| n as usize))
                    .unwrap_or(0);
                let buttons_html: String = options.iter().enumerate().map(|(idx, opt)| {
                    let cls = if idx == default_idx { "ed-seg-btn is-active" } else { "ed-seg-btn" };
                    format!(r#"<button type="button" class="{cls}" onclick="selectSegment(this.parentElement, this, '{name}', '{midi_badge_str}')">{opt}</button>"#, name = param.name, midi_badge_str = midi_badge_str)
                }).collect();
                let cols = if options.len() >= 5 { 3 } else { options.len().clamp(1, 4) };

                format!(
                    r#"
                    <div>
                      <div class="ed-param-head">
                        <span style="text-transform:uppercase;letter-spacing:0.06em;opacity:0.9;">{name}</span>
                        {midi_badge_html}
                      </div>
                      <div class="ed-seg-grid" data-seg-id="{id}" style="grid-template-columns: repeat({cols}, minmax(0, 1fr));">
                        {buttons}
                      </div>
                    </div>
                    "#,
                    name = param.name,
                    id = param.id,
                    cols = cols,
                    buttons = buttons_html,
                    midi_badge_html = midi_badge_html,
                )
            }
            WidgetType::Envelope { attack_id, decay_id, sustain_id, release_id, .. } => {
                format!(
                    r##"
                    <div class="ed-viz-box metro-card-panel" data-viz-type="envelope" data-env-att="{att}" data-env-dec="{dec}" data-env-sus="{sus}" data-env-rel="{rel}">
                      <div class="ed-viz-head"><span>{name}</span><span>ADSR CONTOUR</span></div>
                      <svg viewBox="0 0 260 76" width="100%" height="76" style="background: rgba(0,0,0,0.38); display: block;">
                        <line x1="8" y1="68" x2="252" y2="68" stroke="rgba(255,255,255,0.22)" stroke-width="1" />
                        <line x1="8" y1="38" x2="252" y2="38" stroke="rgba(255,255,255,0.12)" stroke-dasharray="3 3" stroke-width="1" />
                        <polygon class="env-poly" points="10,68 48,12 114,32 184,32 246,68" fill="rgba(255,255,255,0.16)" />
                        <polyline class="env-line" points="10,68 48,12 114,32 184,32 246,68" fill="none" stroke="#ffffff" stroke-width="2.5" />
                        <rect class="env-n1" x="45" y="9" width="6" height="6" fill="#ffffff" />
                        <rect class="env-n2" x="111" y="29" width="6" height="6" fill="#ffffff" />
                        <rect class="env-n3" x="181" y="29" width="6" height="6" fill="#ffffff" />
                      </svg>
                    </div>
                    "##,
                    name = param.name,
                    att = attack_id,
                    dec = decay_id,
                    sus = sustain_id,
                    rel = release_id,
                )
            }
            WidgetType::FilterCurve { cutoff_id, resonance_id, filter_type, slope_db } => {
                format!(
                    r##"
                    <div class="ed-viz-box metro-card-panel" data-viz-type="filter" data-flt-cut="{cut}" data-flt-res="{res}">
                      <div class="ed-viz-head"><span>{name}</span><span>{filter_type} · {slope_db} dB/OCT</span></div>
                      <svg viewBox="0 0 260 78" width="100%" height="78" style="background: rgba(0,0,0,0.40); display: block;">
                        <line x1="8" y1="64" x2="252" y2="64" stroke="rgba(255,255,255,0.2)" stroke-width="1" />
                        <line x1="65" y1="8" x2="65" y2="70" stroke="rgba(255,255,255,0.12)" stroke-width="1" />
                        <line x1="135" y1="8" x2="135" y2="70" stroke="rgba(255,255,255,0.12)" stroke-width="1" />
                        <line x1="200" y1="8" x2="200" y2="70" stroke="rgba(255,255,255,0.12)" stroke-width="1" />
                        <path class="flt-fill" d="M8,36 L124,36 Q148,36 156,14 Q165,36 196,68 L252,70 L252,76 L8,76 Z" fill="rgba(255,255,255,0.14)" />
                        <path class="flt-stroke" d="M8,36 L124,36 Q148,36 156,14 Q165,36 196,68 L252,70" fill="none" stroke="#ffffff" stroke-width="2.5" />
                        <rect class="flt-peak" x="153" y="11" width="6" height="6" fill="#38bdf8" />
                      </svg>
                    </div>
                    "##,
                    name = param.name,
                    cut = cutoff_id,
                    res = resonance_id,
                    filter_type = filter_type,
                    slope_db = slope_db,
                )
            }
            WidgetType::FmAlgorithm { algorithm_id, feedback_id, operator_count } => {
                format!(
                    r##"
                    <div class="ed-viz-box metro-card-panel" data-viz-type="fm" data-fm-alg="{alg}" data-fm-fb="{fb}">
                      <div class="ed-viz-head"><span>{name}</span><span class="fm-badge">{ops}-OP · ALG 01 · FB 0</span></div>
                      <svg viewBox="0 0 260 98" width="100%" height="98" style="background: rgba(0,0,0,0.44); display: block;"></svg>
                    </div>
                    "##,
                    name = param.name,
                    alg = algorithm_id,
                    fb = feedback_id,
                    ops = operator_count,
                )
            }
            WidgetType::DrawbarBank { drawbar_ids, drawbar_labels, drawbar_colors } => {
                let default_levels = [8, 8, 8, 5, 0, 4, 0, 0, 6];
                let mut cols = String::new();
                for (i, id) in drawbar_ids.iter().enumerate() {
                    let lbl = drawbar_labels.get(i).map(String::as_str).unwrap_or("");
                    let tip_col = drawbar_colors.get(i).map(String::as_str).unwrap_or("#f2f0e6");
                    let lvl = default_levels.get(i).copied().unwrap_or(4);
                    let pct = (lvl * 84) / 8;
                    cols.push_str(&format!(
                        r#"
                        <div class="ed-drawbar-col">
                          <span style="font-size:9px;font-family:monospace;font-weight:700;">{lbl}</span>
                          <div class="ed-drawbar-track" onpointerdown="startDrawbarDrag(event, this, '{id}')">
                            <div class="ed-drawbar-bar" style="height:{pct}%;"></div>
                            <div class="ed-drawbar-tip" style="top:{pct}%;background:{tip_col};"></div>
                          </div>
                          <span style="font-size:10px;font-family:monospace;font-weight:900;" id="dbval-{id}">{lvl}</span>
                        </div>
                        "#
                    ));
                }
                format!(
                    r#"
                    <div class="ed-viz-box metro-card-panel">
                      <div class="ed-viz-head"><span>{name}</span><span>0–8 HARMONIC</span></div>
                      <div class="ed-drawbars">{cols}</div>
                    </div>
                    "#,
                    name = param.name,
                    cols = cols,
                )
            }
            WidgetType::XyPad { x_label, y_label, .. } => {
                format!(
                    r#"
                    <div class="ed-viz-box metro-card-panel">
                      <div class="ed-viz-head"><span>{name}</span><span id="xyval-{id}">X:64 · Y:64</span></div>
                      <div class="ed-xypad" onpointerdown="startXyDrag(event, this, '{id}')">
                        <div style="position:absolute;left:50%;top:0;bottom:0;width:1px;background:rgba(255,255,255,0.2);"></div>
                        <div style="position:absolute;top:50%;left:0;right:0;height:1px;background:rgba(255,255,255,0.2);"></div>
                        <div id="xydot-{id}" style="position:absolute;left:50%;top:50%;width:12px;height:12px;margin:-6px 0 0 -6px;background:#ffffff;border:2px solid #000000;"></div>
                        <span style="position:absolute;left:6px;bottom:4px;font-size:9px;font-family:monospace;opacity:0.75;">{x_label}</span>
                        <span style="position:absolute;right:6px;top:4px;font-size:9px;font-family:monospace;opacity:0.75;">{y_label}</span>
                      </div>
                    </div>
                    "#,
                    name = param.name,
                    id = param.id,
                    x_label = x_label,
                    y_label = y_label,
                )
            }
            WidgetType::StepSequencer { steps, tracks } => {
                let mut pads_html = String::new();
                for step in 1..=*steps {
                    let is_downbeat = step % 4 == 1;
                    let pad_style = if is_downbeat {
                        "background:#ffffff;color:#000000;font-weight:900;"
                    } else {
                        "background:rgba(0,0,0,0.32);color:inherit;font-weight:700;"
                    };
                    pads_html.push_str(&format!(
                        r#"<div class="ed-seq-pad" style="{pad_style}">
                             <div>{step}</div>
                             <div style="height:18px;margin-top:4px;background:currentColor;opacity:0.6;"></div>
                           </div>"#
                    ));
                }

                format!(
                    r#"
                    <div class="ed-viz-box metro-card-panel">
                      <div class="ed-viz-head"><span>{name}</span><span>{tracks}</span></div>
                      <div class="ed-seq-grid">{pads}</div>
                    </div>
                    "#,
                    name = param.name,
                    tracks = tracks.join(" · "),
                    pads = pads_html,
                )
            }
            WidgetType::Footswitch { led_color, caption, .. } => {
                let is_on = param.default_value.as_bool().unwrap_or(true);
                let state_txt = if is_on { "ENGAGED" } else { "BYPASSED" };
                format!(
                    r#"
                    <div class="ed-stomp-row metro-card-panel" style="border-top: 4px solid {led};" onclick="logMidiTx('{name}', 127, '{midi_badge_str}')">
                      <div>
                        <div style="font-size:13px;font-weight:700;">{name}</div>
                        <div style="font-size:10px;font-family:monospace;opacity:0.82;">{caption} · {state_txt}</div>
                      </div>
                      <div style="width:28px;height:28px;border:2px solid #ffffff;display:flex;align-items:center;justify-content:center;background:rgba(0,0,0,0.5);">
                        <div style="width:12px;height:12px;background-color: {led};"></div>
                      </div>
                    </div>
                    "#,
                    led = led_color,
                    name = param.name,
                    caption = caption,
                    state_txt = state_txt,
                    midi_badge_str = midi_badge_str,
                )
            }
            WidgetType::FaderStrip { channel_num, min_db, max_db, meter_level, .. } => {
                let default_db = param.default_value.as_i64().unwrap_or(0);
                let pct_f = if *max_db > *min_db {
                    ((default_db - *min_db) as f64 / (*max_db - *min_db) as f64 * 100.0).clamp(0.0, 100.0)
                } else {
                    75.0
                };
                let pct = pct_f.round() as i64;
                let vthumb_off = (pct_f / 100.0) * 16.0;
                let ch_label = if param.name.eq_ignore_ascii_case("MASTER") {
                    "MASTER".to_string()
                } else {
                    format!("CH {channel_num:02}")
                };
                format!(
                    r#"
                    <div class="ed-fader-strip">
                      <span class="ed-fader-ch">{ch_label}</span>
                      <div class="ed-fader-btns">
                        <button type="button" class="ed-fader-btn" onclick="toggleFaderBtn(this, 'is-mute', '{ch_label} MUTE')">M</button>
                        <button type="button" class="ed-fader-btn" onclick="toggleFaderBtn(this, 'is-solo', '{ch_label} SOLO')">S</button>
                      </div>
                      <div class="ed-vfader-well">
                        <div class="ed-vfader-track" onpointerdown="startVertFaderDrag(event, this, '{id}', {min}, {max}, '{midi_badge_str}')">
                          <div class="ed-vfader-fill" id="vfill-{id}" style="height: {pct}%;"></div>
                          <div class="ed-vfader-thumb" id="vthumb-{id}" style="bottom: calc({pct}% - {vthumb_off:.2}px);"></div>
                        </div>
                        <div class="ed-vmeter">
                          <div class="ed-vmeter-bar" style="height: {meter}%;"></div>
                        </div>
                      </div>
                      <span class="ed-fader-db" id="vval-{id}">{val} dB</span>
                      {midi_badge_html}
                    </div>
                    "#,
                    ch_label = ch_label,
                    id = param.id,
                    min = min_db,
                    max = max_db,
                    pct = pct,
                    vthumb_off = vthumb_off,
                    meter = meter_level,
                    val = default_db,
                    midi_badge_str = midi_badge_str,
                    midi_badge_html = midi_badge_html,
                )
            }
            WidgetType::ParametricEq { low_gain_id, low_mid_gain_id, high_mid_gain_id, high_gain_id } => {
                format!(
                    r##"
                    <div class="ed-viz-box metro-card-panel" data-viz-type="eq" data-eq-l="{l}" data-eq-lm="{lm}" data-eq-hm="{hm}" data-eq-h="{h}">
                      <div class="ed-viz-head"><span>{name}</span><span>4-BAND CURVE</span></div>
                      <svg viewBox="0 0 260 76" width="100%" height="76" style="background: rgba(0,0,0,0.38); display: block;">
                        <line x1="8" y1="38" x2="252" y2="38" stroke="rgba(255,255,255,0.3)" stroke-width="1" />
                        <polyline class="eq-line" points="8,38 48,28 106,46 168,24 224,20 252,38" fill="none" stroke="#ffffff" stroke-width="2.5" />
                      </svg>
                    </div>
                    "##,
                    name = param.name,
                    l = low_gain_id,
                    lm = low_mid_gain_id,
                    hm = high_mid_gain_id,
                    h = high_gain_id,
                )
            }
            WidgetType::RoutingMatrix { topologies } => {
                let buttons_html: String = topologies.iter().enumerate().map(|(idx, opt)| {
                    let cls = if idx == 0 { "ed-seg-btn is-active" } else { "ed-seg-btn" };
                    format!(r#"<button type="button" class="{cls}" onclick="selectSegment(this.parentElement, this, '{name}', 'ROUTE')">{opt}</button>"#, name = param.name)
                }).collect();
                format!(
                    r#"
                    <div class="ed-viz-box metro-card-panel">
                      <div class="ed-viz-head"><span>{name}</span><span>DSP TOPOLOGY</span></div>
                      <div class="ed-seg-grid" style="grid-template-columns: repeat(2, 1fr);">{buttons}</div>
                    </div>
                    "#,
                    name = param.name,
                    buttons = buttons_html,
                )
            }
            WidgetType::ValueTile { unit, caption } => {
                let val = param.default_value.as_i64().unwrap_or(0);
                format!(
                    r#"
                    <div class="ed-viz-box metro-card-panel">
                      <div class="ed-viz-head"><span>{name}</span><span>{cap}</span></div>
                      <div style="font-size:34px;font-weight:200;font-family:monospace;line-height:1;">{val}{unit}</div>
                    </div>
                    "#,
                    name = param.name,
                    cap = caption.as_deref().unwrap_or(""),
                    val = val,
                    unit = unit.as_deref().unwrap_or(""),
                )
            }
        }
    }

    /// Compiles a [`StudioWorkspace`] into a 100%-offline, scalable Windows 8 Metro Studio HTML5 view.
    ///
    /// Features calm dark Metro studio cards with 4px signature hardware color rails, compact 1U
    /// Rack Strips mode for 20-50+ devices, instant search, class tabs, and grouping by Category,
    /// MIDI Port, or Flat grid.
    pub fn render_studio_to_html(studio: &StudioWorkspace, theme: &MetroTheme) -> String {
        let (online, syncing, offline) = studio.status_counts();
        let ports = studio.port_count();

        let stripes_html: String = theme
            .palette
            .stripes
            .iter()
            .map(|c| format!(r#"<span style="background-color:{c};flex:1;"></span>"#))
            .collect();

        let devices_json = {
            let items: Vec<serde_json::Value> = studio
                .devices
                .iter()
                .map(|d| {
                    let group_key = match d.device_class {
                        DeviceClass::DigitalMixer => "MIXERS",
                        DeviceClass::Synthesizer => "SYNTHS",
                        DeviceClass::DrumMachine => "DRUMS",
                        DeviceClass::GuitarPedal => "PEDALS",
                        DeviceClass::RackEffects => "RACK_FX",
                        DeviceClass::MidiUtility => "CONTROLLERS",
                    };
                    serde_json::json!({
                        "id": d.id,
                        "alias": d.user_alias,
                        "mfg": d.manufacturer.to_uppercase(),
                        "model": d.model,
                        "group": group_key,
                        "classBadge": d.device_class.short_badge(),
                        "port": d.midi_in_port,
                        "ch": d.midi_channel,
                        "sysexId": d.sysex_device_id,
                        "status": d.connection_status.badge_text(),
                        "patch": d.active_patch_name,
                        "color": d.accent_color_hex(),
                        "svgCard": crate::icon::SynthHardwareGraphic::svg_for_device(&d.manufacturer, &d.model, 160, 64),
                        "svgMini": crate::icon::SynthHardwareGraphic::svg_for_device(&d.manufacturer, &d.model, 82, 33),
                    })
                })
                .collect();
            serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string())
        };

        let n_all = studio.device_count();
        let n_synths = studio.devices_by_class(DeviceClass::Synthesizer).len();
        let n_drums = studio.devices_by_class(DeviceClass::DrumMachine).len();
        let n_pedals = studio.devices_by_class(DeviceClass::GuitarPedal).len();
        let n_fx = studio.devices_by_class(DeviceClass::RackEffects).len();
        let n_mixers = studio.devices_by_class(DeviceClass::DigitalMixer).len();

        format!(
            r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{ws_name} — OmniPatch Metro Studio</title>
  <style>
    * {{ box-sizing: border-box; border-radius: 0 !important; -webkit-font-smoothing: antialiased; }}
    html, body {{ margin: 0; padding: 0; background: {page_bg}; color: #f8fafc; font-family: 'Segoe UI', -apple-system, BlinkMacSystemFont, sans-serif; }}
    .mono {{ font-family: 'JetBrains Mono', ui-monospace, monospace; }}
    .rainbow {{ height: 5px; display: flex; width: 100%; }}
    .page {{ padding: 22px 28px 40px; max-width: 1560px; margin: 0 auto; }}
    .studio-head {{ display: flex; align-items: flex-end; justify-content: space-between; gap: 16px; padding-bottom: 16px; border-bottom: 1px solid rgba(255,255,255,0.12); margin-bottom: 16px; }}
    .metro-h1 {{ font-size: 46px; font-weight: 200; letter-spacing: -0.03em; line-height: 1; margin: 0; }}
    .studio-stats {{ display: flex; align-items: center; gap: 8px; font-size: 11px; letter-spacing: 0.08em; color: rgba(255,255,255,0.75); flex-wrap: wrap; }}
    .stat-pill {{ display: inline-flex; align-items: center; gap: 5px; padding: 3px 8px; background: rgba(255,255,255,0.06); border: 1px solid rgba(255,255,255,0.14); }}
    .dot {{ width: 7px; height: 7px; display: inline-block; }}
    .dot-online {{ background: #10b981; }}
    .dot-syncing {{ background: #f59e0b; }}
    .dot-offline {{ background: #64748b; }}
    .toolbar {{ background: rgba(16,17,24,0.88); border: 1px solid rgba(255,255,255,0.16); padding: 12px 14px; margin-bottom: 18px; display: flex; flex-direction: column; gap: 10px; }}
    .toolbar-row {{ display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; }}
    .search-wrap {{ display: flex; align-items: center; gap: 10px; flex: 1; min-width: 280px; }}
    .search-input {{ flex: 1; background: #0c0d13; border: 1px solid rgba(255,255,255,0.28); color: #fff; padding: 7px 10px; font-size: 12px; outline: none; font-family: inherit; }}
    .btn-clear {{ background: #fff; color: #000; border: none; padding: 7px 12px; font-size: 11px; font-weight: 800; cursor: pointer; }}
    .seg-group {{ display: inline-flex; border: 1px solid rgba(255,255,255,0.22); background: rgba(0,0,0,0.4); padding: 2px; }}
    .seg-btn {{ border: none; padding: 5px 10px; font-size: 10.5px; font-weight: 700; text-transform: uppercase; cursor: pointer; background: transparent; color: rgba(255,255,255,0.75); }}
    .seg-btn.active {{ background: #fff; color: #000; }}
    .ftab {{ background: #14151e; border: 1px solid rgba(255,255,255,0.2); color: rgba(255,255,255,0.85); padding: 5px 10px; font-size: 11px; font-weight: 700; cursor: pointer; }}
    .ftab.active {{ background: #fff; color: #000; border-color: #fff; }}
    .section-block {{ margin-bottom: 20px; }}
    .section-header {{ display: flex; align-items: center; justify-content: space-between; padding: 6px 10px; background: rgba(255,255,255,0.04); border-left: 4px solid var(--sec-accent, #fbbf24); border-bottom: 1px solid rgba(255,255,255,0.12); margin-bottom: 11px; }}
    .cards-grid {{ display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; }}
    .studio-card {{ background: #181922; border: 1px solid rgba(255,255,255,0.16); border-left: 4px solid var(--dev-color); padding: 12px 13px; display: flex; flex-direction: column; justify-content: space-between; }}
    .studio-card.is-offline {{ opacity: 0.68; }}
    .svg-bay {{ background: rgba(0,0,0,0.34); border: 1px solid rgba(255,255,255,0.08); padding: 8px 6px; display: flex; align-items: center; justify-content: center; margin: 8px 0 10px; }}
    .mfg-tag {{ background: #090a0f; color: #fff; font-size: 10px; font-weight: 900; padding: 2px 6px; letter-spacing: 0.08em; }}
    .act-open {{ background: var(--dev-color); color: #000; border: none; padding: 4px 9px; font-size: 10px; font-weight: 900; cursor: pointer; }}
    .act-sync {{ background: rgba(255,255,255,0.08); color: #fff; border: 1px solid rgba(255,255,255,0.22); padding: 4px 7px; font-size: 10px; font-weight: 700; cursor: pointer; }}
    .rack-list {{ display: flex; flex-direction: column; gap: 4px; }}
    .rack-strip {{ display: grid; grid-template-columns: 94px 190px 92px 175px 124px 1fr 86px 124px; align-items: center; gap: 12px; background: #181922; border: 1px solid rgba(255,255,255,0.13); border-left: 5px solid var(--dev-color); padding: 6px 12px; }}
    .rack-strip.is-offline {{ opacity: 0.65; }}
    .rack-ch {{ background: #0c0d14; border: 1px solid rgba(255,255,255,0.2); padding: 3px 8px; font-size: 10.5px; font-weight: 700; color: #fbbf24; text-align: center; white-space: nowrap; }}
  </style>
</head>
<body>
  <div class="rainbow">{stripes_html}</div>
  <main class="page" id="metro-studio-workspace">
    <div class="studio-head">
      <div style="display:flex;align-items:baseline;gap:18px;flex-wrap:wrap;">
        <h1 class="metro-h1">my studio</h1>
        <div class="studio-stats mono">
          <span class="stat-pill"><span class="dot dot-online"></span> {online} ONLINE</span>
          <span class="stat-pill"><span class="dot dot-syncing"></span> {syncing} SYNCING</span>
          <span class="stat-pill"><span class="dot dot-offline"></span> {offline} OFFLINE</span>
          <span class="stat-pill">{ports} MIDI PORTS</span>
        </div>
      </div>
    </div>
    <section class="toolbar">
      <div class="toolbar-row">
        <div class="search-wrap">
          <span class="mono" style="font-size:11px;font-weight:800;color:#fbbf24;">FILTER STUDIO:</span>
          <input id="studio-search" class="search-input" type="text" placeholder="Search configured gear by name, MIDI port, channel, or patch..." oninput="renderStudio()" />
          <button class="btn-clear mono" onclick="document.getElementById('studio-search').value='';renderStudio();">CLEAR</button>
        </div>
        <div style="display:flex;gap:12px;align-items:center;">
          <div class="seg-group">
            <button id="grp-category" class="seg-btn active" onclick="setGroupBy('category')">By Category</button>
            <button id="grp-port" class="seg-btn" onclick="setGroupBy('port')">By MIDI Port</button>
            <button id="grp-flat" class="seg-btn" onclick="setGroupBy('flat')">Flat</button>
          </div>
          <div class="seg-group">
            <button id="view-cards" class="seg-btn active" onclick="setViewMode('cards')">Cards</button>
            <button id="view-rack" class="seg-btn" onclick="setViewMode('rack')">Rack Strips</button>
          </div>
        </div>
      </div>
      <div class="toolbar-row">
        <div id="class-tabs" style="display:flex;gap:5px;flex-wrap:wrap;">
          <button class="ftab active mono" data-cls="ALL" onclick="setClassFilter('ALL')">ALL ({n_all})</button>
          <button class="ftab mono" data-cls="SYNTHS" onclick="setClassFilter('SYNTHS')">SYNTHS ({n_synths})</button>
          <button class="ftab mono" data-cls="DRUMS" onclick="setClassFilter('DRUMS')">DRUMS ({n_drums})</button>
          <button class="ftab mono" data-cls="PEDALS" onclick="setClassFilter('PEDALS')">PEDALS ({n_pedals})</button>
          <button class="ftab mono" data-cls="RACK_FX" onclick="setClassFilter('RACK_FX')">RACK FX ({n_fx})</button>
          <button class="ftab mono" data-cls="MIXERS" onclick="setClassFilter('MIXERS')">MIXERS ({n_mixers})</button>
        </div>
        <span id="showing-label" class="mono" style="font-size:10.5px;opacity:0.6;">SHOWING {n_all} OF {n_all} CONFIGURED MIDI DEVICES</span>
      </div>
    </section>
    <div id="studio-content"></div>
  </main>
  <script>
    const STUDIO_DEVICES = {devices_json};
    let activeClass = "ALL", groupBy = "category", viewMode = "cards";
    const GROUP_ORDER = ["MIXERS","SYNTHS","DRUMS","PEDALS","RACK_FX","CONTROLLERS"];
    const GROUP_META = {{
      MIXERS: {{ title: "DIGITAL MIXERS", accent: "#d97706" }},
      SYNTHS: {{ title: "SYNTHESIZERS", accent: "#ff5500" }},
      DRUMS: {{ title: "DRUM MACHINES", accent: "#dc2626" }},
      PEDALS: {{ title: "GUITAR PEDALBOARD", accent: "#0057b8" }},
      RACK_FX: {{ title: "OUTBOARD RACK FX", accent: "#10b981" }},
      CONTROLLERS: {{ title: "MIDI CONTROLLERS", accent: "#8b5cf6" }},
    }};
    function setClassFilter(c) {{ activeClass = c; document.querySelectorAll('#class-tabs .ftab').forEach(b => b.classList.toggle('active', b.getAttribute('data-cls') === c)); renderStudio(); }}
    function setGroupBy(m) {{ groupBy = m; ['category','port','flat'].forEach(k => document.getElementById('grp-'+k).classList.toggle('active', k === m)); renderStudio(); }}
    function setViewMode(m) {{ viewMode = m; ['cards','rack'].forEach(k => document.getElementById('view-'+k).classList.toggle('active', k === m)); renderStudio(); }}
    function renderStudio() {{
      const q = (document.getElementById('studio-search').value || '').trim().toLowerCase();
      const filtered = STUDIO_DEVICES.filter(d => (activeClass === 'ALL' || d.group === activeClass) && (!q || `${{d.alias}} ${{d.mfg}} ${{d.model}} ${{d.port}} ch ${{d.ch}} ch${{d.ch}} ${{d.patch}}`.toLowerCase().includes(q)));
      document.getElementById('showing-label').textContent = `SHOWING ${{filtered.length}} OF ${{STUDIO_DEVICES.length}} CONFIGURED MIDI DEVICES`;
      let secs = [];
      if (groupBy === 'flat') secs = [{{ title: 'ALL CONFIGURED HARDWARE', accent: '#ff5500', items: filtered }}];
      else if (groupBy === 'port') {{
        const m = new Map(); filtered.forEach(d => {{ if (!m.has(d.port)) m.set(d.port, []); m.get(d.port).push(d); }});
        for (const [p, items] of m.entries()) {{ items.sort((a,b) => a.ch - b.ch); secs.push({{ title: `MIDI PORT · ${{p.toUpperCase()}}`, accent: '#38bdf8', items }}); }}
      }} else {{
        for (const k of GROUP_ORDER) {{ const items = filtered.filter(d => d.group === k); if (items.length) secs.push({{ title: GROUP_META[k].title, accent: GROUP_META[k].accent, items }}); }}
      }}
      document.getElementById('studio-content').innerHTML = secs.map(sec => {{
        const body = viewMode === 'cards'
          ? `<div class="cards-grid">${{sec.items.map(d => `<article class="studio-card${{d.status==='OFFLINE'?' is-offline':''}}" style="--dev-color:${{d.color}}"><div style="display:flex;justify-content:space-between;"><span class="mfg-tag mono">${{d.mfg}}</span><span class="mono" style="font-size:10px;">${{d.status}}</span></div><div class="svg-bay">${{d.svgCard}}</div><div style="font-size:15px;font-weight:700;">${{d.alias}}</div><div class="mono" style="font-size:11px;opacity:0.75;margin-bottom:8px;">${{d.patch}}</div><div style="display:flex;justify-content:space-between;align-items:center;border-top:1px solid rgba(255,255,255,0.1);padding-top:8px;"><span class="mono" style="font-size:10px;">CH ${{String(d.ch).padStart(2,'0')}} · ${{d.port.split(' (')[0]}}</span><button class="act-open mono">OPEN HUB</button></div></article>`).join('')}}</div>`
          : `<div class="rack-list">${{sec.items.map(d => `<div class="rack-strip${{d.status==='OFFLINE'?' is-offline':''}}" style="--dev-color:${{d.color}}"><div>${{d.svgMini}}</div><div><div style="font-size:13px;font-weight:700;">${{d.alias}}</div><div class="mono" style="font-size:10px;opacity:0.6;">${{d.mfg}} · ${{d.model}}</div></div><span class="mfg-tag mono" style="text-align:center;">${{d.classBadge}}</span><div class="mono" style="font-size:11px;">${{d.port}}</div><div class="rack-ch mono">CH ${{String(d.ch).padStart(2,'0')}} · ID ${{String(d.sysexId).padStart(2,'0')}}</div><div class="mono" style="font-size:11px;">${{d.patch}}</div><div class="mono" style="font-size:10px;">${{d.status}}</div><div style="display:flex;gap:4px;justify-content:flex-end;"><button class="act-sync mono">SYNC</button><button class="act-open mono">OPEN</button></div></div>`).join('')}}</div>`;
        return `<section class="section-block"><div class="section-header" style="--sec-accent:${{sec.accent}}"><span class="mono" style="font-size:11px;font-weight:800;">${{sec.title}}</span><span class="mono" style="font-size:10px;opacity:0.6;">${{sec.items.length}} UNITS</span></div>${{body}}</section>`;
      }}).join('');
    }}
    renderStudio();
  </script>
</body>
</html>"##,
            ws_name = studio.name,
            page_bg = theme.palette.page_bg,
            stripes_html = stripes_html,
            online = online,
            syncing = syncing,
            offline = offline,
            ports = ports,
            n_all = n_all,
            n_synths = n_synths,
            n_drums = n_drums,
            n_pedals = n_pedals,
            n_fx = n_fx,
            n_mixers = n_mixers,
            devices_json = devices_json,
        )
    }

    /// Compiles a [`MidiRouter`] into a 100%-offline Windows 8 Metro N×M MIDI Patchbay HTML5 view.
    pub fn render_patchbay_to_html(router: &MidiRouter, theme: &MetroTheme) -> String {
        let inputs = router.list_inputs();
        let outputs = router.list_outputs();
        let active_routes = router.active_route_count();

        let stripes_html: String = theme
            .palette
            .stripes
            .iter()
            .map(|c| format!(r#"<span style="background-color:{c};flex:1;"></span>"#))
            .collect();

        let t_color = |k: TransportKind| match k {
            TransportKind::OsNative => "#0078d7",
            TransportKind::SerialMidi => "#d97706",
            TransportKind::RtpMidi => "#10b981",
            TransportKind::LegacyUsb => "#a855f7",
            TransportKind::Virtual => "#64748b",
        };

        let mut col_headers = String::new();
        for out in &outputs {
            let tx = router.telemetry.get(&out.id).map(|t| t.tx_messages).unwrap_or(0);
            let tc = t_color(out.transport);
            col_headers.push_str(&format!(
                r#"<th class="port-col"><div class="port-badges"><span class="tbadge mono" style="background:{tc}">{tb}</span><span class="fbadge mono">{fb}</span></div><div class="port-name">{name}</div><div class="mono tx-cnt">TX {tx}</div></th>"#,
                tc = tc,
                tb = out.transport.short_badge(),
                fb = out.interface_family.display_badge(),
                name = out.name,
                tx = tx,
            ));
        }

        let mut rows_html = String::new();
        for inp in &inputs {
            let rx = router.telemetry.get(&inp.id).map(|t| t.rx_messages).unwrap_or(0);
            let tc = t_color(inp.transport);
            let mut cells = String::new();
            for out in &outputs {
                if let Some(r) = router.find_route(&inp.id, &out.id) {
                    let mut lbl = r.channel_map.matrix_label();
                    if r.filter.pass_clock {
                        lbl.push_str(" · CLK");
                    }
                    let cls = if r.enabled { "cell active" } else { "cell bypassed" };
                    cells.push_str(&format!(r#"<td class="{cls} mono">{lbl}</td>"#));
                } else {
                    cells.push_str(r#"<td class="cell empty mono">·</td>"#);
                }
            }
            rows_html.push_str(&format!(
                r#"<tr><th class="port-row"><div class="port-badges"><span class="tbadge mono" style="background:{tc}">{tb}</span><span class="fbadge mono">{fb}</span><span class="mono rx-cnt">RX {rx}</span></div><div class="port-name">{name}</div></th>{cells}</tr>"#,
                tc = tc,
                tb = inp.transport.short_badge(),
                fb = inp.interface_family.display_badge(),
                rx = rx,
                name = inp.name,
                cells = cells,
            ));
        }

        format!(
            r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <title>OmniPatch Metro — Native MIDI Patchbay</title>
  <style>
    * {{ box-sizing: border-box; border-radius: 0 !important; -webkit-font-smoothing: antialiased; }}
    html, body {{ margin: 0; padding: 0; background: {page_bg}; color: #f8fafc; font-family: 'Segoe UI', sans-serif; }}
    .mono {{ font-family: 'JetBrains Mono', ui-monospace, monospace; }}
    .rainbow {{ height: 5px; display: flex; width: 100%; }}
    .topbar {{ display: flex; align-items: center; justify-content: space-between; padding: 10px 28px; background: rgba(8,8,12,0.88); border-bottom: 1px solid rgba(255,255,255,0.12); }}
    .brand-badge {{ background: {accent}; color: #000; font-size: 11px; font-weight: 900; padding: 4px 8px; letter-spacing: 0.12em; }}
    .seg-group {{ display: inline-flex; border: 1px solid rgba(255,255,255,0.22); background: rgba(0,0,0,0.4); padding: 2px; }}
    .seg-btn {{ border: none; padding: 5px 11px; font-size: 11px; font-weight: 700; text-transform: uppercase; background: transparent; color: rgba(255,255,255,0.75); }}
    .seg-btn.active {{ background: #fff; color: #000; }}
    .page {{ padding: 22px 28px 36px; max-width: 1560px; margin: 0 auto; }}
    .head {{ display: flex; align-items: flex-end; justify-content: space-between; padding-bottom: 14px; border-bottom: 1px solid rgba(255,255,255,0.12); margin-bottom: 16px; }}
    .metro-h1 {{ font-size: 44px; font-weight: 200; letter-spacing: -0.03em; line-height: 1; margin: 0; }}
    .pill {{ display: inline-block; padding: 3px 8px; font-size: 10.5px; font-weight: 700; background: #181a24; border: 1px solid rgba(255,255,255,0.14); margin-left: 6px; }}
    .btn-panic {{ background: #b91c1c; color: #fff; border: none; padding: 8px 14px; font-size: 11px; font-weight: 800; }}
    .btn-test {{ background: #fbbf24; color: #000; border: none; padding: 8px 14px; font-size: 11px; font-weight: 900; margin-right: 8px; }}
    .panel {{ background: #101118; border: 1px solid rgba(255,255,255,0.16); padding: 14px; margin-bottom: 14px; }}
    table.matrix {{ width: 100%; border-collapse: separate; border-spacing: 4px; }}
    th.port-col {{ background: #161822; border: 1px solid rgba(255,255,255,0.12); padding: 7px 8px; text-align: left; vertical-align: top; width: 148px; }}
    th.port-row {{ background: #161822; border: 1px solid rgba(255,255,255,0.12); padding: 7px 10px; text-align: left; width: 290px; }}
    .port-badges {{ display: flex; align-items: center; gap: 5px; margin-bottom: 4px; }}
    .tbadge {{ font-size: 8.5px; font-weight: 800; color: #fff; padding: 1px 5px; }}
    .fbadge {{ font-size: 8.5px; color: rgba(255,255,255,0.62); }}
    .port-name {{ font-size: 11px; font-weight: 700; color: #fff; line-height: 1.25; }}
    .tx-cnt {{ font-size: 9px; color: #34d399; margin-top: 3px; }}
    .rx-cnt {{ font-size: 9px; color: #38bdf8; margin-left: auto; }}
    td.cell {{ text-align: center; font-size: 10.5px; font-weight: 800; height: 42px; border: 1px solid rgba(255,255,255,0.12); }}
    td.cell.active {{ background: {accent}; color: #000; border-color: #fff; }}
    td.cell.empty {{ background: #14151e; color: rgba(255,255,255,0.28); font-size: 16px; }}
    .split {{ display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }}
    .chip {{ display: inline-block; padding: 5px 9px; font-size: 10px; font-weight: 800; margin: 3px 4px 3px 0; }}
  </style>
</head>
<body>
  <div class="rainbow">{stripes_html}</div>
  <header class="topbar">
    <div style="display:flex;align-items:center;gap:12px;">
      <span class="brand-badge mono">ROLAND</span>
      <span class="mono" style="font-size:13px;font-weight:700;letter-spacing:0.14em;">OMNIPATCH METRO</span>
    </div>
    <div class="seg-group">
      <button class="seg-btn">My Studio (16)</button>
      <button class="seg-btn active">Patchbay ({active_routes})</button>
      <button class="seg-btn">Parameter Hub</button>
    </div>
  </header>
  <main class="page" id="metro-midi-patchbay">
    <div class="head">
      <div style="display:flex;align-items:baseline;gap:10px;">
        <h1 class="metro-h1">midi patchbay</h1>
        <span class="pill mono" style="color:#38bdf8">{n_in} INPUTS</span>
        <span class="pill mono" style="color:#34d399">{n_out} OUTPUTS</span>
        <span class="pill mono" style="color:#fbbf24">{active_routes} ACTIVE ROUTES</span>
      </div>
      <div>
        <button class="btn-test mono">▶ SEND TEST NOTE</button>
        <button class="btn-panic mono">■ PANIC (ALL NOTES OFF)</button>
      </div>
    </div>

    <section class="panel">
      <div class="mono" style="font-size:11px;font-weight:800;color:{accent};letter-spacing:0.1em;margin-bottom:10px;">
        N×M MULTI-TRANSPORT MIDI ROUTING MATRIX · USB · SERIAL TO-HOST · UNITOR8 · MIOXL · CME · ESI · MOTU · E-MU
      </div>
      <table class="matrix">
        <thead>
          <tr>
            <th style="background:transparent;"></th>
            {col_headers}
          </tr>
        </thead>
        <tbody>
          {rows_html}
        </tbody>
      </table>
    </section>

    <div class="split">
      <section class="panel">
        <div class="mono" style="font-size:11px;font-weight:800;color:{accent};margin-bottom:8px;">SELECTED ROUTE INSPECTOR · MASTER KEYS → JUNO-106 / DX7</div>
        <div class="mono" style="font-size:10px;opacity:0.65;margin-bottom:4px;">CHANNEL MAPPING</div>
        <div>
          <span class="chip mono" style="background:#1c1e2a;color:#fff;">PASS ALL</span>
          <span class="chip mono" style="background:#fff;color:#000;">→ CH 01</span>
          <span class="chip mono" style="background:#1c1e2a;color:#fff;">→ CH 02</span>
          <span class="chip mono" style="background:#1c1e2a;color:#fff;">→ CH 05</span>
          <span class="chip mono" style="background:#1c1e2a;color:#fff;">→ CH 10</span>
          <span class="chip mono" style="background:#1c1e2a;color:#fff;">→ CH 11</span>
          <span class="chip mono" style="background:#1c1e2a;color:#fff;">→ CH 16</span>
        </div>
        <div class="mono" style="font-size:10px;opacity:0.65;margin:10px 0 4px;">MESSAGE FILTERS</div>
        <div>
          <span class="chip mono" style="background:#fbbf24;color:#000;">NOTES / CC</span>
          <span class="chip mono" style="background:#fbbf24;color:#000;">PROG CHG</span>
          <span class="chip mono" style="background:#fbbf24;color:#000;">SYSEX</span>
          <span class="chip mono" style="background:#1c1e2a;color:rgba(255,255,255,0.6);">CLOCK</span>
          <span class="chip mono" style="background:#1c1e2a;color:rgba(255,255,255,0.6);">TRANSPORT</span>
          <span class="chip mono" style="background:#1c1e2a;color:rgba(255,255,255,0.6);">ACT SENSE</span>
        </div>
      </section>

      <section class="panel">
        <div class="mono" style="font-size:11px;font-weight:800;color:#38bdf8;margin-bottom:8px;">HARDWARE PATCHBAY SYSEX CONTROL</div>
        <div class="mono" style="font-size:10px;opacity:0.7;margin-bottom:4px;">EMAGIC UNITOR8 / AMT8 (F0 00 20 31 64 ...)</div>
        <div>
          <span class="chip mono" style="background:#1e40af;color:#fff;">PATCH 1</span>
          <span class="chip mono" style="background:#1e40af;color:#fff;">PATCH 2</span>
          <span class="chip mono" style="background:#1e40af;color:#fff;">PATCH 3</span>
          <span class="chip mono" style="background:#1e40af;color:#fff;">PATCH 4</span>
          <span class="chip mono" style="background:#991b1b;color:#fff;">UNITOR PANIC</span>
        </div>
        <div class="mono" style="font-size:10px;opacity:0.7;margin:8px 0 4px;">MOTU MIDI EXPRESS XT / MTP AV (F0 00 00 3B ...) · ROLAND UM-880 (F0 41 10 00 4D 12 ...)</div>
        <div>
          <span class="chip mono" style="background:#f59e0b;color:#000;">MOTU PRESET 1</span>
          <span class="chip mono" style="background:#f59e0b;color:#000;">MOTU PRESET 2</span>
          <span class="chip mono" style="background:#ea580c;color:#fff;">UM-880 MEM 1</span>
          <span class="chip mono" style="background:#ea580c;color:#fff;">UM-880 MEM 2</span>
        </div>
      </section>
    </div>
  </main>
</body>
</html>"##,
            page_bg = theme.palette.page_bg,
            accent = theme.palette.accent_primary,
            stripes_html = stripes_html,
            active_routes = active_routes,
            n_in = inputs.len(),
            n_out = outputs.len(),
            col_headers = col_headers,
            rows_html = rows_html,
        )
    }
}
