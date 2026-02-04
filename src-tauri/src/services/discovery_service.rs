use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use serde::Serialize;
use crate::adapters::PlatformAdapter;
use crate::errors::Result;
use crate::models::Registry;

/// Single platform occurrence of a skill
#[derive(Debug, Clone)]
struct SkillOccurrence {
    path: PathBuf,
    content_path: PathBuf,
    platform: String,
    is_dir: bool,
}

/// Discovered skill with all platform sources merged
#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredSkill {
    pub name: String,
    /// Primary path (first discovered)
    pub path: PathBuf,
    /// Primary content path for reading
    pub content_path: PathBuf,
    /// All platforms where this skill exists
    pub platforms: Vec<String>,
    pub is_dir: bool,
}

const SKIP_ENTRIES: &[&str] = &[".DS_Store", ".system", ".git"];

pub fn scan_all(
    adapters: &[Box<dyn PlatformAdapter>],
    registry: &Registry,
) -> Result<Vec<DiscoveredSkill>> {
    let existing_names: HashSet<String> = registry
        .skills
        .values()
        .map(|s| s.name.to_lowercase())
        .collect();

    // Group by skill name (case-insensitive)
    let mut by_name: HashMap<String, Vec<SkillOccurrence>> = HashMap::new();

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

            // Skip if already in registry
            if existing_names.contains(&name.to_lowercase()) {
                continue;
            }

            let key = name.to_lowercase();
            by_name.entry(key).or_default().push(SkillOccurrence {
                path,
                content_path,
                platform: platform_id.to_string(),
                is_dir,
            });
        }
    }

    // Merge occurrences into single DiscoveredSkill per name
    let mut discovered: Vec<DiscoveredSkill> = by_name
        .into_iter()
        .map(|(_, mut occs)| {
            // Use first occurrence as primary
            let first = occs.remove(0);
            let mut platforms = vec![first.platform];
            for occ in occs {
                if !platforms.contains(&occ.platform) {
                    platforms.push(occ.platform);
                }
            }
            // Extract display name from path
            let name = first
                .path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| {
                    if first.is_dir {
                        n.to_string()
                    } else {
                        n.strip_suffix(".md").unwrap_or(n).to_string()
                    }
                })
                .unwrap_or_default();

            DiscoveredSkill {
                name,
                path: first.path,
                content_path: first.content_path,
                platforms,
                is_dir: first.is_dir,
            }
        })
        .collect();

    discovered.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(discovered)
}
