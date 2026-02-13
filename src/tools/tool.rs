//! Tool trait and common structures

use async_trait::async_trait;
use serde_json::Value;
use anyhow::Result;
use std::collections::HashMap;

use super::{WebSearchTool, FileReadTool, FileWriteTool, ShellTool, MemoryTool};

/// Tool execution context
#[derive(Debug, Clone)]
pub struct ToolContext {
    pub workspace: String,
    pub session_id: String,
    pub user_id: Option<String>,
    pub channel: Option<String>,
    pub metadata: HashMap<String, String>,
}

impl Default for ToolContext {
    fn default() -> Self {
        Self {
            workspace: String::new(),
            session_id: String::new(),
            user_id: None,
            channel: None,
            metadata: HashMap::new(),
        }
    }
}

/// Tool definition for LLM
#[derive(Debug, Clone)]
pub struct ToolInfo {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

/// Tool trait
#[async_trait]
pub trait Tool: Send + Sync {
    /// Get tool name
    fn name(&self) -> &str;
    
    /// Get tool description
    fn description(&self) -> &str;
    
    /// Get tool parameters schema (JSON Schema format)
    fn parameters(&self) -> Value;
    
    /// Execute the tool
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String>;
    
    /// Get tool info for LLM
    fn to_tool_info(&self) -> ToolInfo {
        ToolInfo {
            name: self.name().to_string(),
            description: self.description().to_string(),
            parameters: self.parameters(),
        }
    }
}

/// Tool registry
pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }
    
    /// Register a tool
    pub fn register(&mut self, tool: Box<dyn Tool>) {
        self.tools.insert(tool.name().to_string(), tool);
    }
    
    /// Get a tool by name
    pub fn get(&self, name: &str) -> Option<&Box<dyn Tool>> {
        self.tools.get(name)
    }
    
    /// Get all tool definitions for LLM
    pub fn get_tool_definitions(&self) -> Vec<crate::providers::ToolDefinition> {
        self.tools.values()
            .map(|tool| {
                crate::providers::ToolDefinition::new(
                    tool.name(),
                    tool.description(),
                    tool.parameters(),
                )
            })
            .collect()
    }
    
    /// Execute a tool by name
    pub async fn execute(&self, name: &str, args: Value, ctx: &ToolContext) -> Result<String> {
        let tool = self.tools.get(name)
            .ok_or_else(|| anyhow::anyhow!("Tool not found: {}", name))?;
        tool.execute(args, ctx).await
    }
    
    /// List all registered tools
    pub fn list(&self) -> Vec<&str> {
        self.tools.keys().map(|s| s.as_str()).collect()
    }
    
    /// Get number of registered tools
    pub fn len(&self) -> usize {
        self.tools.len()
    }
    
    /// Check if registry is empty
    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Create default tool registry with built-in tools
pub fn create_default_registry(workspace: &str) -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    
    // Register built-in tools
    registry.register(Box::new(WebSearchTool::new(String::new())));
    registry.register(Box::new(FileReadTool::new(workspace.to_string())));
    registry.register(Box::new(FileWriteTool::new(workspace.to_string())));
    registry.register(Box::new(ShellTool::new(workspace.to_string())));
    registry.register(Box::new(MemoryTool::new(workspace.to_string())));
    
    registry
}
