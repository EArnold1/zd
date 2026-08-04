use std::path::Path;
use std::process::Command;

pub fn execute(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("open")
        .args(["-a", "Zed", path.to_str().ok_or("Invalid path")?])
        .output()?;

    if !output.status.success() {
        return Err(format!("Failed to open Zed. Exit code: {}", output.status).into());
    }

    Ok(())
}
