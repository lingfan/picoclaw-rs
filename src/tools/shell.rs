//! Shell command execution tool

use super::tool::*;
use async_trait::async_trait;
use serde_json::{json, Value};
use anyhow::Result;

/// Shell command execution tool
pub struct ShellTool {
    workspace: String,
}

impl ShellTool {
    pub fn new(workspace: String) -> Self {
        Self { workspace }
    }
}

#[async_trait]
impl Tool for ShellTool {
    fn name(&self) -> &str {
        "shell"
    }
    
    fn description(&self) -> &str {
        "Execute a shell command in the workspace directory. Use with caution."
    }
    
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "The shell command to execute"
                },
                "timeout": {
                    "type": "integer",
                    "description": "Timeout in seconds (default: 30)",
                    "default": 30
                }
            },
            "required": ["command"]
        })
    }
    
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String> {
        let command = args.get("command")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'command' parameter"))?;
        
        let timeout_secs = args.get("timeout")
            .and_then(|v| v.as_u64())
            .unwrap_or(30);
        
        // Security: block dangerous commands
        let dangerous_commands = ["rm -rf /", "mkfs", "dd if=", "> /dev/sd", "chmod 777 /"];
        for dangerous in dangerous_commands {
            if command.contains(dangerous) {
                return Ok("Error: Dangerous command blocked for safety.".to_string());
            }
        }
        
        let output = tokio::time::timeout(
            std::time::Duration::from_secs(timeout_secs),
            tokio::process::Command::new("sh")
                .arg("-c")
                .arg(command)
                .current_dir(&self.workspace)
                .output()
        )
        .await
        .map_err(|_| anyhow::anyhow!("Command execution timed out"))?
        .map_err(|e| anyhow::anyhow!("Failed to execute command: {}", e))?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        
        let mut result = format!("Command: {}\n", command);
        
        if !stdout.is_empty() {
            result.push_str(&format!("\nStdout:\n{}\n", stdout));
        }
        
        if !stderr.is_empty() {
            result.push_str(&format!("\nStderr:\n{}\n", stderr));
        }
        
        result.push_str(&format!("\nExit code: {}", output.status.code().unwrap_or(-1)));
        
        Ok(result)
    }
}
