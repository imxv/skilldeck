use std::path::PathBuf;
use crate::errors::Result;

pub trait PlatformAdapter: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn skills_dir(&self) -> PathBuf;
    fn validate(&self) -> Result<()>;
}
