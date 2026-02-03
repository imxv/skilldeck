use std::collections::HashSet;
use std::path::PathBuf;
use serde::Serialize;
use crate::adapters::PlatformAdapter;
use crate::errors::Result;
use crate::models::Registry;

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredSkill {
    pub name: String,
    pub path: PathBuf,
    pub content_path: PathBuf,
    pub platform: String,
    pub is_dir: bool,
}

const SKIP_ENTRIES: &[&str] = &[".DS_Store", ".system", ".git"];

pub fn scan_all(
    adapters: &[Box<dyn PlatformAdapter>],
    registry: &Registry,
) -> Result<Vec<DiscoveredSkill>> {
    let existing_paths: HashSet<PathBuf> = registry
        .skills
        .values()
        .map(|s| s.source_path.clone())
        .collect();

    let mut discovered = Vec::new();

    for adapter in adapters {
        let platform_id = adapter.id();
        let skills_dir = adapter.skills_dir();

        if !skills_dir.is_dir() {
            continue;
        }

        let entries = match std::fs::read_dir(&skills_dir) {
            Ok(e) => e,
            Err(_) => continue,
        };

        for entry in entries.flatten() {
            let path = entry.path();
            let file_name = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n.to_string(),
                None => continue,
            };

            if SKIP_ENTRIES.iter().any(|s| file_name == *s) {
                continue;
            }

            if crate::fs::symlink::is_owned_symlink(&path).unwrap_or(false) {
                continue;
            }

            let (name, content_path, is_dir) = if path.is_dir() {
                let skill_md = path.join("SKILL.md");
                if !skill_md.exists() {
                    continue;
                }
                (file_name, skill_md, true)
            } else if path.extension().map(|e| e == "md").unwrap_or(false) {
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&file_name)
                    .to_string();
                (name, path.clone(), false)
            } else {
                continue;
            };

            if existing_paths.contains(&content_path) {
                continue;
            }

            discovered.push(DiscoveredSkill {
                name,
                path,
                content_path,
                platform: platform_id.to_string(),
                is_dir,
            });
        }
    }

    discovered.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(discovered)
}
