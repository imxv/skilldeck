use std::path::PathBuf;
use crate::errors::{Result, SkillDeckError};

pub const PLATFORM_CLAUDE_CODE: &str = "claude_code";
pub const PLATFORM_CODEX: &str = "codex";

pub fn skilldeck_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().ok_or_else(|| SkillDeckError::PlatformUnavailable {
        platform: "home_dir".to_string(),
    })?;
    Ok(home.join(".skilldeck"))
}

pub fn skills_dir() -> Result<PathBuf> {
    Ok(skilldeck_dir()?.join("skills"))
}

pub fn registry_path() -> Result<PathBuf> {
    Ok(skilldeck_dir()?.join("registry.json"))
}

pub fn platform_skills_dir(platform: &str) -> Result<PathBuf> {
    let home = dirs::home_dir().ok_or_else(|| SkillDeckError::PlatformUnavailable {
        platform: "home_dir".to_string(),
    })?;

    match platform {
        PLATFORM_CLAUDE_CODE => Ok(home.join(".claude").join("skills")),
        PLATFORM_CODEX => Ok(home.join(".codex").join("skills")),
        other => Err(SkillDeckError::PlatformUnavailable {
            platform: other.to_string(),
        }),
    }
}
