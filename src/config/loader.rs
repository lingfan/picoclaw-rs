//! Configuration loader module

use super::{Config, get_config_path};
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

/// Load configuration from file
pub fn load_config(path: &Path) -> Result<Config> {
    let mut config = Config::default();
    
    if !path.exists() {
        return Ok(config);
    }
    
    let data = fs::read_to_string(path)
        .with_context(|| format!("Failed to read config file: {:?}", path))?;
    
    config = serde_json::from_str(&data)
        .with_context(|| "Failed to parse config file")?;
    
    // Override with environment variables
    apply_env_vars(&mut config)?;
    
    Ok(config)
}

/// Save configuration to file
pub fn save_config(path: &Path, config: &Config) -> Result<()> {
    let parent = path.parent()
        .ok_or_else(|| anyhow::anyhow!("Invalid config path"))?;
    
    fs::create_dir_all(parent)
        .with_context(|| "Failed to create config directory")?;
    
    let data = serde_json::to_string_pretty(config)
        .with_context(|| "Failed to serialize config")?;
    
    fs::write(path, data)
        .with_context(|| "Failed to write config file")?;
    
    Ok(())
}

/// Apply environment variables to configuration
fn apply_env_vars(config: &mut Config) -> Result<()> {
    // Provider API keys from environment
    if let Ok(key) = std::env::var("PICOCLAW_OPENROUTER_API_KEY") {
        config.providers.openrouter.api_key = key;
    }
    if let Ok(key) = std::env::var("PICOCLAW_OPENAI_API_KEY") {
        config.providers.openai.api_key = key;
    }
    if let Ok(key) = std::env::var("PICOCLAW_ANTHROPIC_API_KEY") {
        config.providers.anthropic.api_key = key;
    }
    if let Ok(key) = std::env::var("PICOCLAW_ZHIPU_API_KEY") {
        config.providers.zhipu.api_key = key;
    }
    if let Ok(key) = std::env::var("PICOCLAW_GEMINI_API_KEY") {
        config.providers.gemini.api_key = key;
    }
    if let Ok(key) = std::env::var("PICOCLAW_GROQ_API_KEY") {
        config.providers.groq.api_key = key;
    }
    if let Ok(key) = std::env::var("PICOCLAW_DEEPSEEK_API_KEY") {
        config.providers.deepseek.api_key = key;
    }
    
    // Telegram token
    if let Ok(token) = std::env::var("PICOCLAW_TELEGRAM_TOKEN") {
        config.channels.telegram.token = token;
        config.channels.telegram.enabled = true;
    }
    
    // Discord token
    if let Ok(token) = std::env::var("PICOCLAW_DISCORD_TOKEN") {
        config.channels.discord.token = token;
        config.channels.discord.enabled = true;
    }
    
    // Model
    if let Ok(model) = std::env::var("PICOCLAW_MODEL") {
        config.agents.defaults.model = model;
    }
    
    // Web search API key
    if let Ok(key) = std::env::var("PICOCLAW_BRAVE_API_KEY") {
        config.tools.web.search.api_key = key;
    }
    
    Ok(())
}

/// Load or create default configuration
pub fn load_or_create() -> Result<Config> {
    let path = get_config_path();
    
    if path.exists() {
        load_config(&path)
    } else {
        let config = Config::default();
        save_config(&path, &config)?;
        Ok(config)
    }
}
