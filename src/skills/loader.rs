//! Skill loader implementation

use super::{Skill, SkillContent, SkillSource};
use anyhow::{Result, Context};
use std::path::{Path, PathBuf};
use std::collections::HashMap;

/// Skills loader
pub struct SkillsLoader {
    workspace_skills_dir: PathBuf,
    global_skills_dir: PathBuf,
    builtin_skills_dir: PathBuf,
}

impl SkillsLoader {
    pub fn new(workspace: &str, global_dir: &str, builtin_dir: &str) -> Self {
        Self {
            workspace_skills_dir: PathBuf::from(workspace).join("skills"),
            global_skills_dir: PathBuf::from(global_dir),
            builtin_skills_dir: PathBuf::from(builtin_dir),
        }
    }
    
    /// List all available skills
    pub fn list_skills(&self) -> Vec<Skill> {
        let mut skills = HashMap::new();
        
        // Load from builtin
        if self.builtin_skills_dir.exists() {
            if let Ok(builtin_skills) = self.load_skills_from_dir(&self.builtin_skills_dir, SkillSource::Builtin) {
                for skill in builtin_skills {
                    skills.insert(skill.name.clone(), skill);
                }
            }
        }
        
        // Load from global
        if self.global_skills_dir.exists() {
            if let Ok(global_skills) = self.load_skills_from_dir(&self.global_skills_dir, SkillSource::Builtin) {
                for skill in global_skills {
                    skills.insert(skill.name.clone(), skill);
                }
            }
        }
        
        // Load from workspace (highest priority)
        if self.workspace_skills_dir.exists() {
            if let Ok(workspace_skills) = self.load_skills_from_dir(&self.workspace_skills_dir, SkillSource::Workspace) {
                for skill in workspace_skills {
                    skills.insert(skill.name.clone(), skill);
                }
            }
        }
        
        skills.into_values().collect()
    }
    
    /// Load a specific skill
    pub fn load_skill(&self, name: &str) -> Option<SkillContent> {
        // Try workspace first
        let workspace_path = self.workspace_skills_dir.join(name).join("SKILL.md");
        if workspace_path.exists() {
            if let Ok(content) = self.parse_skill_file(&workspace_path, name) {
                return Some(content);
            }
        }
        
        // Try global
        let global_path = self.global_skills_dir.join(name).join("SKILL.md");
        if global_path.exists() {
            if let Ok(content) = self.parse_skill_file(&global_path, name) {
                return Some(content);
            }
        }
        
        // Try builtin
        let builtin_path = self.builtin_skills_dir.join(name).join("SKILL.md");
        if builtin_path.exists() {
            if let Ok(content) = self.parse_skill_file(&builtin_path, name) {
                return Some(content);
            }
        }
        
        None
    }
    
    /// Load skills from a directory
    fn load_skills_from_dir(&self, dir: &Path, source: SkillSource) -> Result<Vec<Skill>> {
        let mut skills = Vec::new();
        
        let entries = std::fs::read_dir(dir)
            .context("Failed to read skills directory")?;
        
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_dir() {
                let skill_file = path.join("SKILL.md");
                if skill_file.exists() {
                    if let Some(skill_name) = path.file_name().and_then(|n| n.to_str()) {
                        let skill = Skill {
                            name: skill_name.to_string(),
                            description: self.extract_description(&skill_file).unwrap_or_default(),
                            version: "1.0.0".to_string(),
                            author: None,
                            tags: Vec::new(),
                            source: source.clone(),
                        };
                        skills.push(skill);
                    }
                }
            }
        }
        
        Ok(skills)
    }
    
    /// Parse a skill file
    fn parse_skill_file(&self, path: &Path, name: &str) -> Result<SkillContent> {
        let content = std::fs::read_to_string(path)
            .context("Failed to read skill file")?;
        
        let description = self.extract_description_from_content(&content).unwrap_or_default();
        
        Ok(SkillContent {
            skill: Skill {
                name: name.to_string(),
                description,
                version: "1.0.0".to_string(),
                author: None,
                tags: Vec::new(),
                source: SkillSource::Builtin,
            },
            prompt: content.clone(),
            tools: Vec::new(),
        })
    }
    
    /// Extract description from skill file
    fn extract_description(&self, path: &Path) -> Option<String> {
        let content = std::fs::read_to_string(path).ok()?;
        self.extract_description_from_content(&content)
    }
    
    /// Extract description from content
    fn extract_description_from_content(&self, content: &str) -> Option<String> {
        // Look for description in frontmatter or first paragraph
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("description:") {
                return Some(trimmed[12..].trim().to_string());
            }
            if !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with("---") {
                return Some(trimmed.to_string());
            }
        }
        None
    }
}

/// Skill installer
pub struct SkillInstaller {
    workspace_skills_dir: PathBuf,
}

impl SkillInstaller {
    pub fn new(workspace: &str) -> Self {
        Self {
            workspace_skills_dir: PathBuf::from(workspace).join("skills"),
        }
    }
    
    /// Install a skill from GitHub
    pub async fn install_from_github(&self, repo: &str) -> Result<()> {
        // Placeholder for GitHub installation
        anyhow::bail!("GitHub installation not yet implemented")
    }
    
    /// Uninstall a skill
    pub fn uninstall(&self, name: &str) -> Result<()> {
        let skill_dir = self.workspace_skills_dir.join(name);
        if skill_dir.exists() {
            std::fs::remove_dir_all(&skill_dir)
                .context("Failed to remove skill directory")?;
        }
        Ok(())
    }
}
