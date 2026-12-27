use crate::mission::load_mission_file;
use serde::Serialize;
use std::{
    env, fs,
    path::PathBuf,
    process::Command,
    sync::Mutex,
    time::Instant,
};

static RUN_LOCK: Mutex<()> = Mutex::new(());

const HARNESS_CARGO_TOML: &str = r#"[package]
name = "rustyhand_eval"
version = "0.1.0"
edition = "2021"
"#;

#[derive(Debug, Clone, Serialize)]
pub struct AuditResult {
    pub name: String,
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RunResult {
    pub compiled: bool,
    pub all_passed: bool,
    pub elapsed_ms: u64,
    pub audits: Vec<AuditResult>,
    pub failure_details: String,
    pub stderr: String,
}

fn runner_dir() -> Result<PathBuf, String> {
    let base = if cfg!(target_os = "windows") {
        PathBuf::from(env::var("LOCALAPPDATA").map_err(|e| e.to_string())?)
    } else if let Some(xdg) = env::var("XDG_CACHE_HOME").ok().filter(|s| !s.is_empty()) {
        PathBuf::from(xdg)
    } else {
        PathBuf::from(env::var("HOME").map_err(|e| e.to_string())?).join(".cache")
    };
    let dir = base.join("rustyhand").join("runner");
    fs::create_dir_all(dir.join("src")).map_err(|e| e.to_string())?;

    let manifest = dir.join("Cargo.toml");
    if !manifest.is_file() {
        fs::write(&manifest, HARNESS_CARGO_TOML).map_err(|e| e.to_string())?;
    }
    Ok(dir)
}

fn parse_audits(stdout: &str) -> Vec<AuditResult> {
    let mut audits = Vec::new();
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("test ") {
            if let Some((raw_name, status)) = rest.rsplit_once(" ... ") {
                let name = raw_name
                    .rsplit("::")
                    .next()
                    .unwrap_or(raw_name)
                    .trim()
                    .to_string();
                let passed = status.trim() == "ok";
                audits.push(AuditResult { name, passed });
            }
        }
    }
    audits
}

fn extract_failure_details(stdout: &str) -> String {
    let Some((_, after_first)) = stdout.split_once("failures:\n") else {
        return String::new();
    };
    let body = after_first
        .split_once("\nfailures:\n")
        .map(|(details, _)| details)
        .unwrap_or(after_first);
    body.trim().to_string()
}

fn execute_mission(id: &str, code: &str) -> Result<RunResult, String> {
    let _guard = RUN_LOCK
        .lock()
        .map_err(|_| "Runner lock poisoned".to_string())?;

    let mission = load_mission_file(id)?;
    let dir = runner_dir()?;

    let source = format!(
        "{code}\n\n#[cfg(test)]\nmod __rustyhand_tests {{\n    use super::*;\n{tests}\n}}\n",
        tests = mission.tests
    );
    fs::write(dir.join("src/lib.rs"), source).map_err(|e| e.to_string())?;

    let started = Instant::now();
    let mut cmd = Command::new("cargo");
    cmd.args(["test", "--color=never", "--", "--test-threads=1"])
        .current_dir(&dir)
        .env("CARGO_TERM_COLOR", "never");

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }

    let output = cmd
        .output()
        .map_err(|e| format!("Failed to run cargo (is Rust installed in PATH?): {e}"))?;

    let elapsed_ms = started.elapsed().as_millis() as u64;
    let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n");

    let compiled = stdout.contains("test result:");
    let audits = if compiled {
        parse_audits(&stdout)
    } else {
        Vec::new()
    };
    let failure_details = if compiled {
        extract_failure_details(&stdout)
    } else {
        String::new()
    };
    let all_passed = compiled
        && output.status.success()
        && !audits.is_empty()
        && audits.iter().all(|a| a.passed);

    Ok(RunResult {
        compiled,
        all_passed,
        elapsed_ms,
        audits,
        failure_details,
        stderr,
    })
}

#[tauri::command]
pub async fn run_mission(id: String, code: String) -> Result<RunResult, String> {
    tauri::async_runtime::spawn_blocking(move || execute_mission(&id, &code))
        .await
        .map_err(|e| e.to_string())?
}
