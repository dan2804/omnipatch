use metro_ui::{create_juno_106_hub, MetroHtmlRenderer};
use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let (hub, theme) = create_juno_106_hub();
    let html = MetroHtmlRenderer::render_to_html(&hub, &theme);

    let out_path = Path::new("target/metro_engine_demo.html");
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(out_path, html)?;
    println!(
        "Successfully generated standalone Metro UI HTML export at {}",
        out_path.display()
    );
    Ok(())
}
