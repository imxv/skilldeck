use std::path::PathBuf;
use uuid::Uuid;
use crate::errors::SkillDeckError;
use crate::models::Skill;
use crate::services::{discovery_service, registry_store, skill_service, symlink_service};
use crate::AppState;

fn parse_uuid(id: &str) -> Result<Uuid, String> {
    Uuid::parse_str(id).map_err(|_| format!("invalid uuid: {id}"))
}

#[tauri::command]
pub fn list_skills(state: tauri::State<'_, AppState>) -> Result<Vec<Skill>, String> {
    let registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    Ok(skill_service::list_all(&registry))
}

#[tauri::command]
pub fn create_skill(
    state: tauri::State<'_, AppState>,
    name: String,
    content: String,
) -> Result<Skill, String> {
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    let created = skill_service::create(&mut registry, name, content).map_err(String::from)?;
    registry_store::save(&registry).map_err(String::from)?;
    symlink_service::apply_current_state(&registry, &state.adapters).map_err(String::from)?;
    Ok(created)
}

#[tauri::command]
pub fn update_skill(
    state: tauri::State<'_, AppState>,
    id: String,
    content: String,
) -> Result<Skill, String> {
    let id = parse_uuid(&id)?;
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    let updated = skill_service::update(&mut registry, id, content).map_err(String::from)?;
    registry_store::save(&registry).map_err(String::from)?;
    symlink_service::apply_current_state(&registry, &state.adapters).map_err(String::from)?;
    Ok(updated)
}

#[tauri::command]
pub fn delete_skill(state: tauri::State<'_, AppState>, id: String) -> Result<(), String> {
    let id = parse_uuid(&id)?;
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    skill_service::delete(&mut registry, id).map_err(String::from)?;
    registry_store::save(&registry).map_err(String::from)?;
    symlink_service::apply_current_state(&registry, &state.adapters).map_err(String::from)?;
    Ok(())
}

#[tauri::command]
pub fn toggle_skill_platform(
    state: tauri::State<'_, AppState>,
    id: String,
    platform: String,
    enabled: bool,
) -> Result<Skill, String> {
    let id = parse_uuid(&id)?;
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    let updated =
        skill_service::toggle_platform(&mut registry, id, platform, enabled).map_err(String::from)?;
    registry_store::save(&registry).map_err(String::from)?;
    symlink_service::apply_current_state(&registry, &state.adapters).map_err(String::from)?;
    Ok(updated)
}

#[tauri::command]
pub fn get_skill_content(state: tauri::State<'_, AppState>, id: String) -> Result<String, String> {
    let id = parse_uuid(&id)?;
    let registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    skill_service::read_content(&registry, id).map_err(|e| match e {
        SkillDeckError::IoError(io) if io.kind() == std::io::ErrorKind::NotFound => {
            "skill content not found".to_string()
        }
        other => String::from(other),
    })
}

#[tauri::command]
pub fn save_skill_content(
    state: tauri::State<'_, AppState>,
    id: String,
    content: String,
) -> Result<(), String> {
    let id = parse_uuid(&id)?;
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    skill_service::update(&mut registry, id, content).map_err(String::from)?;
    registry_store::save(&registry).map_err(String::from)?;
    Ok(())
}

#[tauri::command]
pub fn discover_skills(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<discovery_service::DiscoveredSkill>, String> {
    let registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    discovery_service::scan_all(&state.adapters, &registry).map_err(String::from)
}

#[tauri::command]
pub fn adopt_skill(
    state: tauri::State<'_, AppState>,
    name: String,
    path: String,
    platforms: Vec<String>,
    is_dir: bool,
) -> Result<Skill, String> {
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    let source_path = PathBuf::from(&path);
    let adopted = skill_service::adopt(&mut registry, name, source_path, platforms, is_dir)
        .map_err(String::from)?;
    registry_store::save(&registry).map_err(String::from)?;
    symlink_service::apply_current_state(&registry, &state.adapters).map_err(String::from)?;
    Ok(adopted)
}

#[derive(serde::Deserialize)]
pub struct AdoptRequest {
    pub name: String,
    pub path: String,
    pub platforms: Vec<String>,
    pub is_dir: bool,
}

#[tauri::command]
pub fn adopt_all_skills(
    state: tauri::State<'_, AppState>,
    skills: Vec<AdoptRequest>,
) -> Result<Vec<Skill>, String> {
    let mut registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    let mut adopted = Vec::with_capacity(skills.len());

    for req in skills {
        let source_path = PathBuf::from(&req.path);
        let skill = skill_service::adopt(&mut registry, req.name, source_path, req.platforms, req.is_dir)
            .map_err(String::from)?;
        adopted.push(skill);
    }

    registry_store::save(&registry).map_err(String::from)?;
    symlink_service::apply_current_state(&registry, &state.adapters).map_err(String::from)?;
    Ok(adopted)
}
