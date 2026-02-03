use crate::errors::{Result, SkillDeckError};
use crate::services::{registry_store, scene_service, symlink_service};
use crate::AppState;

#[cfg(desktop)]
pub fn setup_tray(app: &tauri::AppHandle) -> Result<()> {
    use tauri::Manager;
    use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
    use tauri::tray::TrayIconBuilder;

    let registry_snapshot = {
        let state = app.state::<AppState>();
        let registry = state
            .registry
            .lock()
            .map_err(|_| SkillDeckError::RegistryCorrupt {
                message: "lock poisoned".to_string(),
            })?;
        registry.clone()
    };

    let current_scene_text = match registry_snapshot
        .active_scene
        .and_then(|id| registry_snapshot.scenes.get(&id).map(|s| s.name.clone()))
    {
        Some(name) => format!("Scene: {name}"),
        None => "Scene: (none)".to_string(),
    };

    let current_scene_item =
        MenuItemBuilder::with_id("current_scene", current_scene_text)
            .enabled(false)
            .build(app)?;

    let mut scenes: Vec<_> = registry_snapshot.scenes.values().cloned().collect();
    scenes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let mut scenes_submenu = SubmenuBuilder::with_id(app, "scene_list", "Scenes");
    for scene in scenes {
        scenes_submenu = scenes_submenu.text(format!("scene:{}", scene.id), &scene.name);
    }
    let scenes_submenu = scenes_submenu.build()?;

    let open_item = MenuItemBuilder::with_id("open_window", "Open SkillDeck").build(app)?;
    let quit_item = MenuItemBuilder::with_id("quit", "Quit").build(app)?;

    let menu = MenuBuilder::new(app)
        .item(&current_scene_item)
        .item(&scenes_submenu)
        .separator()
        .item(&open_item)
        .item(&quit_item)
        .build()?;

    TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("SkillDeck")
        .on_menu_event(|app, event| {
            let id = event.id.as_ref();
            if id == "open_window" {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.show();
                    let _ = w.set_focus();
                }
                return;
            }
            if id == "quit" {
                app.exit(0);
                return;
            }
            if let Some(scene_id) = id.strip_prefix("scene:") {
                let Ok(scene_uuid) = uuid::Uuid::parse_str(scene_id) else {
                    return;
                };
                let state = app.state::<AppState>();
                let mut registry = match state.registry.lock() {
                    Ok(g) => g,
                    Err(_) => return,
                };
                if scene_service::activate(&mut registry, scene_uuid).is_ok() {
                    let _ = registry_store::save(&registry);
                    let _ = symlink_service::apply_current_state(&registry, &state.adapters);
                }
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg(not(desktop))]
pub fn setup_tray(_app: &tauri::AppHandle) -> Result<()> {
    Ok(())
}
