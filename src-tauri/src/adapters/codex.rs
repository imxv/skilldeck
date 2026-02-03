use std::path::PathBuf;
use crate::errors::Result;
use crate::fs::paths::{platform_skills_dir, PLATFORM_CODEX};
use super::traits::PlatformAdapter;

#[derive(Debug, Default)]
pub struct CodexAdapter;

impl PlatformAdapter for CodexAdapter {
    fn id(&self) -> &'static str {
        PLATFORM_CODEX
    }

    fn display_name(&self) -> &'static str {
        "Codex"
    }

    fn skills_dir(&self) -> PathBuf {
        platform_skills_dir(self.id()).unwrap_or_else(|_| PathBuf::from("."))
    }

    fn validate(&self) -> Result<()> {
        let dir = platform_skills_dir(self.id())?;
        std::fs::create_dir_all(dir)?;
        Ok(())
    }
}
