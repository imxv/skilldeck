use std::path::PathBuf;
use crate::errors::{Result, SkillDeckError};
use crate::models::Registry;

fn ensure_dirs() -> Result<()> {
    std::fs::create_dir_all(crate::fs::paths::skilldeck_dir()?)?;
    std::fs::create_dir_all(crate::fs::paths::skills_dir()?)?;
    Ok(())
}

fn read_registry_file(path: &PathBuf) -> Result<Registry> {
    let bytes = std::fs::read(path)?;
    let s = String::from_utf8_lossy(&bytes);
    serde_json::from_str::<Registry>(&s).map_err(|e| SkillDeckError::RegistryCorrupt {
        message: e.to_string(),
    })
}

pub fn init_if_not_exists() -> Result<()> {
    ensure_dirs()?;
    let path = crate::fs::paths::registry_path()?;
    if path.exists() {
        return Ok(());
    }
    save(&Registry::default())
}

pub fn load() -> Result<Registry> {
    ensure_dirs()?;
    let path = crate::fs::paths::registry_path()?;
    if !path.exists() {
        init_if_not_exists()?;
    }
    read_registry_file(&path)
}

pub fn save(registry: &Registry) -> Result<()> {
    ensure_dirs()?;
    let path = crate::fs::paths::registry_path()?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(registry)?;
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}
