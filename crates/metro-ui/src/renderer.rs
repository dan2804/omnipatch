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
        let mut pivot_nav_html = String::new();
        for (idx, pivot) in active_pivots.iter().enumerate() {
            let is_first = idx == 0;
            let active_class = if is_first { "text-white border-b-4 border-white font-bold opacity-100" } else { "text-white/60 hover:text-white border-b-4 border-transparent font-light" };
            pivot_nav_html.push_str(&format!(
                r#"<button class="pb-2 text-xl font-light tracking-tight lowercase cursor-pointer transition {active_class}" data-pivot-btn="{id}" onclick="selectPivot('{id}', this)">{label}</button>"#,
                id = pivot.id_str(),
                label = pivot.label(),
                active_class = active_class,
            ));
        }

        format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title} — Metro UI Engine</title>
  <script src="https://www.gstatic.com/antigravity/web/dev/tailwindcss.min.js"></script>
  <style>
    @import url('https://fonts.googleapis.com/css2?family=Segoe+UI:wght@200;300;400;600;700&family=JetBrains+Mono:wght@400;600;700&display=swap');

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
      height: 10px;
      background: rgba(0, 0, 0, 0.35);
      position: relative;
      cursor: pointer;
      border: 1px solid rgba(255, 255, 255, 0.2);
    }}
    .metro-slider-fill {{
      height: 100%;
      background: #ffffff;
      transition: width 0.05s ease;
    }}
    .metro-slider-thumb {{
      width: 14px;
      height: 26px;
      background: #ffffff;
      border: 2px solid #000000;
      position: absolute;
      top: -9px;
      box-shadow: 0 2px 6px rgba(0,0,0,0.4);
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
  </style>
</head>
<body class="{mode_class} min-h-screen flex flex-col justify-between" id="metro-root" style="
  --page-bg: {page_bg};
  --accent: {accent};
">

  <!-- Multi-Stripe Accent Ribbon -->
  <div class="h-1.5 w-full flex" id="metro-stripe-ribbon">
    {stripes_html}
  </div>

  <!-- Header -->
  <header class="px-8 py-3 bg-black/40 border-b border-white/10 flex flex-wrap items-center justify-between gap-4 relative z-40">
    <div class="flex items-center gap-4">
      <div class="flex items-center gap-2">
        <span id="metro-header-badge" class="text-xs font-black uppercase tracking-widest px-2.5 py-1 text-black font-mono" style="background-color: {accent}">{badge}</span>
        <span class="text-sm font-bold tracking-widest uppercase font-mono">METRO UI ENGINE</span>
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
    </div>

    <!-- Mode & View Switchers -->
    <div class="flex items-center gap-3">
      <div class="flex items-center border border-white/20 bg-black/30 p-0.5">
        <button class="px-3 py-1 text-xs font-bold uppercase cursor-pointer bg-white text-black" onclick="setMode('solid')">Solid Color</button>
        <button class="px-3 py-1 text-xs font-bold uppercase cursor-pointer opacity-70 hover:opacity-100" onclick="setMode('light')">Surface Light</button>
        <button class="px-3 py-1 text-xs font-bold uppercase cursor-pointer opacity-70 hover:opacity-100" onclick="setMode('dark')">Neon Dark</button>
      </div>

      <div class="flex items-center border border-white/20 bg-black/30 p-0.5">
        <button class="px-4 py-1 text-xs font-bold uppercase cursor-pointer bg-white text-black" id="tab-hub" onclick="switchView('hub')">Hub Panorama</button>
        <button class="px-4 py-1 text-xs font-bold uppercase cursor-pointer opacity-70 hover:opacity-100" id="tab-tiles" onclick="switchView('tiles')">Start Screen Tiles</button>
      </div>
    </div>
  </header>

  <!-- Main Panoramic Canvas -->
  <main class="flex-1 px-8 pt-5 pb-4 overflow-x-auto">
    <div id="view-hub" class="space-y-4">
      <!-- Title & Active Patch Strip -->
      <div class="flex items-baseline justify-between border-b border-white/15 pb-3">
        <div class="flex items-baseline gap-4">
          <h1 class="metro-title-huge">{title}</h1>
          <span class="text-xl font-light font-mono uppercase opacity-90">{subtitle}</span>
        </div>
        <div class="bg-black/40 border-2 border-white px-5 py-2 flex items-center gap-4">
          <span class="text-xs font-bold uppercase tracking-wider opacity-75">Active:</span>
          <span class="text-base font-bold font-mono tracking-wide">{active_patch}</span>
        </div>
      </div>

      <!-- METRO CAPABILITY PIVOT BAR (SoundDiver Modular Architecture) -->
      <!-- Only renders modules this specific synthesizer actually possesses! -->
      <nav class="flex items-center gap-8 border-b border-white/10 pb-1" id="metro-pivot-bar">
        {pivot_nav_html}
      </nav>

      <!-- Panoramic Columns -->
      <div class="flex gap-6 pb-6 pt-2" id="metro-columns-container">
        {columns_html}
      </div>
    </div>

    <!-- Start Screen Live Tiles -->
    <div id="view-tiles" class="hidden space-y-6 pb-6">
      <div class="flex items-baseline gap-4 border-b border-white/15 pb-4">
        <h1 class="metro-title-huge">start screen</h1>
        <span class="text-xl font-light font-mono uppercase opacity-75">interactive live tiles</span>
      </div>
      <div class="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-3.5 auto-rows-[140px]">
        {tiles_html}
      </div>
    </div>
  </main>

  <script>
    function setMode(mode) {{
      const r = document.getElementById('metro-root');
      r.className = r.className.replace(/mode-(solid|light|dark)/g, '');
      r.classList.add('mode-' + mode);
    }}

    function switchView(view) {{
      const hub = document.getElementById('view-hub');
      const tiles = document.getElementById('view-tiles');
      if (view === 'hub') {{
        hub.classList.remove('hidden');
        tiles.classList.add('hidden');
      }} else {{
        hub.classList.add('hidden');
        tiles.classList.remove('hidden');
      }}
    }}

    function selectPivot(pivotId, btnEl) {{
      // Update pivot active tab highlight
      document.querySelectorAll('#metro-pivot-bar button').forEach(b => {{
        b.className = 'pb-2 text-xl font-light tracking-tight lowercase cursor-pointer transition text-white/60 hover:text-white border-b-4 border-transparent font-light';
      }});
      btnEl.className = 'pb-2 text-xl font-light tracking-tight lowercase cursor-pointer transition text-white border-b-4 border-white font-bold opacity-100';

      // Filter columns: if a column has data-pivot matching, highlight or filter
      document.querySelectorAll('.metro-col-surface').forEach(col => {{
        const colPivot = col.getAttribute('data-pivot');
        if (!colPivot || colPivot === pivotId || pivotId === 'all') {{
          col.style.display = 'flex';
        }} else {{
          col.style.display = 'none';
        }}
      }});
    }}

    function toggleSwitch(el) {{
      el.classList.toggle('is-on');
    }}

    function setSlider(e, id, min, max) {{
      const rect = e.currentTarget.getBoundingClientRect();
      const pct = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
      const val = Math.round(min + pct * (max - min));
      const fill = document.getElementById('fill-' + id);
      const thumb = document.getElementById('thumb-' + id);
      const label = document.getElementById('val-' + id);
      if (fill) fill.style.width = (pct * 100) + '%';
      if (thumb) thumb.style.left = 'calc(' + (pct * 100) + '% - 7px)';
      if (label) label.innerText = val;
    }}

    function selectSegment(groupEl, btnEl) {{
      groupEl.querySelectorAll('button').forEach(b => {{
        b.className = 'py-2 text-xs font-bold cursor-pointer border border-current bg-black/20 hover:bg-black/40';
      }});
      btnEl.className = 'py-2 text-xs font-bold cursor-pointer border-2 border-white bg-white text-black font-black';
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
</html>"#,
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
        )
    }

    fn render_column(col: &MetroColumn, _col_num: usize) -> String {
        let mut params_html = String::new();
        for param in &col.parameters {
            params_html.push_str(&Self::render_parameter(param));
        }

        let footer_html = if col.footer_labels.len() >= 2 {
            format!(
                r#"<div class="mt-4 pt-3 border-t border-current/20 flex justify-between text-[11px] font-mono opacity-80">
                     <span>{}</span>
                     <span>{}</span>
                   </div>"#,
                col.footer_labels[0], col.footer_labels[1]
            )
        } else {
            String::new()
        };

        let pivot_id = col.pivot_class.map(|p| p.id_str()).unwrap_or("voice");

        format!(
            r#"
            <div class="metro-col-surface p-5 flex flex-col justify-between flex-shrink-0" data-pivot="{pivot_id}" style="--col-bg: {color}; --col-text: {text_color}; width: {width}px;">
              <div>
                <div class="flex justify-between items-baseline mb-4 border-b border-current/30 pb-2">
                  <h2 class="text-2xl font-light tracking-tight lowercase">{title}</h2>
                  <span class="text-xs font-mono font-bold uppercase opacity-80">{sub}</span>
                </div>
                <div class="space-y-4">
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
        match &param.widget {
            WidgetType::Slider { min, max, unit, .. } => {
                let default_val = param.default_value.as_i64().unwrap_or(*min);
                let pct = if *max > *min { ((default_val - *min) as f64 / (*max - *min) as f64 * 100.0) as i64 } else { 50 };
                let unit_str = unit.as_deref().unwrap_or("");

                format!(
                    r#"
                    <div>
                      <div class="flex justify-between text-xs font-bold mb-1">
                        <span>{name}</span>
                        <span class="font-mono text-sm font-black" id="val-{id}">{val}{unit}</span>
                      </div>
                      <div class="metro-slider-bar" onclick="setSlider(event, '{id}', {min}, {max})">
                        <div class="metro-slider-fill" id="fill-{id}" style="width: {pct}%;"></div>
                        <div class="metro-slider-thumb" id="thumb-{id}" style="left: calc({pct}% - 7px);"></div>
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
                )
            }
            WidgetType::Toggle { on_label, .. } => {
                let is_on = param.default_value.as_bool().unwrap_or(true);
                let active_class = if is_on { "is-on" } else { "" };
                format!(
                    r#"
                    <div class="flex items-center justify-between p-2.5 metro-card-panel">
                      <span class="text-xs font-bold">{name}</span>
                      <div class="flex items-center gap-2">
                        <div class="metro-toggle-box {active_class}" onclick="toggleSwitch(this)">
                          <div class="thumb"></div>
                        </div>
                        <span class="text-xs font-bold uppercase">{label}</span>
                      </div>
                    </div>
                    "#,
                    name = param.name,
                    active_class = active_class,
                    label = on_label,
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
                    let is_active = idx == default_idx;
                    let style = if is_active {
                        "border-2 border-white bg-white text-black font-black"
                    } else {
                        "border border-current bg-black/20 hover:bg-black/40"
                    };
                    format!(r#"<button class="py-2 text-xs font-bold cursor-pointer {style}" onclick="selectSegment(this.parentElement, this)">{opt}</button>"#)
                }).collect();

                format!(
                    r#"
                    <div>
                      <span class="text-xs font-bold uppercase tracking-wider block mb-2 opacity-90">{name}</span>
                      <div class="grid grid-cols-{count} gap-1">
                        {buttons}
                      </div>
                    </div>
                    "#,
                    name = param.name,
                    count = options.len().max(1),
                    buttons = buttons_html,
                )
            }
            WidgetType::StepSequencer { steps, tracks } => {
                let mut pads_html = String::new();
                for step in 1..=*steps {
                    let is_downbeat = step % 4 == 1;
                    let pad_style = if is_downbeat { "bg-white text-black font-black" } else { "bg-black/30 text-white font-bold" };
                    pads_html.push_str(&format!(
                        r#"<div class="p-2 border border-current text-center cursor-pointer {pad_style}">
                             <div class="text-[10px]">{step}</div>
                             <div class="h-6 mt-1 bg-current opacity-60"></div>
                           </div>"#
                    ));
                }

                format!(
                    r#"
                    <div class="p-3 metro-card-panel">
                      <div class="flex justify-between items-center mb-2">
                        <span class="text-xs font-bold uppercase">{name}</span>
                        <span class="text-[10px] font-mono opacity-80">{tracks}</span>
                      </div>
                      <div class="grid grid-cols-8 gap-1">
                        {pads}
                      </div>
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
                    <div class="p-3 metro-card-panel flex items-center justify-between cursor-pointer" style="border-top: 4px solid {led};">
                      <div>
                        <div class="text-sm font-bold">{name}</div>
                        <div class="text-[10px] font-mono opacity-80">{caption} · {state_txt}</div>
                      </div>
                      <div class="w-7 h-7 border-2 border-white flex items-center justify-center bg-black/50">
                        <div class="w-3 h-3" style="background-color: {led};"></div>
                      </div>
                    </div>
                    "#,
                    led = led_color,
                    name = param.name,
                    caption = caption,
                    state_txt = state_txt,
                )
            }
            WidgetType::FaderStrip { channel_num, min_db, max_db, .. } => {
                let default_db = param.default_value.as_i64().unwrap_or(0);
                let pct = if *max_db > *min_db {
                    ((default_db - *min_db) as f64 / (*max_db - *min_db) as f64 * 100.0).clamp(0.0, 100.0) as i64
                } else {
                    75
                };
                format!(
                    r#"
                    <div class="p-2.5 metro-card-panel flex items-center justify-between gap-3">
                      <span class="text-xs font-mono font-bold">CH {ch:02} · {name}</span>
                      <div class="flex-1 metro-slider-bar" onclick="setSlider(event, '{id}', {min}, {max})">
                        <div class="metro-slider-fill" id="fill-{id}" style="width: {pct}%;"></div>
                        <div class="metro-slider-thumb" id="thumb-{id}" style="left: calc({pct}% - 7px);"></div>
                      </div>
                      <span class="text-xs font-mono font-black" id="val-{id}">{val} dB</span>
                    </div>
                    "#,
                    ch = channel_num,
                    name = param.name,
                    id = param.id,
                    min = min_db,
                    max = max_db,
                    pct = pct,
                    val = default_db,
                )
            }
            WidgetType::ParametricEq { .. } => {
                format!(
                    r##"
                    <div class="p-3 metro-card-panel">
                      <div class="text-xs font-bold uppercase mb-2">{name}</div>
                      <svg viewBox="0 0 260 72" width="100%" height="72" style="background: rgba(0,0,0,0.35); display: block;">
                        <line x1="8" y1="36" x2="252" y2="36" stroke="rgba(255,255,255,0.35)" stroke-width="1" />
                        <polyline points="8,36 45,28 105,42 175,24 230,20 252,32" fill="none" stroke="#ffffff" stroke-width="2.5" />
                      </svg>
                    </div>
                    "##,
                    name = param.name,
                )
            }
            WidgetType::RoutingMatrix { topologies } => {
                let buttons_html: String = topologies.iter().enumerate().map(|(idx, opt)| {
                    let style = if idx == 0 {
                        "border-2 border-white bg-white text-black font-black"
                    } else {
                        "border border-current bg-black/20 hover:bg-black/40"
                    };
                    format!(r#"<button class="py-1.5 text-[11px] font-bold cursor-pointer {style}" onclick="selectSegment(this.parentElement, this)">{opt}</button>"#)
                }).collect();
                format!(
                    r#"
                    <div class="p-3 metro-card-panel space-y-2">
                      <div class="text-xs font-bold uppercase">{name}</div>
                      <div class="grid grid-cols-2 gap-1">{buttons}</div>
                    </div>
                    "#,
                    name = param.name,
                    buttons = buttons_html,
                )
            }
            _ => String::new(),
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
