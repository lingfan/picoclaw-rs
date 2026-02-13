//! Memory management tool

use super::tool::*;
use async_trait::async_trait;
use serde_json::{json, Value};
use anyhow::{Result, Context};
use std::path::PathBuf;

/// Memory tool for long-term memory management
pub struct MemoryTool {
    workspace: String,
}

impl MemoryTool {
    pub fn new(workspace: String) -> Self {
        Self { workspace }
    }
    
    fn memory_path(&self) -> PathBuf {
        PathBuf::from(&self.workspace).join("memory").join("MEMORY.md")
    }
}

#[async_trait]
impl Tool for MemoryTool {
    fn name(&self) -> &str {
        "memory"
    }
    
    fn description(&self) -> &str {
        "Read or write to long-term memory. Use this to remember important information across sessions."
    }
    
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["read", "write", "append"],
                    "description": "Action to perform on memory"
                },
                "content": {
                    "type": "string",
                    "description": "Content to write or append (required for write/append actions)"
                },
                "section": {
                    "type": "string",
                    "description": "Section to append to (optional, for append action)"
                }
            },
            "required": ["action"]
        })
    }
    
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String> {
        let action = args.get("action")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'action' parameter"))?;
        
        let memory_path = self.memory_path();
        
        // Ensure memory directory exists
        if let Some(parent) = memory_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .context("Failed to create memory directory")?;
        }
        
        match action {
            "read" => {
                if memory_path.exists() {
                    let content = tokio::fs::read_to_string(&memory_path)
                        .await
                        .context("Failed to read memory")?;
                    Ok(format!("Memory contents:\n\n{}", content))
                } else {
                    Ok("Memory is empty. No memories stored yet.".to_string())
                }
            }
            "write" => {
                let content = args.get("content")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow::anyhow!("Missing 'content' parameter for write action"))?;
                
                tokio::fs::write(&memory_path, content)
                    .await
                    .context("Failed to write memory")?;
                
                Ok("Memory updated successfully.".to_string())
            }
            "append" => {
                let content = args.get("content")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow::anyhow!("Missing 'content' parameter for append action"))?;
                
                let section = args.get("section")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Notes");
                
                let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M");
                
                let entry = format!("\n## {} - {}\n{}\n", section, timestamp, content);
                
                let existing = if memory_path.exists() {
                    tokio::fs::read_to_string(&memory_path).await.unwrap_or_default()
                } else {
                    "# Long-term Memory\n\nThis file stores important information that should persist across sessions.\n".to_string()
                };
                
                tokio::fs::write(&memory_path, existing + &entry)
                    .await
                    .context("Failed to append to memory")?;
                
                Ok(format!("Added to memory under section '{}'.", section))
            }
            _ => Ok(format!("Unknown action: {}", action))
        }
    }
}
