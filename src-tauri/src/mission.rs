use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
};
use zip::ZipArchive;

const DEFAULT_CHAPTERS_ZIP: &[u8] = include_bytes!("../assets/default_chapters.zip");

const DEFAULT_THEMES: &[(&str, &str)] = &[
    (
        "midnight_sapphire.css",
        r#"/* Midnight Sapphire — RustyHand External Theme */
:root {
  --bg-root: #110b22;
  --bg-panel: #16122e;
  --bg-card: #1d1d42;
  --bg-editor: #100d24;
  --bg-ok: #10292b;
  --border: #2e3b73;
  --border-soft: #21274f;
  --border-ok: #28736b;
  --text-main: #e6ecff;
  --text-muted: #8f9bc9;
  --accent-red: #9b5de5;
  --accent-gold: #5ea1ff;
  --accent-ok: #4fd1a5;
}
.workbench-shell { background-image: linear-gradient(135deg, rgba(112, 48, 204, 0.16) 0%, rgba(28, 92, 224, 0.15) 100%); }
.cm-editor { background-color: var(--bg-editor) !important; color: var(--text-main) !important; }
.cm-gutters { background-color: var(--bg-panel) !important; color: var(--text-muted) !important; border-right: 1px solid var(--border-soft) !important; }
.cm-activeLine, .cm-activeLineGutter { background-color: var(--bg-card) !important; }
.cm-activeLineGutter { color: var(--accent-gold) !important; }
.cm-cursor { border-left-color: var(--accent-gold) !important; }
.cm-selectionBackground, .cm-focused .cm-selectionBackground { background-color: #293d7a !important; }
"#,
    ),
    (
        "french_wine_dark.css",
        r#"/* French Wine Dark — RustyHand External Theme */
:root {
  --bg-root: #13080e;
  --bg-panel: #1c0c15;
  --bg-card: #28121f;
  --bg-editor: #150910;
  --bg-ok: #13291e;
  --border: #4d2239;
  --border-soft: #341727;
  --border-ok: #2f6e4e;
  --text-main: #f6e8ee;
  --text-muted: #ab8295;
  --accent-red: #c4335b;
  --accent-gold: #e6bc70;
  --accent-ok: #59c987;
}
.cm-editor { background-color: var(--bg-editor) !important; color: var(--text-main) !important; }
.cm-gutters { background-color: var(--bg-panel) !important; color: var(--text-muted) !important; border-right: 1px solid var(--border-soft) !important; }
.cm-activeLine, .cm-activeLineGutter { background-color: var(--bg-card) !important; }
.cm-activeLineGutter { color: var(--accent-gold) !important; }
.cm-cursor { border-left-color: var(--accent-gold) !important; }
.cm-selectionBackground, .cm-focused .cm-selectionBackground { background-color: #59203c !important; }
"#,
    ),
    (
        "french_wine_light.css",
        r#"/* French Wine Light — RustyHand External Theme */
:root {
  --bg-root: #f3e9e6;
  --bg-panel: #faf4f2;
  --bg-card: #efe2de;
  --bg-editor: #fffbfa;
  --bg-ok: #e1f2e7;
  --border: #d4b8be;
  --border-soft: #e6d3d6;
  --border-ok: #6eb58c;
  --text-main: #2b1118;
  --text-muted: #75505a;
  --accent-red: #8c1d3b;
  --accent-gold: #9e5d18;
  --accent-ok: #227a4d;
}
.bg-emblem-layer { filter: invert(1); opacity: 0.06; }
pre { color: var(--text-main) !important; }
.cm-editor { background-color: var(--bg-editor) !important; color: var(--text-main) !important; }
.cm-gutters { background-color: var(--bg-panel) !important; color: var(--text-muted) !important; border-right: 1px solid var(--border-soft) !important; }
.cm-activeLine, .cm-activeLineGutter { background-color: var(--bg-card) !important; }
.cm-activeLineGutter { color: var(--accent-gold) !important; }
.cm-cursor { border-left-color: var(--accent-red) !important; }
.cm-selectionBackground, .cm-focused .cm-selectionBackground { background-color: #e8c5ce !important; }
"#,
    ),
    (
        "porcelain_obsidian.css",
        r#"/* Porcelain & Obsidian — Semi-White UI + Dark Editor Theme */
:root {
  --bg-root: #e4e1da;
  --bg-panel: #f5f3ee;
  --bg-card: #eae7df;
  --bg-editor: #15171c;
  --bg-ok: #dff0e6;
  --border: #cbc7bc;
  --border-soft: #ddd9cf;
  --border-ok: #59a67a;
  --text-main: #181a20;
  --text-muted: #4f5563;
  --accent-red: #c93b47;
  --accent-gold: #8c560d;
  --accent-ok: #1b7345;
}
.bg-emblem-layer { filter: invert(1); opacity: 0.05; }
[class*="bg-[var(--bg-editor)]"] {
  --text-main: #e8ecf4;
  --text-muted: #9aa3b8;
  --accent-gold: #e5b567;
  --accent-ok: #5cd68d;
  --border: #2e3442;
  --border-soft: #242936;
  color: #e8ecf4;
}
.cm-editor, .workbench-shell .cm-editor { background-color: color-mix(in srgb, var(--bg-editor) 94%, transparent) !important; color: #e8ecf4 !important; }
.cm-gutters, .workbench-shell .cm-gutters { background-color: color-mix(in srgb, #1c1f26 94%, transparent) !important; color: #8b94a8 !important; border-right: 1px solid #292d38 !important; }
.cm-activeLine, .cm-activeLineGutter, .workbench-shell .cm-activeLine, .workbench-shell .cm-activeLineGutter { background-color: color-mix(in srgb, #242938 85%, transparent) !important; }
.cm-activeLineGutter { color: #e5b567 !important; }
.cm-cursor { border-left-color: #e5b567 !important; }
.cm-selectionBackground, .cm-focused .cm-selectionBackground { background-color: #314166 !important; }
"#,
    ),
    (
        "espresso_dark.css",
        r#"/* Espresso Dark — RustyHand External Theme */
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
"#,
    ),
    (
        "gruvbox_dark.css",
        r#"/* Gruvbox Material Dark — RustyHand External Theme */
:root {
  --bg-root: #181a1b;
  --bg-panel: #1f2223;
  --bg-card: #292c2d;
  --bg-editor: #1b1d1e;
  --bg-ok: #1d2b1c;
  --border: #423c36;
  --border-soft: #312d29;
  --border-ok: #4d6b3c;
  --text-main: #ebdbb2;
  --text-muted: #a89984;
  --accent-red: #ea6962;
  --accent-gold: #d8a657;
  --accent-ok: #a9b665;
}
.cm-editor { background-color: var(--bg-editor) !important; color: var(--text-main) !important; }
.cm-gutters { background-color: var(--bg-panel) !important; color: var(--text-muted) !important; border-right: 1px solid var(--border-soft) !important; }
.cm-activeLine, .cm-activeLineGutter { background-color: var(--bg-card) !important; }
.cm-activeLineGutter { color: var(--accent-gold) !important; }
.cm-cursor { border-left-color: var(--accent-gold) !important; }
.cm-selectionBackground, .cm-focused .cm-selectionBackground { background-color: #4a3f35 !important; }
"#,
    ),
    (
        "tokyo_night.css",
        r#"/* Tokyo Night — RustyHand External Theme */
:root {
  --bg-root: #13141c;
  --bg-panel: #1a1b26;
  --bg-card: #232638;
  --bg-editor: #16161e;
  --bg-ok: #152b26;
  --border: #363b54;
  --border-soft: #262a3d;
  --border-ok: #2f6e5c;
  --text-main: #d5defa;
  --text-muted: #848cb5;
  --accent-red: #f7768e;
  --accent-gold: #e0af68;
  --accent-ok: #9ece6a;
}
.cm-editor { background-color: var(--bg-editor) !important; color: var(--text-main) !important; }
.cm-gutters { background-color: var(--bg-panel) !important; color: var(--text-muted) !important; border-right: 1px solid var(--border-soft) !important; }
.cm-activeLine, .cm-activeLineGutter { background-color: var(--bg-card) !important; }
.cm-activeLineGutter { color: var(--accent-gold) !important; }
.cm-cursor { border-left-color: var(--accent-gold) !important; }
.cm-selectionBackground, .cm-focused .cm-selectionBackground { background-color: #364a82 !important; }
"#,
    ),
    (
        "everforest_dark.css",
        r#"/* Everforest Dark — RustyHand External Theme */
:root {
  --bg-root: #1c2220;
  --bg-panel: #232a27;
  --bg-card: #2d3632;
  --bg-editor: #1f2623;
  --bg-ok: #1e3324;
  --border: #435049;
  --border-soft: #323c37;
  --border-ok: #4e7a52;
  --text-main: #e6dec8;
  --text-muted: #93a194;
  --accent-red: #e67e80;
  --accent-gold: #dbbc7f;
  --accent-ok: #a7c080;
}
.cm-editor { background-color: var(--bg-editor) !important; color: var(--text-main) !important; }
.cm-gutters { background-color: var(--bg-panel) !important; color: var(--text-muted) !important; border-right: 1px solid var(--border-soft) !important; }
.cm-activeLine, .cm-activeLineGutter { background-color: var(--bg-card) !important; }
.cm-activeLineGutter { color: var(--accent-gold) !important; }
.cm-cursor { border-left-color: var(--accent-gold) !important; }
.cm-selectionBackground, .cm-focused .cm-selectionBackground { background-color: #3f5247 !important; }
"#,
    ),
];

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
    let base = if cfg!(target_os = "windows") {
        PathBuf::from(env::var("APPDATA").map_err(|e| e.to_string())?)
    } else if let Some(xdg) = env::var("XDG_CONFIG_HOME").ok().filter(|s| !s.is_empty()) {
        PathBuf::from(xdg)
    } else {
        PathBuf::from(env::var("HOME").map_err(|e| e.to_string())?).join(".config")
    };
    let dir = base.join("rustyhand");
    fs::create_dir_all(dir.join("missions")).map_err(|e| e.to_string())?;
    fs::create_dir_all(dir.join("themes")).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn raw_missions_dir() -> Result<PathBuf, String> {
    Ok(config_dir()?.join("missions"))
}

fn extract_zip_to_dir(bytes: &[u8], filename: &str, root: &Path) -> Result<usize, String> {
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

    let has_folder = staged.iter().all(|(p, _)| p.components().count() > 1);
    let fallback_folder = Path::new(filename)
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

fn missions_dir() -> Result<PathBuf, String> {
    let dir = raw_missions_dir()?;
    let mut existing = Vec::new();
    collect_mis_files(&dir, &mut existing)?;
    if existing.is_empty() {
        extract_zip_to_dir(DEFAULT_CHAPTERS_ZIP, "default_chapters.zip", &dir)?;
    }
    Ok(dir)
}

fn themes_dir() -> Result<PathBuf, String> {
    let dir = config_dir()?.join("themes");
    for (filename, css) in DEFAULT_THEMES {
        let path = dir.join(filename);
        if !path.is_file() {
            fs::write(&path, css).map_err(|e| format!("{}: {e}", path.display()))?;
        }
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
    let root = raw_missions_dir()?;
    extract_zip_to_dir(&bytes, &filename, &root)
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
    let mut cmd = std::process::Command::new("cargo");
    cmd.arg("--version");

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }

    let output = cmd
        .output()
        .map_err(|_| "cargo not found in PATH — install Rust via rustup.rs".to_string())?;
    if !output.status.success() {
        return Err("cargo exited with an error".into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
