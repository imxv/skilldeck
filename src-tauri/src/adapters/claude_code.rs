use std::path::PathBuf;
use crate::errors::Result;
use crate::fs::paths::{platform_skills_dir, PLATFORM_CLAUDE_CODE};
use super::traits::PlatformAdapter;

#[derive(Debug, Default)]
pub struct ClaudeCodeAdapter;

impl PlatformAdapter for ClaudeCodeAdapter {
    fn id(&self) -> &'static str {
        PLATFORM_CLAUDE_CODE
    }

    fn display_name(&self) -> &'static str {
        "Claude Code"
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
