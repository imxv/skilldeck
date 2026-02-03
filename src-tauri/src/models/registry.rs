use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use super::{Scene, Skill};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EditorMode {
    #[default]
    Internal,
    External,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub editor_mode: EditorMode,
    pub external_editor: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            editor_mode: EditorMode::Internal,
            external_editor: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Registry {
    pub version: u32,
    pub skills: HashMap<Uuid, Skill>,
    pub scenes: HashMap<Uuid, Scene>,
    pub base_skills: Vec<Uuid>,
    pub active_scene: Option<Uuid>,
    pub settings: Settings,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            version: 1,
            skills: HashMap::new(),
            scenes: HashMap::new(),
            base_skills: Vec::new(),
            active_scene: None,
            settings: Settings::default(),
        }
    }
}
