use metro_ui::{
    create_juno_106_hub, render_librarian_to_html, seed_librarian_from_registry, MetroHtmlRenderer,
    MetroHub, StudioWorkspace,
};
use omnipatch_librarian::LibrarianDb;
use omnipatch_midi::MidiRouter;
use omnipatch_profile::ProfileRegistry;
use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let (hub, theme) = create_juno_106_hub();
    let out_dir = Path::new("target");
    fs::create_dir_all(out_dir)?;

    let hub_path = out_dir.join("metro_engine_demo.html");
    fs::write(&hub_path, MetroHtmlRenderer::render_to_html(&hub, &theme))?;

    let studio = StudioWorkspace::pro_rig_studio();
    let studio_path = out_dir.join("metro_studio_demo.html");
    fs::write(&studio_path, MetroHtmlRenderer::render_studio_to_html(&studio, &theme))?;

    let mut router = MidiRouter::demo_studio_patchbay();
    let _ = router.process_incoming("in_master_kb", &[0x90, 60, 108]);
    let _ = router.process_incoming("in_daw_seq", &[0xF8]);
    let patchbay_path = out_dir.join("metro_patchbay_demo.html");
    fs::write(&patchbay_path, MetroHtmlRenderer::render_patchbay_to_html(&router, &theme))?;

    let lib_db = LibrarianDb::open_in_memory()?;
    let mut full_reg = ProfileRegistry::new();
    let dev_root = Path::new("devices");
    if dev_root.is_dir() {
        let _ = full_reg.load_dir(dev_root);
    }
    let _ = seed_librarian_from_registry(&lib_db, &full_reg, 4);
    let librarian_path = out_dir.join("metro_librarian_demo.html");
    fs::write(&librarian_path, render_librarian_to_html(&lib_db, &theme))?;

    // Export flagship individual hardware editors directly from real `devices/*/*/profile.yaml` files
    let mut reg = ProfileRegistry::new();
    let flagship_profiles = [
        ("roland/juno-106/profile.yaml", "editor_roland_juno106.html"),
        ("yamaha/dx7/profile.yaml", "editor_yamaha_dx7.html"),
        ("hammond/xb-2/profile.yaml", "editor_hammond_xb2.html"),
        ("roland/vg-99/profile.yaml", "editor_roland_vg99.html"),
        ("yamaha/dm2000vcm/profile.yaml", "editor_yamaha_dm2000.html"),
        ("moog/subsequent-37/profile.yaml", "editor_moog_subsequent37.html"),
        ("sequential/prophet-vs/profile.yaml", "editor_sequential_prophet_vs.html"),
        ("clavia/nord-stage-4/profile.yaml", "editor_clavia_nord_stage4.html"),
        ("roland/v-synth-gt/profile.yaml", "editor_roland_vsynth_gt.html"),
        ("yamaha/montage/profile.yaml", "editor_yamaha_montage.html"),
        ("korg/minilogue-xd/profile.yaml", "editor_korg_minilogue_xd.html"),
        ("access/virus-ti/profile.yaml", "editor_access_virus_ti.html"),
        ("waldorf/blofeld/profile.yaml", "editor_waldorf_blofeld.html"),
        ("strymon/bigsky/profile.yaml", "editor_strymon_bigsky.html"),
    ];
    for (rel, out_name) in flagship_profiles {
        let full = dev_root.join(rel);
        if full.is_file() {
            if let Ok(key) = reg.load_file(&full) {
                if let Some(prof) = reg.profiles.get(&key) {
                    let (ed_hub, ed_theme) = MetroHub::from_profile(prof);
                    let dest = out_dir.join(out_name);
                    fs::write(&dest, MetroHtmlRenderer::render_to_html(&ed_hub, &ed_theme))?;
                    println!("  - {}", dest.display());
                }
            }
        }
    }

    println!(
        "Generated Metro UI HTML exports:\n  - {}\n  - {}\n  - {}\n  - {}",
        hub_path.display(),
        studio_path.display(),
        patchbay_path.display(),
        librarian_path.display(),
    );
    Ok(())
}
