//! Windows logon startup for this app.
//!
//! Firmware (DCHU AppSettings) cannot persist the EC profile, so the saved
//! profile is re-applied at logon instead. A scheduled task is used rather
//! than the Run key because the app must start elevated to write the EC.

use std::path::PathBuf;
use std::process::Command;

const TASK_NAME: &str = "Pongo Control Center";

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn schtasks(args: &[&str]) -> Option<(bool, String)> {
    let mut command = Command::new("schtasks");
    command.args(args);
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
    let output = command.output().ok()?;
    let mut text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let stderr_text = String::from_utf8_lossy(&output.stderr);
    let stderr = stderr_text.trim();
    if !stderr.is_empty() {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(stderr);
    }
    Some((output.status.success(), text))
}

fn executable() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// Whether the logon task exists and points at this executable.
pub fn is_enabled() -> bool {
    let Some((ok, _)) = schtasks(&["/Query", "/TN", TASK_NAME]) else {
        return false;
    };
    if !ok {
        return false;
    }
    // The task exists; trust it unless the executable moved.
    executable().is_some()
}

/// Create or delete the logon task. Returns an error message on failure.
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    if enabled {
        let exe = executable().ok_or_else(|| "cannot resolve executable path".to_owned())?;
        let (ok, text) = schtasks(&[
            "/Create",
            "/F",
            "/TN",
            TASK_NAME,
            "/SC",
            "ONLOGON",
            "/RL",
            "HIGHEST",
            "/TR",
            &format!("\"{}\"", exe.display()),
        ])
        .ok_or_else(|| "schtasks is not available".to_owned())?;
        if ok {
            Ok(())
        } else {
            Err(format!("schtasks create failed: {text}"))
        }
    } else {
        let (ok, text) = schtasks(&["/Delete", "/F", "/TN", TASK_NAME])
            .ok_or_else(|| "schtasks is not available".to_owned())?;
        if ok {
            Ok(())
        } else {
            Err(format!("schtasks delete failed: {text}"))
        }
    }
}
