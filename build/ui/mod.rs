mod contributions;
mod footer;
mod header;
mod library_view;
mod writer;

use std::{fs, path::Path};

pub fn generate() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/ui");

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ui = root.join("ui");
    fs::create_dir_all(&ui)?;

    writer::write_json(
        &ui.join("header.json"),
        serde_json::to_string_pretty(&header::document())?,
    )?;
    writer::write_json(
        &ui.join("library_view.json"),
        serde_json::to_string_pretty(&library_view::document())?,
    )?;
    writer::write_json(
        &ui.join("footer.json"),
        serde_json::to_string_pretty(&footer::document())?,
    )?;
    writer::write_json(
        &ui.join("contributions.json"),
        serde_json::to_string_pretty(&contributions::manifest())?,
    )?;

    Ok(())
}
