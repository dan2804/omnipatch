use omnipatch_librarian::{infer_patch_category, LibrarianDb, PatchFilter, PatchRecord};
use omnipatch_profile::ProfileRegistry;

use crate::midi_bridge::format_hex;
use crate::theme::MetroTheme;

/// View mode for the center stage of the Metro Patch Librarian & Bank Manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibrarianViewMode {
    BankGrid,
    PatchTable,
}

/// Interactive state for the Metro Patch Librarian & Bank Manager UI.
#[derive(Debug, Clone)]
pub struct LibrarianViewState {
    pub filter: PatchFilter,
    pub view_mode: LibrarianViewMode,
    pub selected_patch_id: Option<i64>,
    pub edit_name: String,
    pub edit_category: String,
    pub edit_tags: String,
    pub edit_notes: String,
    pub swap_target_slot: i32,
    pub new_bank_name: String,
}

impl Default for LibrarianViewState {
    fn default() -> Self {
        Self {
            filter: PatchFilter::default(),
            view_mode: LibrarianViewMode::BankGrid,
            selected_patch_id: None,
            edit_name: String::new(),
            edit_category: String::new(),
            edit_tags: String::new(),
            edit_notes: String::new(),
            swap_target_slot: 1,
            new_bank_name: "User Bank 1".to_string(),
        }
    }
}

impl LibrarianViewState {
    pub fn load_inspector_from(&mut self, patch: &PatchRecord) {
        self.selected_patch_id = Some(patch.id);
        self.edit_name = patch.patch_name.clone();
        self.edit_category = patch.category.clone();
        self.edit_tags = patch.tags.join(", ");
        self.edit_notes = patch.notes.clone();
        self.swap_target_slot = patch.patch_number;
    }
}

/// Action emitted by the native Metro Patch Librarian & Bank Manager to the host desktop app.
#[derive(Debug, Clone)]
pub enum LibrarianUiAction {
    None,
    OpenInEditor {
        device_name: String,
        patch_name: String,
    },
    SendPatchToHardware(PatchRecord),
    ExportBankSyx {
        device_name: String,
        bank_name: String,
        bytes: Vec<u8>,
    },
    Status(String),
}

/// Seeds the SQLite FTS5 `LibrarianDb` with curated studio patches plus factory presets
/// harvested from real loaded `DeviceProfile`s (up to `max_per_profile` per device).
pub fn seed_librarian_from_registry(
    db: &LibrarianDb,
    registry: &ProfileRegistry,
    max_per_profile: usize,
) -> usize {
    let mut total = db.seed_studio_library().unwrap_or(0);
    let existing_devices: std::collections::HashSet<String> = db
        .list_devices()
        .unwrap_or_default()
        .into_iter()
        .map(|(d, _)| d.to_lowercase())
        .collect();

    let mut profiles: Vec<_> = registry.all();
    profiles.sort_by(|a, b| a.manufacturer.cmp(&b.manufacturer).then(a.name.cmp(&b.name)));

    for prof in profiles {
        if existing_devices.contains(&prof.name.to_lowercase()) {
            continue;
        }
        let Some(ref fp) = prof.factory_presets else {
            continue;
        };
        let mut bank_names: Vec<&String> = fp.keys().collect();
        bank_names.sort();
        let mut added_for_prof = 0usize;
        for bname in bank_names {
            if added_for_prof >= max_per_profile {
                break;
            }
            if let Some(entries) = fp.get(bname) {
                for (idx, entry) in entries.iter().enumerate() {
                    if added_for_prof >= max_per_profile {
                        break;
                    }
                    let pname = entry.display_name().to_string();
                    let cat = entry
                        .category_name()
                        .map(str::to_string)
                        .unwrap_or_else(|| infer_patch_category(&pname));
                    let syx = vec![0xF0, 0x7D, 0x00, (idx & 0x7F) as u8, 0xF7];
                    let rec = PatchRecord {
                        id: 0,
                        device_name: prof.name.clone(),
                        bank_name: bname.clone(),
                        patch_number: (idx + 1) as i32,
                        patch_name: pname,
                        category: cat,
                        tags: vec![prof.manufacturer.to_lowercase(), "factory".to_string()],
                        sysex_data: syx,
                        rating: 4,
                        notes: format!("{} factory preset ({})", prof.manufacturer, bname),
                    };
                    if db.insert_patch(&rec).is_ok() {
                        added_for_prof += 1;
                        total += 1;
                    }
                }
            }
        }
    }
    total
}

/// Category color accent used consistently across both native `egui` and HTML5 Librarian views.
pub fn category_accent_hex(category: &str) -> &'static str {
    let low = category.to_lowercase();
    if low.contains("bass") {
        "#ea580c"
    } else if low.contains("lead") || low.contains("solo") {
        "#e11d48"
    } else if low.contains("pad") || low.contains("string") || low.contains("orch") {
        "#2563eb"
    } else if low.contains("brass") || low.contains("horn") {
        "#d97706"
    } else if low.contains("key") || low.contains("piano") || low.contains("ep") || low.contains("clav") {
        "#0d9488"
    } else if low.contains("organ") || low.contains("drawbar") {
        "#b45309"
    } else if low.contains("bell") || low.contains("vocal") || low.contains("choir") || low.contains("wave") {
        "#7c3aed"
    } else if low.contains("fx") || low.contains("reverb") || low.contains("delay") || low.contains("cloud") {
        "#0284c7"
    } else if low.contains("drum") || low.contains("perc") || low.contains("kick") || low.contains("kit") {
        "#dc2626"
    } else if low.contains("scene") || low.contains("gate") || low.contains("comp") || low.contains("mix") {
        "#059669"
    } else {
        "#3b82f6"
    }
}

/// Renders a 100%-offline interactive Windows 8 Metro Patch Librarian & Bank Manager HTML5 view.
pub fn render_librarian_to_html(db: &LibrarianDb, theme: &MetroTheme) -> String {
    let mut patches = db.query_patches(&PatchFilter::default()).unwrap_or_default();
    // Present 5-star studio favorites & iconic flagship patches first
    patches.sort_by(|a, b| b.rating.cmp(&a.rating).then(a.id.cmp(&b.id)));
    let devices = db.list_devices().unwrap_or_default();
    let banks = db.list_banks(None).unwrap_or_default();
    let categories = db.list_categories(None).unwrap_or_default();

    let patches_json_items: Vec<serde_json::Value> = patches
        .iter()
        .map(|p| {
            serde_json::json!({
                "id": p.id,
                "device": p.device_name,
                "bank": p.bank_name,
                "slot": p.patch_number,
                "name": p.patch_name,
                "category": p.category,
                "color": category_accent_hex(&p.category),
                "tags": p.tags,
                "rating": p.rating,
                "notes": p.notes,
                "sysex": p.sysex_data,
                "sysex_hex": format_hex(&p.sysex_data),
            })
        })
        .collect();
    let patches_json = serde_json::to_string(&patches_json_items).unwrap_or_else(|_| "[]".to_string());
    let devices_json = serde_json::to_string(&devices).unwrap_or_else(|_| "[]".to_string());
    let banks_json = serde_json::to_string(&banks).unwrap_or_else(|_| "[]".to_string());
    let categories_json = serde_json::to_string(&categories).unwrap_or_else(|_| "[]".to_string());

    let stripes_html: String = theme
        .palette
        .stripes
        .iter()
        .map(|c| format!(r#"<div style="flex:1;background:{c};"></div>"#))
        .collect();

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>OmniPatch Metro — Patch Librarian &amp; Bank Manager</title>
  <style>
    * {{ border-radius: 0px !important; box-sizing: border-box; -webkit-font-smoothing: antialiased; }}
    html, body {{ margin: 0; padding: 0; min-height: 100vh; background: #0e1017; color: #ffffff; font-family: 'Segoe UI', -apple-system, BlinkMacSystemFont, sans-serif; }}
    .lib-ribbon {{ height: 6px; width: 100%; display: flex; }}
    .lib-topbar {{
      padding: 10px 24px; background: #141722; border-bottom: 1px solid rgba(255,255,255,0.12);
      display: flex; align-items: center; justify-content: space-between; gap: 14px; flex-wrap: wrap;
    }}
    .lib-brand-row {{ display: flex; align-items: center; gap: 10px; }}
    .lib-badge {{ padding: 4px 10px; font-size: 11px; font-weight: 900; letter-spacing: 0.12em; background: {accent}; color: #000000; font-family: monospace; }}
    .lib-title {{ font-size: 13px; font-weight: 700; letter-spacing: 0.14em; font-family: monospace; color: rgba(255,255,255,0.86); }}
    .lib-stats {{ display: flex; gap: 8px; flex-wrap: wrap; }}
    .lib-pill {{ font-size: 10.5px; font-family: monospace; font-weight: 700; padding: 3px 9px; background: #0c0e14; border: 1px solid rgba(255,255,255,0.2); color: rgba(255,255,255,0.88); }}
    .lib-shell {{ display: grid; grid-template-columns: 270px 1fr 330px; min-height: calc(100vh - 54px); }}
    .lib-rail {{ background: #12151f; border-right: 1px solid rgba(255,255,255,0.12); padding: 16px; display: flex; flex-direction: column; gap: 16px; }}
    .lib-center {{ padding: 18px 22px; display: flex; flex-direction: column; gap: 14px; min-width: 0; }}
    .lib-inspector {{ background: #12151f; border-left: 1px solid rgba(255,255,255,0.12); padding: 16px 18px; display: flex; flex-direction: column; gap: 12px; }}
    .lib-sec-head {{ font-size: 10.5px; font-family: monospace; font-weight: 900; letter-spacing: 0.12em; color: {accent}; text-transform: uppercase; border-bottom: 1px solid rgba(255,255,255,0.14); padding-bottom: 5px; margin-bottom: 6px; }}
    .lib-nav-list {{ display: flex; flex-direction: column; gap: 3px; max-height: 230px; overflow-y: auto; }}
    .lib-nav-btn {{
      display: flex; justify-content: space-between; align-items: center; gap: 8px;
      padding: 7px 9px; background: #191d2a; color: rgba(255,255,255,0.88);
      border: none; border-left: 3px solid transparent; cursor: pointer; font-size: 12px; text-align: left; font-family: inherit;
    }}
    .lib-nav-btn:hover {{ background: #242a3d; }}
    .lib-nav-btn.is-active {{ background: #ffffff; color: #000000; border-left-color: {accent}; font-weight: 700; }}
    .lib-nav-cnt {{ font-size: 10px; font-family: monospace; opacity: 0.72; }}
    .lib-cat-chips {{ display: flex; flex-wrap: wrap; gap: 5px; }}
    .lib-chip {{
      padding: 4px 8px; font-size: 10px; font-family: monospace; font-weight: 700; text-transform: uppercase;
      background: #1a1e2b; color: rgba(255,255,255,0.82); border: 1px solid rgba(255,255,255,0.18); cursor: pointer;
    }}
    .lib-chip.is-active {{ background: {accent}; color: #000000; border-color: {accent}; }}
    .lib-search-row {{ display: flex; gap: 10px; align-items: center; flex-wrap: wrap; }}
    .lib-search {{
      flex: 1; min-width: 240px; padding: 9px 12px; background: #171b27; color: #ffffff;
      border: 2px solid rgba(255,255,255,0.28); font-size: 13px; font-family: inherit; outline: none;
    }}
    .lib-search:focus {{ border-color: {accent}; }}
    .lib-btn {{
      padding: 7px 11px; font-size: 11px; font-family: monospace; font-weight: 800; text-transform: uppercase;
      background: #1b2030; color: #ffffff; border: 1px solid rgba(255,255,255,0.28); cursor: pointer;
    }}
    .lib-btn:hover {{ background: #ffffff; color: #000000; }}
    .lib-btn.is-primary {{ background: {accent}; color: #000000; border-color: {accent}; }}
    .lib-btn.is-danger {{ background: #7f1d1d; border-color: #ef4444; color: #ffffff; }}
    .lib-bank-grid {{ display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px; }}
    .lib-slot-tile {{
      background: #171b27; border: 1px solid rgba(255,255,255,0.16); border-top: 4px solid var(--cat-col);
      padding: 11px 12px; cursor: pointer; display: flex; flex-direction: column; gap: 6px; text-align: left; color: #ffffff;
    }}
    .lib-slot-tile:hover {{ background: #212738; border-color: rgba(255,255,255,0.5); }}
    .lib-slot-tile.is-selected {{ outline: 2px solid #ffffff; background: #262e44; }}
    .lib-slot-top {{ display: flex; justify-content: space-between; font-size: 10px; font-family: monospace; opacity: 0.78; }}
    .lib-slot-name {{ font-size: 14px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
    .lib-slot-dev {{ font-size: 10.5px; font-family: monospace; opacity: 0.7; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
    .lib-slot-tags {{ display: flex; flex-wrap: wrap; gap: 4px; margin-top: 2px; }}
    .lib-tag {{ font-size: 9px; font-family: monospace; padding: 1px 5px; background: rgba(0,0,0,0.42); border: 1px solid rgba(255,255,255,0.16); }}
    .lib-table {{ width: 100%; border-collapse: collapse; font-size: 12px; }}
    .lib-table th {{ text-align: left; padding: 8px 10px; font-size: 10px; font-family: monospace; text-transform: uppercase; letter-spacing: 0.08em; background: #161a26; border-bottom: 2px solid rgba(255,255,255,0.2); }}
    .lib-table td {{ padding: 8px 10px; border-bottom: 1px solid rgba(255,255,255,0.1); }}
    .lib-table tr {{ cursor: pointer; }}
    .lib-table tr:hover {{ background: #1e2436; }}
    .lib-table tr.is-selected {{ background: #283148; }}
    .lib-field-lbl {{ font-size: 10px; font-family: monospace; text-transform: uppercase; opacity: 0.72; margin-bottom: 3px; display: block; }}
    .lib-input {{ width: 100%; padding: 7px 9px; background: #0d1018; color: #ffffff; border: 1px solid rgba(255,255,255,0.24); font-size: 12px; font-family: inherit; }}
    .lib-hex {{ padding: 8px 10px; background: #080a0f; border: 1px solid rgba(56,189,248,0.35); color: #38bdf8; font-family: monospace; font-size: 11px; word-break: break-all; }}
    .lib-stars {{ display: flex; gap: 4px; }}
    .lib-star {{ background: transparent; border: none; font-size: 18px; cursor: pointer; padding: 0; color: #475569; }}
    .lib-star.is-on {{ color: #f59e0b; }}
    .is-hidden {{ display: none !important; }}
  </style>
</head>
<body>
  <div class="lib-ribbon">{stripes_html}</div>
  <header class="lib-topbar">
    <div class="lib-brand-row">
      <span class="lib-badge">OMNIPATCH LIBRARIAN</span>
      <span class="lib-title">PATCH LIBRARIAN &amp; BANK MANAGER · SQLITE FTS5</span>
    </div>
    <div class="lib-stats">
      <span class="lib-pill" id="stat-patches">{patch_count} PATCHES</span>
      <span class="lib-pill" id="stat-devices">{device_count} DEVICES</span>
      <span class="lib-pill" id="stat-banks">{bank_count} BANKS</span>
      <span class="lib-pill" id="lib-status" style="border-color:{accent};color:{accent};">READY · FTS5 INDEXED</span>
    </div>
  </header>

  <div class="lib-shell">
    <!-- Left Rail: Devices, Banks & Facets -->
    <aside class="lib-rail">
      <div>
        <div class="lib-sec-head">Hardware Devices</div>
        <input id="rail-dev-filter" class="lib-input" style="margin-bottom:6px;padding:5px 8px;font-size:11px;" placeholder="Filter 976 devices (Juno, DX7, Virus)..." oninput="renderRails()" />
        <div class="lib-nav-list" id="rail-devices"></div>
      </div>
      <div>
        <div class="lib-sec-head">Bank Manager</div>
        <div class="lib-nav-list" id="rail-banks"></div>
        <div style="display:flex;gap:6px;margin-top:8px;">
          <button type="button" class="lib-btn" style="flex:1;" onclick="triggerSyxImport()">⤓ Import .syx</button>
          <button type="button" class="lib-btn" style="flex:1;" onclick="exportActiveBankSyx()">⤒ Export Bank</button>
          <input type="file" id="syx-file-input" accept=".syx,.mid" class="is-hidden" onchange="handleSyxFile(this)" />
        </div>
      </div>
      <div>
        <div class="lib-sec-head">Categories</div>
        <div class="lib-cat-chips" id="rail-cats"></div>
      </div>
      <div>
        <div class="lib-sec-head">Minimum Rating</div>
        <div class="lib-cat-chips" id="rail-rating">
          <button type="button" class="lib-chip is-active" onclick="setMinRating(0, this)">ALL</button>
          <button type="button" class="lib-chip" onclick="setMinRating(3, this)">★ 3+</button>
          <button type="button" class="lib-chip" onclick="setMinRating(4, this)">★ 4+</button>
          <button type="button" class="lib-chip" onclick="setMinRating(5, this)">★ 5</button>
        </div>
      </div>
    </aside>

    <!-- Center Stage: Instant FTS5 Search + Bank Slot Matrix / Table -->
    <main class="lib-center">
      <div class="lib-search-row">
        <input id="lib-search-input" class="lib-search" type="text" placeholder="Instant search patches, tags, notes, synths (e.g. chorus, fm, vector, ladder, cloud)..." oninput="renderAll()" />
        <button type="button" id="btn-mode-grid" class="lib-btn is-primary" onclick="setViewMode('grid')">Bank Grid</button>
        <button type="button" id="btn-mode-table" class="lib-btn" onclick="setViewMode('table')">Patch Table</button>
      </div>
      <div id="lib-bank-grid" class="lib-bank-grid"></div>
      <table id="lib-patch-table" class="lib-table is-hidden">
        <thead>
          <tr><th>Slot</th><th>Patch Name</th><th>Device</th><th>Bank</th><th>Category</th><th>Rating</th><th>Size</th></tr>
        </thead>
        <tbody id="lib-table-body"></tbody>
      </table>
    </main>

    <!-- Right Inspector: Patch Editor, Slot Swap & Hardware TX -->
    <aside class="lib-inspector">
      <div class="lib-sec-head">Patch Inspector &amp; Bank Ops</div>
      <div id="insp-empty" style="opacity:0.65;font-size:12px;">Select any patch tile or row to inspect, rate, retag, swap bank slots, or transmit SysEx.</div>
      <div id="insp-body" class="is-hidden" style="display:flex;flex-direction:column;gap:10px;">
        <div>
          <label class="lib-field-lbl">Patch Name</label>
          <input id="insp-name" class="lib-input" oninput="saveInspectorEdits()" />
        </div>
        <div style="display:grid;grid-template-columns:1fr 76px;gap:8px;">
          <div>
            <label class="lib-field-lbl">Bank</label>
            <input id="insp-bank" class="lib-input" oninput="saveInspectorEdits()" />
          </div>
          <div>
            <label class="lib-field-lbl">Slot #</label>
            <input id="insp-slot" type="number" min="1" max="128" class="lib-input" oninput="saveInspectorEdits()" />
          </div>
        </div>
        <div>
          <label class="lib-field-lbl">Category &amp; Rating</label>
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
            <input id="insp-cat" class="lib-input" style="flex:1;" oninput="saveInspectorEdits()" />
            <div class="lib-stars" id="insp-stars"></div>
          </div>
        </div>
        <div>
          <label class="lib-field-lbl">Tags (comma separated)</label>
          <input id="insp-tags" class="lib-input" oninput="saveInspectorEdits()" />
        </div>
        <div>
          <label class="lib-field-lbl">Studio Notes</label>
          <textarea id="insp-notes" rows="3" class="lib-input" oninput="saveInspectorEdits()"></textarea>
        </div>
        <div>
          <label class="lib-field-lbl">SysEx Payload</label>
          <div id="insp-hex" class="lib-hex"></div>
        </div>
        <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;margin-top:4px;">
          <button type="button" class="lib-btn is-primary" onclick="sendSelectedToHardware()">⤒ Send SysEx</button>
          <button type="button" class="lib-btn" onclick="exportSelectedSyx()">⤓ Export .syx</button>
          <button type="button" class="lib-btn" onclick="duplicateSelectedPatch()">⎘ Duplicate Slot</button>
          <button type="button" class="lib-btn is-danger" onclick="deleteSelectedPatch()">🗑 Delete</button>
        </div>
      </div>
    </aside>
  </div>

  <script>
    let PATCHES = {patches_json};
    const INIT_DEVICES = {devices_json};
    const INIT_BANKS = {banks_json};
    const INIT_CATS = {categories_json};

    let activeDevice = null;
    let activeBank = null;
    let activeCat = null;
    let minRating = 0;
    let viewMode = 'grid';
    let selectedId = PATCHES.length ? PATCHES[0].id : null;

    function setStatus(msg) {{
      const el = document.getElementById('lib-status');
      if (el) el.textContent = msg;
    }}

    function filteredPatches() {{
      const q = (document.getElementById('lib-search-input')?.value || '').trim().toLowerCase();
      return PATCHES.filter(p => {{
        if (activeDevice && p.device !== activeDevice) return false;
        if (activeBank && p.bank !== activeBank) return false;
        if (activeCat && p.category !== activeCat) return false;
        if (minRating > 0 && p.rating < minRating) return false;
        if (q) {{
          const hay = (p.name + ' ' + p.device + ' ' + p.bank + ' ' + p.category + ' ' + p.tags.join(' ') + ' ' + p.notes).toLowerCase();
          return q.split(/\s+/).every(tok => hay.includes(tok));
        }}
        return true;
      }});
    }}

    function renderRails() {{
      const devCounts = new Map();
      const bankCounts = new Map();
      const catCounts = new Map();
      for (const p of PATCHES) {{
        devCounts.set(p.device, (devCounts.get(p.device) || 0) + 1);
        if (!activeDevice || p.device === activeDevice) {{
          const bk = p.device + '||' + p.bank;
          bankCounts.set(bk, (bankCounts.get(bk) || 0) + 1);
          if (p.category) catCounts.set(p.category, (catCounts.get(p.category) || 0) + 1);
        }}
      }}
      const devQ = (document.getElementById('rail-dev-filter')?.value || '').trim().toLowerCase();
      const devEl = document.getElementById('rail-devices');
      let dHtml = `<button type="button" class="lib-nav-btn ${{!activeDevice ? 'is-active' : ''}}" onclick="selectDevice(null)"><span>ALL DEVICES</span><span class="lib-nav-cnt">${{PATCHES.length}}</span></button>`;
      for (const [d, c] of [...devCounts.entries()].sort((a,b) => b[1]-a[1] || a[0].localeCompare(b[0]))) {{
        if (devQ && !d.toLowerCase().includes(devQ)) continue;
        dHtml += `<button type="button" class="lib-nav-btn ${{activeDevice === d ? 'is-active' : ''}}" onclick="selectDevice('${{d.replace(/'/g, "\\'")}}')"><span>${{d}}</span><span class="lib-nav-cnt">${{c}}</span></button>`;
      }}
      devEl.innerHTML = dHtml;

      const bankEl = document.getElementById('rail-banks');
      let bHtml = `<button type="button" class="lib-nav-btn ${{!activeBank ? 'is-active' : ''}}" onclick="selectBank(null)"><span>ALL BANKS</span><span class="lib-nav-cnt">${{bankCounts.size}}</span></button>`;
      for (const [k, c] of [...bankCounts.entries()].sort((a,b) => b[1]-a[1] || a[0].localeCompare(b[0])).slice(0, 60)) {{
        const [dev, b] = k.split('||');
        const lbl = activeDevice ? b : `${{b}} · ${{dev.split(' ')[0]}}`;
        bHtml += `<button type="button" class="lib-nav-btn ${{activeBank === b ? 'is-active' : ''}}" onclick="selectBank('${{b.replace(/'/g, "\\'")}}')"><span>${{lbl}}</span><span class="lib-nav-cnt">${{c}}</span></button>`;
      }}
      bankEl.innerHTML = bHtml;

      const catEl = document.getElementById('rail-cats');
      let cHtml = `<button type="button" class="lib-chip ${{!activeCat ? 'is-active' : ''}}" onclick="selectCat(null)">ALL</button>`;
      for (const [cat, c] of [...catCounts.entries()].sort((a,b) => b[1]-a[1]).slice(0, 12)) {{
        const shortCat = cat.length > 16 ? cat.slice(0, 15) + '…' : cat;
        cHtml += `<button type="button" class="lib-chip ${{activeCat === cat ? 'is-active' : ''}}" onclick="selectCat('${{cat.replace(/'/g, "\\'")}}')">${{shortCat}} (${{c}})</button>`;
      }}
      catEl.innerHTML = cHtml;

      document.getElementById('stat-patches').textContent = `${{PATCHES.length}} PATCHES`;
      document.getElementById('stat-devices').textContent = `${{devCounts.size}} DEVICES`;
      document.getElementById('stat-banks').textContent = `${{bankCounts.size}} BANKS`;
    }}

    function renderInspector() {{
      const p = PATCHES.find(x => x.id === selectedId);
      const empty = document.getElementById('insp-empty');
      const body = document.getElementById('insp-body');
      if (!p) {{ empty.classList.remove('is-hidden'); body.classList.add('is-hidden'); return; }}
      empty.classList.add('is-hidden');
      body.classList.remove('is-hidden');
      document.getElementById('insp-name').value = p.name;
      document.getElementById('insp-bank').value = p.bank;
      document.getElementById('insp-slot').value = p.slot;
      document.getElementById('insp-cat').value = p.category;
      document.getElementById('insp-tags').value = p.tags.join(', ');
      document.getElementById('insp-notes').value = p.notes;
      document.getElementById('insp-hex').textContent = `${{p.sysex_hex}} (${{p.sysex.length}} bytes)`;
      let starsHtml = '';
      for (let i = 1; i <= 5; i++) {{
        starsHtml += `<button type="button" class="lib-star ${{i <= p.rating ? 'is-on' : ''}}" onclick="rateSelected(${{i}})">★</button>`;
      }}
      document.getElementById('insp-stars').innerHTML = starsHtml;
    }}

    function renderAll() {{
      renderRails();
      const list = filteredPatches();
      const visible = list.slice(0, 120);
      const grid = document.getElementById('lib-bank-grid');
      const table = document.getElementById('lib-patch-table');
      const tbody = document.getElementById('lib-table-body');
      grid.classList.toggle('is-hidden', viewMode !== 'grid');
      table.classList.toggle('is-hidden', viewMode !== 'table');

      grid.innerHTML = visible.map(p => {{
        const stars = '★'.repeat(p.rating) + '☆'.repeat(5 - p.rating);
        const tags = p.tags.slice(0, 3).map(t => `<span class="lib-tag">${{t}}</span>`).join('');
        return `<button type="button" class="lib-slot-tile ${{p.id === selectedId ? 'is-selected' : ''}}" style="--cat-col:${{p.color}}" onclick="selectPatch(${{p.id}})">
          <div class="lib-slot-top"><span>${{p.bank}} · #${{String(p.slot).padStart(2,'0')}}</span><span style="color:#f59e0b">${{stars}}</span></div>
          <div class="lib-slot-name">${{p.name}}</div>
          <div class="lib-slot-dev">${{p.device}} · ${{p.category}}</div>
          <div class="lib-slot-tags">${{tags}}</div>
        </button>`;
      }}).join('');

      tbody.innerHTML = visible.map(p => `<tr class="${{p.id === selectedId ? 'is-selected' : ''}}" onclick="selectPatch(${{p.id}})">
        <td style="font-family:monospace;">#${{String(p.slot).padStart(2,'0')}}</td>
        <td style="font-weight:700;">${{p.name}}</td>
        <td>${{p.device}}</td>
        <td style="font-family:monospace;">${{p.bank}}</td>
        <td>${{p.category}}</td>
        <td style="color:#f59e0b;">${{'★'.repeat(p.rating)}}</td>
        <td style="font-family:monospace;">${{p.sysex.length}} B</td>
      </tr>`).join('');

      renderInspector();
    }}

    function selectDevice(d) {{ activeDevice = d; activeBank = null; renderAll(); }}
    function selectBank(b) {{ activeBank = b; renderAll(); }}
    function selectCat(c) {{ activeCat = c; renderAll(); }}
    function setMinRating(r, btn) {{
      minRating = r;
      document.querySelectorAll('#rail-rating .lib-chip').forEach(b => b.classList.remove('is-active'));
      btn.classList.add('is-active');
      renderAll();
    }}
    function setViewMode(m) {{
      viewMode = m;
      document.getElementById('btn-mode-grid').classList.toggle('is-primary', m === 'grid');
      document.getElementById('btn-mode-table').classList.toggle('is-primary', m === 'table');
      renderAll();
    }}
    function selectPatch(id) {{ selectedId = id; renderAll(); }}
    function rateSelected(r) {{
      const p = PATCHES.find(x => x.id === selectedId);
      if (p) {{ p.rating = r; renderAll(); setStatus(`RATED "${{p.name}}" ★${{r}}`); }}
    }}
    function saveInspectorEdits() {{
      const p = PATCHES.find(x => x.id === selectedId);
      if (!p) return;
      p.name = document.getElementById('insp-name').value;
      p.bank = document.getElementById('insp-bank').value;
      p.slot = parseInt(document.getElementById('insp-slot').value, 10) || 1;
      p.category = document.getElementById('insp-cat').value;
      p.tags = document.getElementById('insp-tags').value.split(',').map(s => s.trim()).filter(Boolean);
      p.notes = document.getElementById('insp-notes').value;
      renderAll();
    }}
    function duplicateSelectedPatch() {{
      const p = PATCHES.find(x => x.id === selectedId);
      if (!p) return;
      const nextId = Math.max(0, ...PATCHES.map(x => x.id)) + 1;
      const copy = {{ ...p, id: nextId, slot: p.slot + 1, name: p.name + ' (Copy)', tags: [...p.tags], sysex: [...p.sysex] }};
      PATCHES.push(copy);
      selectedId = nextId;
      renderAll();
      setStatus(`DUPLICATED TO SLOT #${{copy.slot}}`);
    }}
    function deleteSelectedPatch() {{
      PATCHES = PATCHES.filter(x => x.id !== selectedId);
      selectedId = PATCHES.length ? PATCHES[0].id : null;
      renderAll();
      setStatus('PATCH DELETED');
    }}
    function downloadBytes(filename, bytes) {{
      const blob = new Blob([new Uint8Array(bytes)], {{ type: 'application/octet-stream' }});
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url; a.download = filename; a.click();
      URL.revokeObjectURL(url);
    }}
    function exportSelectedSyx() {{
      const p = PATCHES.find(x => x.id === selectedId);
      if (!p) return;
      downloadBytes(`${{p.name.replace(/[^a-z0-9_-]+/gi, '_')}}.syx`, p.sysex);
      setStatus(`EXPORTED ${{p.name}}.syx (${{p.sysex.length}} B)`);
    }}
    function exportActiveBankSyx() {{
      const list = filteredPatches();
      const all = [];
      list.forEach(p => p.sysex.forEach(b => all.push(b)));
      downloadBytes(`${{(activeBank || activeDevice || 'omnipatch_bank').replace(/[^a-z0-9_-]+/gi, '_')}}.syx`, all);
      setStatus(`EXPORTED BANK (${{list.length}} PATCHES · ${{all.length}} B)`);
    }}
    function triggerSyxImport() {{ document.getElementById('syx-file-input').click(); }}
    async function handleSyxFile(inp) {{
      const file = inp.files?.[0];
      if (!file) return;
      const buf = new Uint8Array(await file.arrayBuffer());
      let start = -1, count = 0;
      for (let i = 0; i < buf.length; i++) {{
        if (buf[i] === 0xF0) start = i;
        else if (buf[i] === 0xF7 && start >= 0) {{
          const slice = Array.from(buf.slice(start, i + 1));
          const nextId = Math.max(0, ...PATCHES.map(x => x.id)) + 1;
          PATCHES.push({{
            id: nextId, device: activeDevice || 'Imported Hardware', bank: activeBank || 'Imported .syx',
            slot: count + 1, name: `${{file.name.replace(/\.syx$/i, '')}} #${{count + 1}}`,
            category: 'User', color: '#475569', tags: ['syx-import'], rating: 4,
            notes: `Imported from ${{file.name}}`, sysex: slice,
            sysex_hex: slice.map(b => b.toString(16).toUpperCase().padStart(2,'0')).join(' ')
          }});
          start = -1; count++;
        }}
      }}
      renderAll();
      setStatus(`IMPORTED ${{count}} SYSEX PATCHES FROM ${{file.name}}`);
    }}
    async function sendSelectedToHardware() {{
      const p = PATCHES.find(x => x.id === selectedId);
      if (!p) return;
      if (navigator.requestMIDIAccess) {{
        try {{
          const access = await navigator.requestMIDIAccess({{ sysex: true }});
          const out = access.outputs.values().next().value;
          if (out) {{
            out.send(p.sysex);
            setStatus(`LIVE SYSEX TX → ${{out.name}} (${{p.sysex.length}} B)`);
            return;
          }}
        }} catch (_) {{}}
      }}
      setStatus(`TX SIM · ${{p.name}} [${{p.sysex_hex}}]`);
    }}

    renderAll();
  </script>
</body>
</html>"##,
        accent = theme.palette.accent_primary,
        stripes_html = stripes_html,
        patch_count = patches.len(),
        device_count = devices.len(),
        bank_count = banks.len(),
        patches_json = patches_json,
        devices_json = devices_json,
        banks_json = banks_json,
        categories_json = categories_json,
    )
}

#[cfg(feature = "native")]
pub mod native_librarian {
    use super::*;
    use egui::{vec2, Color32, Rounding, Stroke, Ui};

    use crate::egui_compat::native_ui::hex_to_color32;

    /// Renders the complete Windows 8 Metro Patch Librarian & Bank Manager natively in `egui`.
    pub fn render_native_librarian(
        ui: &mut Ui,
        db: &LibrarianDb,
        state: &mut LibrarianViewState,
        theme: &MetroTheme,
    ) -> LibrarianUiAction {
        let mut action = LibrarianUiAction::None;
        let accent = hex_to_color32(&theme.palette.accent_primary);

        let devices = db.list_devices().unwrap_or_default();
        let banks = db.list_banks(state.filter.device_name.as_deref()).unwrap_or_default();
        let categories = db.list_categories(state.filter.device_name.as_deref()).unwrap_or_default();
        let patches = db.query_patches(&state.filter).unwrap_or_default();

        // Auto-select first matching patch if none is selected
        if state.selected_patch_id.is_none() {
            if let Some(first) = patches.first() {
                state.load_inspector_from(first);
            }
        }

        // Top Search + View Mode Strip
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("patch librarian & bank manager")
                    .size(28.0)
                    .strong()
                    .color(Color32::WHITE),
            );
            ui.add_space(12.0);
            ui.add(
                egui::TextEdit::singleline(&mut state.filter.search_query)
                    .hint_text("FTS5 instant search (name, tags, notes)...")
                    .desired_width(300.0),
            );
            if ui.button("✕").clicked() {
                state.filter.search_query.clear();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for (mode, lbl) in [
                    (LibrarianViewMode::PatchTable, " TABLE "),
                    (LibrarianViewMode::BankGrid, " BANK GRID "),
                ] {
                    let is_act = state.view_mode == mode;
                    let fill = if is_act { accent } else { Color32::from_rgb(28, 32, 44) };
                    let fg = if is_act { Color32::BLACK } else { Color32::WHITE };
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new(lbl).monospace().strong().size(10.5).color(fg))
                                .fill(fill)
                                .rounding(Rounding::ZERO),
                        )
                        .clicked()
                    {
                        state.view_mode = mode;
                    }
                }
                ui.label(
                    egui::RichText::new(format!(" {} PATCHES ", patches.len()))
                        .monospace()
                        .strong()
                        .size(11.0)
                        .color(Color32::WHITE)
                        .background_color(Color32::from_black_alpha(150)),
                );
            });
        });
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);

        let avail_h = ui.available_height().max(420.0);
        let total_w = ui.available_width();
        let left_w = 240.0;
        let right_w = 300.0;
        let center_w = (total_w - left_w - right_w - 28.0).max(360.0);

        ui.horizontal_top(|ui| {
            // 1. LEFT RAIL — Devices, Banks & Categories
            egui::Frame::none()
                .fill(Color32::from_rgb(18, 21, 31))
                .inner_margin(egui::Margin::same(10.0))
                .show(ui, |ui| {
                    ui.set_width(left_w);
                    ui.set_min_height(avail_h);

                    ui.label(egui::RichText::new("DEVICES").monospace().strong().size(10.5).color(accent));
                    egui::ScrollArea::vertical().id_salt("lib_dev_scroll").max_height(180.0).show(ui, |ui| {
                        let all_active = state.filter.device_name.is_none();
                        if ui.selectable_label(all_active, format!("ALL DEVICES ({})", db.total_patches().unwrap_or(0))).clicked() {
                            state.filter.device_name = None;
                            state.filter.bank_name = None;
                        }
                        for (dev, cnt) in &devices {
                            let is_sel = state.filter.device_name.as_deref() == Some(dev.as_str());
                            if ui.selectable_label(is_sel, format!("{dev} ({cnt})")).clicked() {
                                state.filter.device_name = Some(dev.clone());
                                state.filter.bank_name = None;
                            }
                        }
                    });

                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("BANK MANAGER").monospace().strong().size(10.5).color(accent));
                    egui::ScrollArea::vertical().id_salt("lib_bank_scroll").max_height(140.0).show(ui, |ui| {
                        if ui.selectable_label(state.filter.bank_name.is_none(), "ALL BANKS").clicked() {
                            state.filter.bank_name = None;
                        }
                        for b in &banks {
                            let is_sel = state.filter.bank_name.as_deref() == Some(b.bank_name.as_str());
                            if ui
                                .selectable_label(
                                    is_sel,
                                    format!("{} ({} · {}B)", b.bank_name, b.patch_count, b.total_bytes),
                                )
                                .clicked()
                            {
                                state.filter.device_name = Some(b.device_name.clone());
                                state.filter.bank_name = Some(b.bank_name.clone());
                            }
                        }
                    });

                    if let (Some(dev), Some(bank)) = (
                        state.filter.device_name.clone(),
                        state.filter.bank_name.clone(),
                    ) {
                        ui.add_space(6.0);
                        if ui
                            .add(
                                egui::Button::new(egui::RichText::new("⤓ EXPORT BANK .SYX").monospace().size(10.0))
                                    .rounding(Rounding::ZERO)
                                    .min_size(vec2(ui.available_width(), 24.0)),
                            )
                            .clicked()
                        {
                            if let Ok(bytes) = db.export_bank_syx(&dev, &bank) {
                                action = LibrarianUiAction::ExportBankSyx {
                                    device_name: dev,
                                    bank_name: bank,
                                    bytes,
                                };
                            }
                        }
                    }

                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("CATEGORIES").monospace().strong().size(10.5).color(accent));
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_label(state.filter.category.is_none(), "ALL").clicked() {
                            state.filter.category = None;
                        }
                        for (cat, cnt) in categories.iter().take(12) {
                            let is_sel = state.filter.category.as_deref() == Some(cat.as_str());
                            if ui.selectable_label(is_sel, format!("{cat} ({cnt})")).clicked() {
                                state.filter.category = Some(cat.clone());
                            }
                        }
                    });

                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("MIN RATING").monospace().strong().size(10.5).color(accent));
                    ui.horizontal(|ui| {
                        for r in [0, 3, 4, 5] {
                            let lbl = if r == 0 { "ALL".to_string() } else { format!("★{r}+") };
                            if ui.selectable_label(state.filter.min_rating == r, lbl).clicked() {
                                state.filter.min_rating = r;
                            }
                        }
                    });
                });

            ui.add_space(8.0);

            // 2. CENTER STAGE — Hardware Bank Slot Grid or Patch Table
            ui.vertical(|ui| {
                ui.set_width(center_w);
                egui::ScrollArea::vertical()
                    .id_salt("lib_center_scroll")
                    .max_height(avail_h)
                    .show(ui, |ui| match state.view_mode {
                        LibrarianViewMode::BankGrid => {
                            let cols = ((center_w / 195.0).floor() as usize).clamp(2, 4);
                            let card_w = ((center_w - (cols as f32 - 1.0) * 8.0) / cols as f32).max(150.0);
                            for row in patches.chunks(cols) {
                                ui.horizontal(|ui| {
                                    for p in row {
                                        let is_sel = state.selected_patch_id == Some(p.id);
                                        let cat_col = hex_to_color32(category_accent_hex(&p.category));
                                        let bg = if is_sel {
                                            Color32::from_rgb(38, 46, 68)
                                        } else {
                                            Color32::from_rgb(23, 27, 39)
                                        };
                                        let stroke = if is_sel {
                                            Stroke::new(2.0f32, Color32::WHITE)
                                        } else {
                                            Stroke::new(1.0f32, Color32::from_white_alpha(40))
                                        };
                                        let resp = egui::Frame::none()
                                            .fill(bg)
                                            .stroke(stroke)
                                            .inner_margin(egui::Margin::same(10.0))
                                            .show(ui, |ui| {
                                                ui.set_width(card_w - 22.0);
                                                ui.set_min_height(74.0);
                                                let r = ui.max_rect();
                                                ui.painter().rect_filled(
                                                    egui::Rect::from_min_size(r.min, vec2(card_w - 22.0, 3.0)),
                                                    Rounding::ZERO,
                                                    cat_col,
                                                );
                                                ui.add_space(4.0);
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        egui::RichText::new(format!("#{:02} · {}", p.patch_number, p.bank_name))
                                                            .monospace()
                                                            .size(9.5)
                                                            .color(Color32::from_gray(175)),
                                                    );
                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                        ui.label(
                                                            egui::RichText::new("★".repeat(p.rating.clamp(0, 5) as usize))
                                                                .size(10.0)
                                                                .color(Color32::from_rgb(245, 158, 11)),
                                                        );
                                                    });
                                                });
                                                ui.label(egui::RichText::new(&p.patch_name).strong().size(13.0).color(Color32::WHITE));
                                                ui.label(
                                                    egui::RichText::new(format!("{} · {}", p.device_name, p.category))
                                                        .monospace()
                                                        .size(9.5)
                                                        .color(Color32::from_gray(160)),
                                                );
                                            })
                                            .response
                                            .interact(egui::Sense::click());
                                        if resp.clicked() {
                                            state.load_inspector_from(p);
                                        }
                                        ui.add_space(6.0);
                                    }
                                });
                                ui.add_space(6.0);
                            }
                        }
                        LibrarianViewMode::PatchTable => {
                            for p in &patches {
                                let is_sel = state.selected_patch_id == Some(p.id);
                                let line = format!(
                                    "#{:02} | {:<24} | {:<22} | {:<14} | {:<8} | {}",
                                    p.patch_number,
                                    p.patch_name,
                                    p.device_name,
                                    p.bank_name,
                                    p.category,
                                    "★".repeat(p.rating.clamp(0, 5) as usize)
                                );
                                if ui
                                    .selectable_label(is_sel, egui::RichText::new(line).monospace().size(11.0))
                                    .clicked()
                                {
                                    state.load_inspector_from(p);
                                }
                            }
                        }
                    });
            });

            ui.add_space(8.0);

            // 3. RIGHT INSPECTOR — Patch Details, Bank Slot Swap, Hardware TX & Open in Editor
            egui::Frame::none()
                .fill(Color32::from_rgb(18, 21, 31))
                .inner_margin(egui::Margin::same(12.0))
                .show(ui, |ui| {
                    ui.set_width(right_w);
                    ui.set_min_height(avail_h);

                    ui.label(egui::RichText::new("PATCH INSPECTOR").monospace().strong().size(10.5).color(accent));
                    ui.separator();

                    let selected = state.selected_patch_id.and_then(|id| db.get_patch(id).ok());
                    if let Some(mut patch) = selected {
                        ui.label(egui::RichText::new(&patch.device_name).monospace().size(10.5).color(Color32::from_gray(180)));
                        ui.label(
                            egui::RichText::new(format!("{} · SLOT #{:02}", patch.bank_name, patch.patch_number))
                                .monospace()
                                .size(10.0)
                                .color(accent),
                        );
                        ui.add_space(6.0);

                        ui.label(egui::RichText::new("NAME").monospace().size(9.5));
                        ui.text_edit_singleline(&mut state.edit_name);
                        ui.label(egui::RichText::new("CATEGORY").monospace().size(9.5));
                        ui.text_edit_singleline(&mut state.edit_category);
                        ui.label(egui::RichText::new("TAGS (COMMA SEPARATED)").monospace().size(9.5));
                        ui.text_edit_singleline(&mut state.edit_tags);
                        ui.label(egui::RichText::new("NOTES").monospace().size(9.5));
                        ui.text_edit_multiline(&mut state.edit_notes);

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("RATING").monospace().size(9.5));
                            for star in 1..=5 {
                                let col = if star <= patch.rating {
                                    Color32::from_rgb(245, 158, 11)
                                } else {
                                    Color32::from_gray(90)
                                };
                                if ui.add(egui::Button::new(egui::RichText::new("★").color(col)).frame(false)).clicked() {
                                    let _ = db.set_rating(patch.id, star);
                                    action = LibrarianUiAction::Status(format!("RATED '{}' ★{star}", patch.patch_name));
                                }
                            }
                        });

                        if ui
                            .add(
                                egui::Button::new(egui::RichText::new("💾 SAVE METADATA").monospace().strong().size(10.5))
                                    .rounding(Rounding::ZERO)
                                    .min_size(vec2(ui.available_width(), 26.0)),
                            )
                            .clicked()
                        {
                            patch.patch_name = state.edit_name.clone();
                            patch.category = state.edit_category.clone();
                            patch.tags = state
                                .edit_tags
                                .split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                            patch.notes = state.edit_notes.clone();
                            if db.update_patch(&patch).is_ok() {
                                action = LibrarianUiAction::Status(format!("SAVED '{}'", patch.patch_name));
                            }
                        }

                        ui.add_space(8.0);
                        ui.label(egui::RichText::new("SYSEX PAYLOAD").monospace().size(9.5));
                        ui.label(
                            egui::RichText::new(format!(
                                "{} ({} B)",
                                format_hex(&patch.sysex_data),
                                patch.sysex_data.len()
                            ))
                            .monospace()
                            .size(10.0)
                            .color(Color32::from_rgb(56, 189, 248)),
                        );

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("SWAP SLOT").monospace().size(9.5));
                            ui.add(egui::DragValue::new(&mut state.swap_target_slot).range(1..=128));
                            if ui.button("⇄ SWAP").clicked() {
                                let _ = db.swap_slots(
                                    &patch.device_name,
                                    &patch.bank_name,
                                    patch.patch_number,
                                    state.swap_target_slot,
                                );
                                action = LibrarianUiAction::Status(format!(
                                    "SWAPPED SLOT #{} ↔ #{}",
                                    patch.patch_number, state.swap_target_slot
                                ));
                            }
                        });

                        ui.add_space(8.0);
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("▶ OPEN IN HARDWARE EDITOR")
                                        .monospace()
                                        .strong()
                                        .size(11.0)
                                        .color(Color32::BLACK),
                                )
                                .fill(accent)
                                .rounding(Rounding::ZERO)
                                .min_size(vec2(ui.available_width(), 30.0)),
                            )
                            .clicked()
                        {
                            action = LibrarianUiAction::OpenInEditor {
                                device_name: patch.device_name.clone(),
                                patch_name: patch.patch_name.clone(),
                            };
                        }
                        ui.add_space(4.0);
                        if ui
                            .add(
                                egui::Button::new(egui::RichText::new("⤒ SEND SYSEX TO HARDWARE").monospace().strong().size(10.5))
                                    .rounding(Rounding::ZERO)
                                    .min_size(vec2(ui.available_width(), 28.0)),
                            )
                            .clicked()
                        {
                            action = LibrarianUiAction::SendPatchToHardware(patch.clone());
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.button("⎘ DUPLICATE").clicked() {
                                if let Ok(new_id) = db.duplicate_patch_to_slot(
                                    patch.id,
                                    &patch.bank_name,
                                    patch.patch_number + 1,
                                ) {
                                    if let Ok(copy) = db.get_patch(new_id) {
                                        state.load_inspector_from(&copy);
                                    }
                                    action = LibrarianUiAction::Status("DUPLICATED PATCH TO NEXT SLOT".into());
                                }
                            }
                            if ui
                                .add(
                                    egui::Button::new(egui::RichText::new("🗑 DELETE").color(Color32::WHITE))
                                        .fill(Color32::from_rgb(127, 29, 29))
                                        .rounding(Rounding::ZERO),
                                )
                                .clicked()
                            {
                                let _ = db.delete_patch(patch.id);
                                state.selected_patch_id = None;
                                action = LibrarianUiAction::Status("DELETED PATCH".into());
                            }
                        });
                    } else {
                        ui.label("Select a patch to inspect or edit.");
                    }
                });
        });

        action
    }
}
