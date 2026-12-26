// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod mission;
mod runner;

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
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
