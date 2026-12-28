use crate::mission::load_mission_file;
use serde::Serialize;
use std::{
    collections::HashSet,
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
pub struct Diagnostic {
    pub line: usize,
    pub col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub severity: String,
    pub code: Option<String>,
    pub message: String,
    pub help: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RunResult {
    pub compiled: bool,
    pub all_passed: bool,
    pub elapsed_ms: u64,
    pub audits: Vec<AuditResult>,
    pub diagnostics: Vec<Diagnostic>,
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

fn parse_cargo_json(stdout: &str, user_line_count: usize) -> (Vec<Diagnostic>, String) {
    let mut diags = Vec::new();
    let mut seen = HashSet::new();
    let mut rendered_errors = String::new();
    let max_line = user_line_count.max(1);

    for line in stdout.lines() {
        if !line.starts_with('{') {
            continue;
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if v.get("reason").and_then(|r| r.as_str()) != Some("compiler-message") {
            continue;
        }
        let Some(msg) = v.get("message") else { continue };
        let level = msg.get("level").and_then(|l| l.as_str()).unwrap_or("");
        if level != "error" && level != "warning" {
            continue;
        }

        let code = msg
            .pointer("/code/code")
            .and_then(|c| c.as_str())
            .map(String::from);
        let text = msg
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("")
            .to_string();
        let help = msg
            .get("children")
            .and_then(|c| c.as_array())
            .and_then(|arr| {
                arr.iter().find_map(|child| {
                    (child.get("level")?.as_str()? == "help")
                        .then(|| child.get("message")?.as_str().map(String::from))
                        .flatten()
                })
            });

        let span = msg
            .get("spans")
            .and_then(|s| s.as_array())
            .and_then(|arr| {
                arr.iter().find(|s| {
                    s.get("is_primary").and_then(|b| b.as_bool()) == Some(true)
                        && s.get("file_name")
                            .and_then(|f| f.as_str())
                            .is_some_and(|f| f.ends_with("lib.rs"))
                })
            });

        if let Some(s) = span {
            let mut l1 = s.get("line_start").and_then(|n| n.as_u64()).unwrap_or(1) as usize;
            let mut l2 = s.get("line_end").and_then(|n| n.as_u64()).unwrap_or(l1 as u64) as usize;
            let mut c1 = s.get("column_start").and_then(|n| n.as_u64()).unwrap_or(1) as usize;
            let mut c2 = s.get("column_end").and_then(|n| n.as_u64()).unwrap_or(c1 as u64) as usize;

            if l1 > max_line {
                l1 = 1;
                l2 = 1;
                c1 = 1;
                c2 = 1;
            }
            let label = s.get("label").and_then(|l| l.as_str());
            let full_msg = match label {
                Some(lbl) if !lbl.is_empty() => format!("{text}: {lbl}"),
                _ => text,
            };

            if seen.insert((l1, c1, level.to_string(), full_msg.clone())) {
                if level == "error" {
                    if let Some(r) = msg.get("rendered").and_then(|r| r.as_str()) {
                        rendered_errors.push_str(r);
                    }
                }
                diags.push(Diagnostic {
                    line: l1,
                    col: c1,
                    end_line: l2.min(max_line),
                    end_col: c2,
                    severity: level.to_string(),
                    code,
                    message: full_msg,
                    help,
                });
            }
        }
    }

    (diags, rendered_errors)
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
    cmd.args([
        "test",
        "--lib",
        "--color=never",
        "--message-format=json",
        "--",
        "--test-threads=1",
    ])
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
    let raw_stderr = String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n");

    let (diagnostics, rendered_errors) = parse_cargo_json(&stdout, code.lines().count());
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
    let stderr = if !compiled && !rendered_errors.trim().is_empty() {
        rendered_errors
    } else {
        raw_stderr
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
        diagnostics,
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
