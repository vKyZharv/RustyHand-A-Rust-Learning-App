mod mission;
mod runner;

use std::io::Write;
use std::process::{Command, Stdio};

#[tauri::command]
fn format_rust_code(code: String) -> Result<String, String> {
    let mut cmd = Command::new("rustfmt");
    cmd.args(["--edition", "2021"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("rustfmt not found: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(code.as_bytes())
            .map_err(|e| format!("failed to write to rustfmt: {e}"))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("rustfmt failed: {e}"))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            mission::list_missions,
            mission::load_mission,
            mission::list_themes,
            mission::load_theme,
            mission::import_chapter_zip,
            mission::load_profiles,
            mission::save_profiles,
            mission::open_config_dir,
            mission::check_cargo,
            runner::run_mission,
            format_rust_code,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
