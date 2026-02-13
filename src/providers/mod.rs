//! LLM Providers module
//! 
//! This module provides interfaces to various LLM providers.

pub mod provider;
pub mod openai;
pub mod anthropic;
pub mod zhipu;

pub use provider::*;
pub use openai::*;
pub use anthropic::*;
pub use zhipu::*;

use crate::config::Config;
use anyhow::{Result, bail};

/// Create a provider based on configuration
pub fn create_provider(config: &Config) -> Result<Box<dyn LLMProvider + Send + Sync>> {
    // Determine which provider to use based on available API keys
    if !config.providers.openrouter.api_key.is_empty() {
        return Ok(Box::new(OpenAIProvider::new(
            config.providers.openrouter.api_key.clone(),
            if config.providers.openrouter.api_base.is_empty() {
                "https://openrouter.ai/api/v1".to_string()
            } else {
                config.providers.openrouter.api_base.clone()
            },
        )));
    }
    
    if !config.providers.zhipu.api_key.is_empty() {
        return Ok(Box::new(ZhipuProvider::new(
            config.providers.zhipu.api_key.clone(),
            config.providers.zhipu.api_base.clone(),
        )));
    }
    
    if !config.providers.openai.api_key.is_empty() {
        return Ok(Box::new(OpenAIProvider::new(
            config.providers.openai.api_key.clone(),
            if config.providers.openai.api_base.is_empty() {
                "https://api.openai.com/v1".to_string()
            } else {
                config.providers.openai.api_base.clone()
            },
        )));
    }
    
    if !config.providers.anthropic.api_key.is_empty() {
        return Ok(Box::new(AnthropicProvider::new(
            config.providers.anthropic.api_key.clone(),
        )));
    }
    
    if !config.providers.deepseek.api_key.is_empty() {
        return Ok(Box::new(OpenAIProvider::new(
            config.providers.deepseek.api_key.clone(),
            config.providers.deepseek.api_base.clone(),
        )));
    }
    
    bail!("No LLM provider configured. Please set an API key in config.json or environment variable.")
}
