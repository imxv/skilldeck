use std::collections::HashSet;
use std::path::PathBuf;
use chrono::Utc;
use uuid::Uuid;
use crate::errors::{Result, SkillDeckError};
use crate::models::{Registry, Skill};

fn skill_file_path(id: Uuid) -> Result<PathBuf> {
    Ok(crate::fs::paths::skills_dir()?.join(format!("{id}.md")))
}

pub fn list_all(registry: &Registry) -> Vec<Skill> {
    let mut skills: Vec<Skill> = registry.skills.values().cloned().collect();
    skills.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    skills
}

pub fn create(registry: &mut Registry, name: String, content: String) -> Result<Skill> {
    let id = Uuid::new_v4();
    let source_path = skill_file_path(id)?;
    if let Some(parent) = source_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&source_path, &content)?;

    let now = Utc::now();
    let skill = Skill {
        id,
        name,
        source_path: source_path.clone(),
        origin_path: source_path,
        origin_platform: "skilldeck".to_string(),
        tags: Vec::new(),
        managed: true,
        is_dir: false,
        platforms: Default::default(),
        created_at: now,
        updated_at: now,
    };

    registry.skills.insert(skill.id, skill.clone());
    Ok(skill)
}

pub fn adopt(
    registry: &mut Registry,
    name: String,
    source_path: PathBuf,
    origin_platforms: Vec<String>,
    is_dir: bool,
) -> Result<Skill> {
    let id = Uuid::new_v4();
    let now = Utc::now();

    let mut platforms = std::collections::HashMap::new();
    for p in &origin_platforms {
        platforms.insert(p.clone(), true);
    }

    let origin_platform = origin_platforms.first().cloned().unwrap_or_default();

    let skill = Skill {
        id,
        name,
        source_path: source_path.clone(),
        origin_path: source_path,
        origin_platform,
        tags: Vec::new(),
        managed: false,
        is_dir,
        platforms,
        created_at: now,
        updated_at: now,
    };

    registry.skills.insert(skill.id, skill.clone());
    Ok(skill)
}

pub fn update(registry: &mut Registry, id: Uuid, content: String) -> Result<Skill> {
    let skill = registry
        .skills
        .get_mut(&id)
        .ok_or(SkillDeckError::SkillNotFound { id })?;
    std::fs::write(&skill.source_path, &content)?;
    skill.touch();
    Ok(skill.clone())
}

pub fn delete(registry: &mut Registry, id: Uuid) -> Result<()> {
    let removed = registry
        .skills
        .remove(&id)
        .ok_or(SkillDeckError::SkillNotFound { id })?;

    match std::fs::remove_file(&removed.source_path) {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }

    registry.base_skills.retain(|sid| *sid != id);
    for scene in registry.scenes.values_mut() {
        scene.skills.retain(|sid| *sid != id);
    }
    Ok(())
}

pub fn toggle_platform(
    registry: &mut Registry,
    id: Uuid,
    platform: String,
    enabled: bool,
) -> Result<Skill> {
    let skill = registry
        .skills
        .get_mut(&id)
        .ok_or(SkillDeckError::SkillNotFound { id })?;
    skill.platforms.insert(platform, enabled);
    skill.touch();
    Ok(skill.clone())
}

pub fn read_content(registry: &Registry, id: Uuid) -> Result<String> {
    let skill = registry
        .skills
        .get(&id)
        .ok_or(SkillDeckError::SkillNotFound { id })?;
    Ok(std::fs::read_to_string(&skill.source_path)?)
}

pub fn validate_skill_ids_exist(registry: &Registry, ids: Vec<Uuid>) -> Vec<Uuid> {
    let present: HashSet<Uuid> = registry.skills.keys().copied().collect();
    ids.into_iter().filter(|id| present.contains(id)).collect()
}
