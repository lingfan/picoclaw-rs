//! File operations tools

use super::tool::*;
use async_trait::async_trait;
use serde_json::{json, Value};
use anyhow::{Result, Context};
use std::path::PathBuf;

/// File read tool
pub struct FileReadTool {
    workspace: String,
}

impl FileReadTool {
    pub fn new(workspace: String) -> Self {
        Self { workspace }
    }
    
    fn resolve_path(&self, path: &str) -> PathBuf {
        let path = PathBuf::from(path);
        if path.is_absolute() {
            path
        } else {
            PathBuf::from(&self.workspace).join(path)
        }
    }
}

#[async_trait]
impl Tool for FileReadTool {
    fn name(&self) -> &str {
        "file_read"
    }
    
    fn description(&self) -> &str {
        "Read the contents of a file from the filesystem"
    }
    
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Path to the file to read (relative to workspace or absolute)"
                }
            },
            "required": ["path"]
        })
    }
    
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'path' parameter"))?;
        
        let full_path = self.resolve_path(path);
        
        // Security check: ensure path is within workspace
        let canonical_path = full_path.canonicalize()
            .context("File not found")?;
        let workspace_path = PathBuf::from(&self.workspace).canonicalize()
            .unwrap_or_else(|_| PathBuf::from(&self.workspace));
        
        if !canonical_path.starts_with(&workspace_path) {
            return Ok("Error: Access denied. File is outside workspace.".to_string());
        }
        
        let content = tokio::fs::read_to_string(&canonical_path)
            .await
            .context("Failed to read file")?;
        
        Ok(format!("File: {}\n\n{}", path, content))
    }
}

/// File write tool
pub struct FileWriteTool {
    workspace: String,
}

impl FileWriteTool {
    pub fn new(workspace: String) -> Self {
        Self { workspace }
    }
    
    fn resolve_path(&self, path: &str) -> PathBuf {
        let path = PathBuf::from(path);
        if path.is_absolute() {
            path
        } else {
            PathBuf::from(&self.workspace).join(path)
        }
    }
}

#[async_trait]
impl Tool for FileWriteTool {
    fn name(&self) -> &str {
        "file_write"
    }
    
    fn description(&self) -> &str {
        "Write content to a file in the filesystem"
    }
    
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Path to the file to write (relative to workspace or absolute)"
                },
                "content": {
                    "type": "string",
                    "description": "Content to write to the file"
                }
            },
            "required": ["path", "content"]
        })
    }
    
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'path' parameter"))?;
        
        let content = args.get("content")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'content' parameter"))?;
        
        let full_path = self.resolve_path(path);
        
        // Create parent directories if needed
        if let Some(parent) = full_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .context("Failed to create directory")?;
        }
        
        tokio::fs::write(&full_path, content)
            .await
            .context("Failed to write file")?;
        
        Ok(format!("Successfully wrote {} bytes to {}", content.len(), path))
    }
}

/// File list tool
pub struct FileListTool {
    workspace: String,
}

impl FileListTool {
    pub fn new(workspace: String) -> Self {
        Self { workspace }
    }
}

#[async_trait]
impl Tool for FileListTool {
    fn name(&self) -> &str {
        "file_list"
    }
    
    fn description(&self) -> &str {
        "List files in a directory"
    }
    
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Path to the directory to list (default: workspace root)"
                }
            }
        })
    }
    
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .unwrap_or(".");
        
        let full_path = if path == "." {
            PathBuf::from(&self.workspace)
        } else {
            PathBuf::from(path)
        };
        
        let mut entries = tokio::fs::read_dir(&full_path)
            .await
            .context("Failed to read directory")?;
        
        let mut result = format!("Contents of {}:\n\n", path);
        
        while let Some(entry) = entries.next_entry().await? {
            let name = entry.file_name().to_string_lossy().to_string();
            let file_type = if entry.file_type().await?.is_dir() {
                "📁"
            } else {
                "📄"
            };
            result.push_str(&format!("{} {}\n", file_type, name));
        }
        
        Ok(result)
    }
}
