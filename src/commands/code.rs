use crate::error::ZdError;
use std::path::Path;
use std::process::{Command, Output};

#[cfg(not(target_os = "linux"))]
const ZED_APP_NAME: &str = "Zed";

#[cfg(target_os = "linux")]
const ZED_APP_NAME: &str = "zed";

#[cfg(target_os = "linux")]
const ZED_LINUX_DESKTOP_ID: &str = "dev.zed.Zed";

pub fn execute(path: &Path) -> Result<(), ZdError> {
    let path_str = path
        .to_str()
        .ok_or_else(|| ZdError::InvalidPath(path.display().to_string()))?;
    let launched = launch(path_str)?;

    if !launched.output.status.success() {
        let details = String::from_utf8_lossy(&launched.output.stderr)
            .trim()
            .to_string();
        let details = if details.is_empty() {
            format!("exit code {}", launched.output.status)
        } else {
            details
        };

        return Err(ZdError::LaunchFailed {
            command: launched.command.into(),
            details,
        });
    }

    Ok(())
}

struct LaunchedProcess {
    command: &'static str,
    output: Output,
}

fn launch(path: &str) -> Result<LaunchedProcess, ZdError> {
    #[cfg(target_os = "macos")]
    {
        return Command::new("open")
            .args(["-a", ZED_APP_NAME])
            .arg(path)
            .output()
            .map(|output| LaunchedProcess {
                command: "open",
                output,
            })
            .map_err(|err| ZdError::LaunchFailed {
                command: "open".into(),
                details: err.to_string(),
            });
    }

    #[cfg(target_os = "linux")]
    {
        match Command::new(ZED_APP_NAME).arg(path).output() {
            Ok(output) => {
                return Ok(LaunchedProcess {
                    command: ZED_APP_NAME,
                    output,
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Command::new("gtk-launch")
                    .arg(ZED_LINUX_DESKTOP_ID)
                    .arg(path)
                    .output()
                    .map(|output| LaunchedProcess {
                        command: "gtk-launch",
                        output,
                    })
                    .map_err(|err| ZdError::LaunchFailed {
                        command: "gtk-launch".into(),
                        details: err.to_string(),
                    });
            }
            Err(err) => {
                return Err(ZdError::LaunchFailed {
                    command: ZED_APP_NAME.into(),
                    details: err.to_string(),
                });
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        return Command::new("cmd")
            .args(["/C", "start", "", ZED_APP_NAME])
            .arg(path)
            .output()
            .map(|output| LaunchedProcess {
                command: "start",
                output,
            })
            .map_err(|err| ZdError::LaunchFailed {
                command: "start".into(),
                details: err.to_string(),
            });
    }

    #[cfg(not(target_os = "macos"))]
    {
        unreachable!("unsupported target platform")
    }
}
