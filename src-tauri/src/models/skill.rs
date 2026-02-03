use std::collections::HashMap;
use std::path::PathBuf;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: Uuid,
    pub name: String,
    pub source_path: PathBuf,
    pub origin_path: PathBuf,
    pub origin_platform: String,
    pub tags: Vec<String>,
    pub managed: bool,
    #[serde(default)]
    pub is_dir: bool,
    pub platforms: HashMap<String, bool>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Skill {
    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
    }
}
