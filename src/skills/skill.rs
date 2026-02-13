//! Skill definition

use serde::{Deserialize, Serialize};

/// Skill metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub version: String,
    pub author: Option<String>,
    pub tags: Vec<String>,
    pub source: SkillSource,
}

/// Source of the skill
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SkillSource {
    Builtin,
    Workspace,
    GitHub(String),
}

/// Skill content
#[derive(Debug, Clone)]
pub struct SkillContent {
    pub skill: Skill,
    pub prompt: String,
    pub tools: Vec<String>,
}

impl Skill {
    /// Create a new skill
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            version: "1.0.0".to_string(),
            author: None,
            tags: Vec::new(),
            source: SkillSource::Builtin,
        }
    }
}
