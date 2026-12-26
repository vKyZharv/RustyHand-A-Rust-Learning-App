use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
};
use zip::ZipArchive;

const DEFAULT_OXBLOOD_CSS: &str = r#"/* Oxblood Dark — Default Theme */
:root {
  --bg-root: #140c0e;
  --bg-panel: #1b1013;
  --bg-card: #241519;
  --bg-editor: #140c0e;
  --bg-ok: #132b1c;
  --border: #3b2228;
  --border-soft: #2d1a1f;
  --border-ok: #2e6b46;
  --text-main: #f0e4df;
  --text-muted: #9c8085;
  --accent-red: #d6454b;
  --accent-gold: #dfa343;
  --accent-ok: #52c77c;
}
.cm-editor { background-color: var(--bg-editor) !important; color: var(--text-main) !important; }
.cm-gutters { background-color: var(--bg-panel) !important; color: var(--text-muted) !important; border-right: 1px solid var(--border-soft) !important; }
.cm-activeLine, .cm-activeLineGutter { background-color: var(--bg-card) !important; }
.cm-activeLineGutter { color: var(--accent-gold) !important; }
.cm-cursor { border-left-color: var(--accent-gold) !important; }
.cm-selectionBackground, .cm-focused .cm-selectionBackground { background-color: #4a232b !important; }
"#;

const DEFAULT_ESPRESSO_CSS: &str = r#"/* Espresso Dark */
:root {
  --bg-root: #120d0b;
  --bg-panel: #1a1310;
  --bg-card: #241b16;
  --bg-editor: #140f0c;
  --bg-ok: #17291c;
  --border: #3d2e26;
  --border-soft: #2c211b;
  --border-ok: #336642;
  --text-main: #f2eae1;
  --text-muted: #9e8a7e;
  --accent-red: #cf5640;
  --accent-gold: #e3a756;
  --accent-ok: #6bc47d;
}
.cm-editor { background-color: var(--bg-editor) !important; color: var(--text-main) !important; }
.cm-gutters { background-color: var(--bg-panel) !important; color: var(--text-muted) !important; border-right: 1px solid var(--border-soft) !important; }
.cm-activeLine, .cm-activeLineGutter { background-color: var(--bg-card) !important; }
.cm-activeLineGutter { color: var(--accent-gold) !important; }
.cm-cursor { border-left-color: var(--accent-gold) !important; }
.cm-selectionBackground, .cm-focused .cm-selectionBackground { background-color: #4a3428 !important; }
"#;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Requirement {
    pub label: String,
    pub test_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionFile {
    pub id: String,
    pub chapter: u32,
    #[serde(default)]
    pub order: u32,
    #[serde(default)]
    pub is_capstone: bool,
    pub chapter_roman: String,
    pub chapter_title: String,
    pub title: String,
    pub subtitle: String,
    pub points: u32,
    #[serde(default)]
    pub promotion: String,
    pub brief: String,
    #[serde(default)]
    pub examples: String,
    #[serde(default)]
    pub lesson: String,
    #[serde(default)]
    pub docs_why: String,
    #[serde(default)]
    pub docs_how: String,
    #[serde(default)]
    pub docs_under_the_hood: String,
    #[serde(default)]
    pub hints: Vec<String>,
    #[serde(default)]
    pub steward_note: String,
    #[serde(default)]
    pub steward_tips: Vec<String>,
    pub starter_code: String,
    pub tests: String,
    #[serde(default)]
    pub requirements: Vec<Requirement>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MissionSummary {
    pub id: String,
    pub chapter: u32,
    pub order: u32,
    pub is_capstone: bool,
    pub chapter_roman: String,
    pub chapter_title: String,
    pub title: String,
    pub points: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct MissionView {
    pub id: String,
    pub chapter: u32,
    pub order: u32,
    pub is_capstone: bool,
    pub chapter_roman: String,
    pub chapter_title: String,
    pub title: String,
    pub subtitle: String,
    pub points: u32,
    pub promotion: String,
    pub brief: String,
    pub examples: String,
    pub lesson: String,
    pub docs_why: String,
    pub docs_how: String,
    pub docs_under_the_hood: String,
    pub hints: Vec<String>,
    pub steward_note: String,
    pub steward_tips: Vec<String>,
    pub starter_code: String,
    pub requirements: Vec<Requirement>,
}

pub fn config_dir() -> Result<PathBuf, String> {
    let base = if let Ok(xdg) = env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            PathBuf::from(xdg)
        } else {
            PathBuf::from(env::var("HOME").map_err(|e| e.to_string())?).join(".config")
        }
    } else {
        PathBuf::from(env::var("HOME").map_err(|e| e.to_string())?).join(".config")
    };
    let dir = base.join("rustyhand");
    fs::create_dir_all(dir.join("missions")).map_err(|e| e.to_string())?;
    fs::create_dir_all(dir.join("themes")).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn missions_dir() -> Result<PathBuf, String> {
    Ok(config_dir()?.join("missions"))
}

fn themes_dir() -> Result<PathBuf, String> {
    let dir = config_dir()?.join("themes");
    let has_css = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .any(|e| e.path().extension().and_then(|s| s.to_str()) == Some("css"));

    if !has_css {
        fs::write(dir.join("oxblood.css"), DEFAULT_OXBLOOD_CSS).map_err(|e| e.to_string())?;
        fs::write(dir.join("espresso_dark.css"), DEFAULT_ESPRESSO_CSS)
            .map_err(|e| e.to_string())?;
    }
    Ok(dir)
}

fn collect_mis_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            collect_mis_files(&path, out)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("mis") {
            out.push(path);
        }
    }
    Ok(())
}

fn load_all_missions() -> Result<Vec<MissionFile>, String> {
    let dir = missions_dir()?;
    let mut files = Vec::new();
    collect_mis_files(&dir, &mut files)?;
    files.sort();

    let mut all = Vec::new();
    for path in files {
        let raw = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let parsed: MissionFile =
            toml::from_str(&raw).map_err(|e| format!("{}: {e}", path.display()))?;
        all.push(parsed);
    }

    all.sort_by(|a, b| {
        a.chapter
            .cmp(&b.chapter)
            .then_with(|| a.order.cmp(&b.order))
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(all)
}

pub fn load_mission_file(id: &str) -> Result<MissionFile, String> {
    load_all_missions()?
        .into_iter()
        .find(|m| m.id == id)
        .ok_or_else(|| format!("mission '{id}' not found"))
}

#[tauri::command]
pub fn list_missions() -> Result<Vec<MissionSummary>, String> {
    Ok(load_all_missions()?
        .into_iter()
        .map(|m| MissionSummary {
            id: m.id,
            chapter: m.chapter,
            order: m.order,
            is_capstone: m.is_capstone,
            chapter_roman: m.chapter_roman,
            chapter_title: m.chapter_title,
            title: m.title,
            points: m.points,
        })
        .collect())
}

#[tauri::command]
pub fn load_mission(id: String) -> Result<MissionView, String> {
    let m = load_mission_file(&id)?;
    Ok(MissionView {
        id: m.id,
        chapter: m.chapter,
        order: m.order,
        is_capstone: m.is_capstone,
        chapter_roman: m.chapter_roman,
        chapter_title: m.chapter_title,
        title: m.title,
        subtitle: m.subtitle,
        points: m.points,
        promotion: m.promotion,
        brief: m.brief,
        examples: m.examples,
        lesson: m.lesson,
        docs_why: m.docs_why,
        docs_how: m.docs_how,
        docs_under_the_hood: m.docs_under_the_hood,
        hints: m.hints,
        steward_note: m.steward_note,
        steward_tips: m.steward_tips,
        starter_code: m.starter_code,
        requirements: m.requirements,
    })
}

#[tauri::command]
pub fn list_themes() -> Result<Vec<String>, String> {
    let dir = themes_dir()?;
    let mut names = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().and_then(|s| s.to_str()) == Some("css") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                names.push(stem.to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

#[tauri::command]
pub fn load_theme(name: String) -> Result<String, String> {
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
        return Err("Invalid theme name".into());
    }
    let path = themes_dir()?.join(format!("{name}.css"));
    fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

#[tauri::command]
pub fn import_chapter_zip(filename: String, bytes: Vec<u8>) -> Result<usize, String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| format!("Invalid zip archive: {e}"))?;

    let mut staged: Vec<(PathBuf, String)> = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let Some(rel_path) = entry.enclosed_name() else {
            continue;
        };
        if rel_path.extension().and_then(|s| s.to_str()) != Some("mis") {
            continue;
        }
        let mut content = String::new();
        entry
            .read_to_string(&mut content)
            .map_err(|e| format!("{}: {e}", rel_path.display()))?;
        let _: MissionFile = toml::from_str(&content)
            .map_err(|e| format!("Invalid mission {}: {e}", rel_path.display()))?;
        staged.push((rel_path, content));
    }

    if staged.is_empty() {
        return Err("No .mis files found inside the zip archive".into());
    }

    let root = missions_dir()?;
    let has_folder = staged.iter().all(|(p, _)| p.components().count() > 1);
    let fallback_folder = Path::new(&filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("imported_chapter")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();

    for (rel_path, content) in &staged {
        let dest = if has_folder {
            root.join(rel_path)
        } else {
            root.join(&fallback_folder).join(rel_path)
        };
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&dest, content).map_err(|e| format!("{}: {e}", dest.display()))?;
    }

    Ok(staged.len())
}

#[tauri::command]
pub fn load_profiles() -> Result<String, String> {
    let path = config_dir()?.join("profiles.json");
    if !path.is_file() {
        return Ok(String::new());
    }
    fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

#[tauri::command]
pub fn save_profiles(data: String) -> Result<(), String> {
    let path = config_dir()?.join("profiles.json");
    fs::write(&path, data).map_err(|e| format!("{}: {e}", path.display()))
}

#[tauri::command]
pub fn open_config_dir() -> Result<(), String> {
    let dir = config_dir()?;
    #[cfg(target_os = "linux")]
    let mut cmd = std::process::Command::new("xdg-open");
    #[cfg(target_os = "macos")]
    let mut cmd = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut cmd = std::process::Command::new("explorer");

    cmd.arg(&dir)
        .spawn()
        .map_err(|e| format!("Failed to open {}: {e}", dir.display()))?;
    Ok(())
}

#[tauri::command]
pub fn check_cargo() -> Result<String, String> {
    let output = std::process::Command::new("cargo")
        .arg("--version")
        .output()
        .map_err(|_| "cargo not found in PATH — install Rust via rustup.rs".to_string())?;
    if !output.status.success() {
        return Err("cargo exited with an error".into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
