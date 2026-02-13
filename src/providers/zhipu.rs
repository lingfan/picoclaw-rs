//! Zhipu AI provider implementation

use super::provider::*;
use async_trait::async_trait;
use anyhow::{Result, Context};
use reqwest::Client;

/// Zhipu AI provider
pub struct ZhipuProvider {
    api_key: String,
    api_base: String,
    client: Client,
}

impl ZhipuProvider {
    pub fn new(api_key: String, api_base: String) -> Self {
        Self {
            api_key,
            api_base,
            client: Client::new(),
        }
    }
}

#[async_trait]
impl LLMProvider for ZhipuProvider {
    async fn chat_completion(&self, request: ChatCompletionRequest) -> Result<ChatCompletionResponse> {
        let url = format!("{}/chat/completions", self.api_base);
        
        let response = self.client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to send request to Zhipu API")?;
        
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Zhipu API error: {} - {}", status, body);
        }
        
        let response: ChatCompletionResponse = response
            .json()
            .await
            .context("Failed to parse Zhipu response")?;
        
        Ok(response)
    }
    
    fn name(&self) -> &str {
        "zhipu"
    }
    
    fn models(&self) -> Vec<&str> {
        vec![
            "glm-4.7",
            "glm-4-plus",
            "glm-4",
            "glm-4-flash",
            "glm-4-air",
            "glm-4-airx",
        ]
    }
}
