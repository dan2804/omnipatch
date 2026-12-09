use metro_ui::{create_juno_106_hub, MetroHtmlRenderer, StudioWorkspace};
use omnipatch_midi::MidiRouter;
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

    println!(
        "Generated Metro UI HTML exports:\n  - {}\n  - {}\n  - {}",
        hub_path.display(),
        studio_path.display(),
        patchbay_path.display(),
    );
    Ok(())
}
