use std::path::PathBuf;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum SkillDeckError {
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    SerdeError(#[from] serde_json::Error),

    #[error("Skill not found: {id}")]
    SkillNotFound { id: Uuid },

    #[error("Scene not found: {id}")]
    SceneNotFound { id: Uuid },

    #[error("Symlink conflict at: {path}")]
    SymlinkConflict { path: PathBuf },

    #[error("Platform unavailable: {platform}")]
    PlatformUnavailable { platform: String },

    #[error("Registry is corrupt: {message}")]
    RegistryCorrupt { message: String },

    #[error("Tauri error: {0}")]
    TauriError(String),
}

impl From<tauri::Error> for SkillDeckError {
    fn from(e: tauri::Error) -> Self {
        SkillDeckError::TauriError(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, SkillDeckError>;

impl From<SkillDeckError> for String {
    fn from(value: SkillDeckError) -> Self {
        value.to_string()
    }
}
