use uuid::Uuid;
use crate::errors::{Result, SkillDeckError};
use crate::models::{Registry, Scene};
use crate::services::skill_service;

pub fn list_all(registry: &Registry) -> Vec<Scene> {
    let mut scenes: Vec<Scene> = registry.scenes.values().cloned().collect();
    scenes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    scenes
}

pub fn create(registry: &mut Registry, name: String, color: String) -> Result<Scene> {
    let scene = Scene::new(name, color);
    registry.scenes.insert(scene.id, scene.clone());
    Ok(scene)
}

pub fn update(
    registry: &mut Registry,
    id: Uuid,
    name: String,
    skills: Vec<Uuid>,
    color: String,
) -> Result<Scene> {
    let validated_skills = skill_service::validate_skill_ids_exist(registry, skills);
    let scene = registry
        .scenes
        .get_mut(&id)
        .ok_or(SkillDeckError::SceneNotFound { id })?;
    scene.name = name;
    scene.color = color;
    scene.skills = validated_skills;
    Ok(scene.clone())
}

pub fn delete(registry: &mut Registry, id: Uuid) -> Result<()> {
    registry
        .scenes
        .remove(&id)
        .ok_or(SkillDeckError::SceneNotFound { id })?;
    if registry.active_scene == Some(id) {
        registry.active_scene = None;
    }
    Ok(())
}

pub fn activate(registry: &mut Registry, id: Uuid) -> Result<()> {
    if !registry.scenes.contains_key(&id) {
        return Err(SkillDeckError::SceneNotFound { id });
    }
    registry.active_scene = Some(id);
    Ok(())
}

pub fn update_base_skills(registry: &mut Registry, ids: Vec<Uuid>) -> Result<Vec<Uuid>> {
    let ids = skill_service::validate_skill_ids_exist(registry, ids);
    registry.base_skills = ids.clone();
    Ok(ids)
}
