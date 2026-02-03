use uuid::Uuid;
use crate::models::Scene;
use crate::services::{registry_store, scene_service, symlink_service};
use crate::AppState;

fn parse_uuid(id: &str) -> Result<Uuid, String> {
    Uuid::parse_str(id).map_err(|_| format!("invalid uuid: {id}"))
}

fn parse_uuid_vec(ids: Vec<String>) -> Result<Vec<Uuid>, String> {
    ids.into_iter().map(|s| parse_uuid(&s)).collect()
}

#[tauri::command]
pub fn list_scenes(state: tauri::State<'_, AppState>) -> Result<Vec<Scene>, String> {
    let registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    Ok(scene_service::list_all(&registry))
}

#[tauri::command]
pub fn create_scene(
    state: tauri::State<'_, AppState>,
    name: String,
    color: String,
) -> Result<Scene, String> {
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    let scene = scene_service::create(&mut registry, name, color).map_err(String::from)?;
    registry_store::save(&registry).map_err(String::from)?;
    Ok(scene)
}

#[tauri::command]
pub fn update_scene(
    state: tauri::State<'_, AppState>,
    id: String,
    name: String,
    skills: Vec<String>,
    color: String,
) -> Result<Scene, String> {
    let id = parse_uuid(&id)?;
    let skills = parse_uuid_vec(skills)?;
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    let scene =
        scene_service::update(&mut registry, id, name, skills, color).map_err(String::from)?;
    registry_store::save(&registry).map_err(String::from)?;
    symlink_service::apply_current_state(&registry, &state.adapters).map_err(String::from)?;
    Ok(scene)
}

#[tauri::command]
pub fn delete_scene(state: tauri::State<'_, AppState>, id: String) -> Result<(), String> {
    let id = parse_uuid(&id)?;
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    scene_service::delete(&mut registry, id).map_err(String::from)?;
    registry_store::save(&registry).map_err(String::from)?;
    symlink_service::apply_current_state(&registry, &state.adapters).map_err(String::from)?;
    Ok(())
}

#[tauri::command]
pub fn activate_scene(state: tauri::State<'_, AppState>, id: String) -> Result<(), String> {
    let id = parse_uuid(&id)?;
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    scene_service::activate(&mut registry, id).map_err(String::from)?;
    registry_store::save(&registry).map_err(String::from)?;
    symlink_service::apply_current_state(&registry, &state.adapters).map_err(String::from)?;
    Ok(())
}

#[tauri::command]
pub fn update_base_skills(
    state: tauri::State<'_, AppState>,
    ids: Vec<String>,
) -> Result<Vec<String>, String> {
    let ids = parse_uuid_vec(ids)?;
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    let updated = scene_service::update_base_skills(&mut registry, ids).map_err(String::from)?;
    registry_store::save(&registry).map_err(String::from)?;
    symlink_service::apply_current_state(&registry, &state.adapters).map_err(String::from)?;
    Ok(updated.into_iter().map(|id| id.to_string()).collect())
}
