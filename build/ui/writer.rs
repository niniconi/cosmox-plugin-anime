use std::{fs, path::Path};

pub fn write_json(path: &Path, json: String) -> Result<(), Box<dyn std::error::Error>> {
    let content = format!("{json}\n");
    if fs::read_to_string(path).ok().as_deref() == Some(content.as_str()) {
        return Ok(());
    }
    fs::write(path, content)?;
    Ok(())
}
