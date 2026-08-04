use crate::error::ZdError;
use std::path::Path;
use std::process::Command;

const ZED_APP_NAME: &str = "Zed";

pub fn execute(path: &Path) -> Result<(), ZdError> {
    let path_str = path
        .to_str()
        .ok_or_else(|| ZdError::InvalidPath(path.display().to_string()))?;

    let output = Command::new("open")
        .args(["-a", ZED_APP_NAME, path_str])
        .output()
        .map_err(|err| ZdError::LaunchFailed {
            command: "open".into(),
            details: err.to_string(),
        })?;

    if !output.status.success() {
        let details = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let details = if details.is_empty() {
            format!("exit code {}", output.status)
        } else {
            details
        };

        return Err(ZdError::LaunchFailed {
            command: "open".into(),
            details,
        });
    }

    Ok(())
}
