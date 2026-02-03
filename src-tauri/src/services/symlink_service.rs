use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use uuid::Uuid;
use crate::adapters::PlatformAdapter;
use crate::errors::{Result, SkillDeckError};
use crate::models::{Registry, Skill};

fn platform_enabled(skill: &Skill, platform_id: &str) -> bool {
    skill.platforms.get(platform_id).copied().unwrap_or(true)
}

fn sanitize_filename(name: &str) -> String {
    let trimmed = name.trim();
    let mut out = String::with_capacity(trimmed.len().max(8));
    for ch in trimmed.chars() {
        if ch == '/' || ch == '\\' || ch == ':' {
            out.push('_');
        } else if ch.is_control() {
            continue;
        } else {
            out.push(ch);
        }
    }
    let out = out.trim().to_string();
    if out.is_empty() { "skill".to_string() } else { out }
}

fn short_id(id: Uuid) -> String {
    id.to_string().chars().take(8).collect()
}

fn pick_link_path(
    platform_dir: &Path,
    skill: &Skill,
    used_names: &mut HashSet<String>,
) -> Result<PathBuf> {
    let base = sanitize_filename(&skill.name);

    let mut candidates = VecDeque::new();
    if skill.is_dir {
        candidates.push_back(base.clone());
        candidates.push_back(format!("{base}-{}", short_id(skill.id)));
        for n in 2..=50 {
            candidates.push_back(format!("{base}-{n}"));
        }
    } else {
        let base_md = if base.to_lowercase().ends_with(".md") {
            base.clone()
        } else {
            format!("{base}.md")
        };
        candidates.push_back(base_md);
        candidates.push_back(format!("{base}-{}.md", short_id(skill.id)));
        for n in 2..=50 {
            candidates.push_back(format!("{base}-{n}.md"));
        }
    }

    while let Some(candidate) = candidates.pop_front() {
        if used_names.contains(&candidate) {
            continue;
        }
        let dest = platform_dir.join(&candidate);
        let ok = if dest.exists() {
            crate::fs::symlink::is_owned_symlink(&dest).unwrap_or(false)
        } else {
            true
        };
        if ok {
            used_names.insert(candidate);
            return Ok(dest);
        }
    }

    Err(SkillDeckError::SymlinkConflict { path: platform_dir.to_path_buf() })
}

fn desired_skill_ids(registry: &Registry) -> HashSet<Uuid> {
    let mut ids: HashSet<Uuid> = registry.base_skills.iter().copied().collect();
    if let Some(scene_id) = registry.active_scene {
        if let Some(scene) = registry.scenes.get(&scene_id) {
            ids.extend(scene.skills.iter().copied());
        }
    }
    ids
}

pub fn apply_current_state(
    registry: &Registry,
    adapters: &[Box<dyn PlatformAdapter>],
) -> Result<()> {
    let desired_ids = desired_skill_ids(registry);

    for adapter in adapters {
        adapter.validate()?;
        let platform_id = adapter.id();
        let platform_dir = adapter.skills_dir();

        let mut desired_paths: HashSet<PathBuf> = HashSet::new();
        let mut used_names: HashSet<String> = HashSet::new();

        for id in desired_ids.iter().copied() {
            let Some(skill) = registry.skills.get(&id) else { continue };
            if !platform_enabled(skill, platform_id) {
                continue;
            }

            let dest = pick_link_path(&platform_dir, skill, &mut used_names)?;
            crate::fs::symlink::ensure_symlink(&skill.source_path, &dest)?;
            desired_paths.insert(dest);
        }

        if platform_dir.is_dir() {
            for entry in std::fs::read_dir(&platform_dir)? {
                let path = entry?.path();
                if crate::fs::symlink::is_owned_symlink(&path)?
                    && !desired_paths.contains(&path)
                {
                    crate::fs::symlink::remove_owned_symlink(&path)?;
                }
            }
        }
    }

    Ok(())
}
