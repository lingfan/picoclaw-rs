//! Agent implementation

use super::session::SessionManager;
use crate::bus::MessageBus;
use crate::config::Config;
use crate::providers::{LLMProvider, ChatMessage, ChatCompletionRequest, ToolDefinition};
use crate::tools::{ToolRegistry, ToolContext};
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Agent loop that processes messages
pub struct AgentLoop {
    config: Config,
    message_bus: Arc<MessageBus>,
    provider: Box<dyn LLMProvider + Send + Sync>,
    tool_registry: Arc<RwLock<ToolRegistry>>,
    session_manager: SessionManager,
}

impl AgentLoop {
    /// Create a new agent loop
    pub fn new(
        config: Config,
        message_bus: Arc<MessageBus>,
        provider: Box<dyn LLMProvider + Send + Sync>,
    ) -> Self {
        let workspace = config.workspace_path();
        let tool_registry = Arc::new(RwLock::new(ToolRegistry::new()));
        let session_manager = SessionManager::new(workspace);
        
        Self {
            config,
            message_bus,
            provider,
            tool_registry,
            session_manager,
        }
    }
    
    /// Initialize the agent
    pub async fn init(&self) -> Result<()> {
        // Initialize tools
        let mut registry = self.tool_registry.write().await;
        
        let workspace = self.config.workspace_path().to_string_lossy().to_string();
        
        // Register built-in tools
        registry.register(Box::new(crate::tools::WebSearchTool::new(
            self.config.tools.web.search.api_key.clone()
        )));
        registry.register(Box::new(crate::tools::FileReadTool::new(workspace.clone())));
        registry.register(Box::new(crate::tools::FileWriteTool::new(workspace.clone())));
        registry.register(Box::new(crate::tools::ShellTool::new(workspace.clone())));
        registry.register(Box::new(crate::tools::MemoryTool::new(workspace)));
        
        Ok(())
    }
    
    /// Get startup info
    pub fn get_startup_info(&self) -> serde_json::Value {
        serde_json::json!({
            "tools": {
                "count": 4,
            },
            "skills": {
                "total": 0,
                "available": 0,
            }
        })
    }
    
    /// Process a message directly (for CLI)
    pub async fn process_direct(&self, message: &str, session_key: &str) -> Result<String> {
        // Get or create session
        let session = self.session_manager.get_or_create(session_key);
        
        // Build system prompt
        let system_prompt = self.build_system_prompt().await;
        
        // Build messages
        let mut messages = vec![ChatMessage::system(&system_prompt)];
        
        // Add conversation history
        {
            let session_guard = session.read().await;
            let history = session_guard.get_history();
            for msg in history {
                messages.push(msg.clone());
            }
        }
        
        // Add user message
        messages.push(ChatMessage::user(message));
        
        // Get tools
        let registry = self.tool_registry.read().await;
        let tools: Vec<ToolDefinition> = registry.get_tool_definitions();
        
        // Create request
        let request = ChatCompletionRequest {
            model: self.config.agents.defaults.model.clone(),
            messages,
            max_tokens: Some(self.config.agents.defaults.max_tokens),
            temperature: Some(self.config.agents.defaults.temperature),
            tools: Some(tools),
            tool_choice: Some("auto".to_string()),
        };
        
        // Call LLM
        let response = self.provider.chat_completion(request).await?;
        
        // Process response
        if let Some(choice) = response.choices.first() {
            // Handle tool calls
            if !choice.message.tool_calls.is_empty() {
                return self.handle_tool_calls(&choice.message.tool_calls, session_key).await;
            }
            
            // Return text response
            let content = choice.message.content.clone().unwrap_or_default();
            
            // Save to session
            session.write().await.add_message(ChatMessage::user(message));
            session.write().await.add_message(ChatMessage::assistant(&content));
            
            Ok(content)
        } else {
            Ok("No response generated.".to_string())
        }
    }
    
    /// Handle tool calls
    async fn handle_tool_calls(
        &self,
        tool_calls: &[crate::providers::ToolCall],
        session_key: &str,
    ) -> Result<String> {
        let mut results = Vec::new();
        
        let ctx = ToolContext {
            workspace: self.config.workspace_path().to_string_lossy().to_string(),
            session_id: session_key.to_string(),
            ..Default::default()
        };
        
        let registry = self.tool_registry.read().await;
        
        for tool_call in tool_calls {
            let args: serde_json::Value = serde_json::from_str(&tool_call.function.arguments)
                .unwrap_or(serde_json::Value::Null);
            
            let result = registry.execute(&tool_call.function.name, args, &ctx).await
                .unwrap_or_else(|e| format!("Error: {}", e));
            
            results.push(format!("Tool {} result:\n{}", tool_call.function.name, result));
        }
        
        Ok(results.join("\n\n"))
    }
    
    /// Build system prompt
    async fn build_system_prompt(&self) -> String {
        let mut prompt = String::new();
        
        // Add identity
        prompt.push_str("You are PicoClaw, a helpful AI assistant.\n\n");
        
        // Add instructions
        prompt.push_str("## Guidelines\n\n");
        prompt.push_str("- Be helpful, concise, and accurate\n");
        prompt.push_str("- Use tools when appropriate to help the user\n");
        prompt.push_str("- Remember important information using the memory tool\n");
        prompt.push_str("- Ask for clarification when needed\n\n");
        
        // Add available tools
        let registry = self.tool_registry.read().await;
        prompt.push_str("## Available Tools\n\n");
        for tool_name in registry.list() {
            if let Some(tool) = registry.get(tool_name) {
                prompt.push_str(&format!("- {}: {}\n", tool.name(), tool.description()));
            }
        }
        
        prompt
    }
    
    /// Run the agent loop
    pub async fn run(&self) {
        // Take ownership of the incoming receiver
        let mut receiver = match self.message_bus.take_incoming_receiver().await {
            Some(rx) => rx,
            None => {
                tracing::error!("Failed to get message receiver");
                return;
            }
        };
        
        tracing::info!("Agent loop started");
        
        while let Some(message) = receiver.recv().await {
            match self.process_direct(&message.content, &message.session_id).await {
                Ok(response) => {
                    let reply = crate::bus::Response {
                        target: message.source.clone(),
                        target_id: message.user_id.clone(),
                        content: response,
                        reply_to: Some(message.id.clone()),
                    };
                    
                    if let Err(e) = self.message_bus.send_response(reply) {
                        tracing::error!("Failed to send response: {}", e);
                    }
                }
                Err(e) => {
                    tracing::error!("Failed to process message: {}", e);
                }
            }
        }
        
        tracing::info!("Agent loop stopped");
    }
    
    /// Stop the agent loop
    pub fn stop(&self) {
        // The loop will stop when the receiver is dropped
    }
    
    /// Register a tool
    pub fn register_tool(&self, tool: Box<dyn crate::tools::Tool>) {
        let mut registry = self.tool_registry.blocking_write();
        registry.register(tool);
    }
}
