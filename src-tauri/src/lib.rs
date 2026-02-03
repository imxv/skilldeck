mod adapters;
mod commands;
mod errors;
mod fs;
mod models;
mod services;
mod tray;

use std::sync::Mutex;
use adapters::{ClaudeCodeAdapter, CodexAdapter, PlatformAdapter};
use models::Registry;

pub struct AppState {
    pub registry: Mutex<Registry>,
    pub adapters: Vec<Box<dyn PlatformAdapter>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(e) = services::registry_store::init_if_not_exists() {
        eprintln!("registry init failed: {e}");
    }
    let registry = services::registry_store::load().unwrap_or_else(|e| {
        eprintln!("registry load failed: {e}");
        Registry::default()
    });

    let adapters: Vec<Box<dyn PlatformAdapter>> = vec![
        Box::new(ClaudeCodeAdapter::default()),
        Box::new(CodexAdapter::default()),
    ];

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            registry: Mutex::new(registry),
            adapters,
        })
        .setup(|app| {
            if let Err(e) = tray::setup_tray(app.handle()) {
                eprintln!("tray setup failed: {e}");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::registry::load_registry,
            commands::skill::list_skills,
            commands::skill::create_skill,
            commands::skill::update_skill,
            commands::skill::delete_skill,
            commands::skill::toggle_skill_platform,
            commands::skill::get_skill_content,
            commands::skill::save_skill_content,
            commands::skill::discover_skills,
            commands::skill::adopt_skill,
            commands::skill::adopt_all_skills,
            commands::scene::list_scenes,
            commands::scene::create_scene,
            commands::scene::update_scene,
            commands::scene::delete_scene,
            commands::scene::activate_scene,
            commands::scene::update_base_skills,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
