//! Configuration structures for PicoClaw

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub agents: AgentsConfig,
    pub channels: ChannelsConfig,
    pub providers: ProvidersConfig,
    pub gateway: GatewayConfig,
    pub tools: ToolsConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            agents: AgentsConfig::default(),
            channels: ChannelsConfig::default(),
            providers: ProvidersConfig::default(),
            gateway: GatewayConfig::default(),
            tools: ToolsConfig::default(),
        }
    }
}

impl Config {
    /// Get the workspace path with home directory expanded
    pub fn workspace_path(&self) -> PathBuf {
        expand_home(&self.agents.defaults.workspace)
    }

    /// Get the first available API key
    pub fn get_api_key(&self) -> Option<String> {
        if !self.providers.openrouter.api_key.is_empty() {
            return Some(self.providers.openrouter.api_key.clone());
        }
        if !self.providers.anthropic.api_key.is_empty() {
            return Some(self.providers.anthropic.api_key.clone());
        }
        if !self.providers.openai.api_key.is_empty() {
            return Some(self.providers.openai.api_key.clone());
        }
        if !self.providers.gemini.api_key.is_empty() {
            return Some(self.providers.gemini.api_key.clone());
        }
        if !self.providers.zhipu.api_key.is_empty() {
            return Some(self.providers.zhipu.api_key.clone());
        }
        if !self.providers.groq.api_key.is_empty() {
            return Some(self.providers.groq.api_key.clone());
        }
        None
    }

    /// Get the API base URL for the configured provider
    pub fn get_api_base(&self) -> Option<String> {
        if !self.providers.openrouter.api_key.is_empty() {
            return Some(
                if self.providers.openrouter.api_base.is_empty() {
                    "https://openrouter.ai/api/v1".to_string()
                } else {
                    self.providers.openrouter.api_base.clone()
                }
            );
        }
        if !self.providers.zhipu.api_key.is_empty() {
            return Some(self.providers.zhipu.api_base.clone());
        }
        if !self.providers.openai.api_key.is_empty() {
            return Some(
                if self.providers.openai.api_base.is_empty() {
                    "https://api.openai.com/v1".to_string()
                } else {
                    self.providers.openai.api_base.clone()
                }
            );
        }
        None
    }
}

/// Agent configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentsConfig {
    pub defaults: AgentDefaults,
}

impl Default for AgentsConfig {
    fn default() -> Self {
        Self {
            defaults: AgentDefaults::default(),
        }
    }
}

/// Default agent settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentDefaults {
    pub workspace: String,
    pub restrict_to_workspace: bool,
    pub provider: String,
    pub model: String,
    pub max_tokens: usize,
    pub temperature: f32,
    pub max_tool_iterations: usize,
}

impl Default for AgentDefaults {
    fn default() -> Self {
        Self {
            workspace: "~/.picoclaw/workspace".to_string(),
            restrict_to_workspace: true,
            provider: String::new(),
            model: "glm-4.7".to_string(),
            max_tokens: 8192,
            temperature: 0.7,
            max_tool_iterations: 20,
        }
    }
}

/// Channels configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelsConfig {
    pub telegram: TelegramConfig,
    pub discord: DiscordConfig,
    pub slack: SlackConfig,
    pub qq: QQConfig,
    pub dingtalk: DingTalkConfig,
}

impl Default for ChannelsConfig {
    fn default() -> Self {
        Self {
            telegram: TelegramConfig::default(),
            discord: DiscordConfig::default(),
            slack: SlackConfig::default(),
            qq: QQConfig::default(),
            dingtalk: DingTalkConfig::default(),
        }
    }
}

/// Telegram channel configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegramConfig {
    pub enabled: bool,
    pub token: String,
    #[serde(default)]
    pub proxy: String,
    #[serde(default)]
    pub allow_from: Vec<String>,
}

impl Default for TelegramConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            token: String::new(),
            proxy: String::new(),
            allow_from: Vec::new(),
        }
    }
}

/// Discord channel configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordConfig {
    pub enabled: bool,
    pub token: String,
    #[serde(default)]
    pub allow_from: Vec<String>,
}

impl Default for DiscordConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            token: String::new(),
            allow_from: Vec::new(),
        }
    }
}

/// Slack channel configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlackConfig {
    pub enabled: bool,
    pub bot_token: String,
    pub app_token: String,
    #[serde(default)]
    pub allow_from: Vec<String>,
}

impl Default for SlackConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            bot_token: String::new(),
            app_token: String::new(),
            allow_from: Vec::new(),
        }
    }
}

/// QQ channel configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QQConfig {
    pub enabled: bool,
    pub app_id: String,
    pub app_secret: String,
    #[serde(default)]
    pub allow_from: Vec<String>,
}

impl Default for QQConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            app_id: String::new(),
            app_secret: String::new(),
            allow_from: Vec::new(),
        }
    }
}

/// DingTalk channel configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DingTalkConfig {
    pub enabled: bool,
    pub client_id: String,
    pub client_secret: String,
    #[serde(default)]
    pub allow_from: Vec<String>,
}

impl Default for DingTalkConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            client_id: String::new(),
            client_secret: String::new(),
            allow_from: Vec::new(),
        }
    }
}

/// LLM Providers configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvidersConfig {
    pub anthropic: ProviderConfig,
    pub openai: ProviderConfig,
    pub openrouter: ProviderConfig,
    pub groq: ProviderConfig,
    pub zhipu: ProviderConfig,
    pub gemini: ProviderConfig,
    pub vllm: ProviderConfig,
    pub deepseek: ProviderConfig,
}

impl Default for ProvidersConfig {
    fn default() -> Self {
        Self {
            anthropic: ProviderConfig::default(),
            openai: ProviderConfig::default(),
            openrouter: ProviderConfig::default(),
            groq: ProviderConfig::default(),
            zhipu: ProviderConfig {
                api_base: "https://open.bigmodel.cn/api/paas/v4".to_string(),
                ..Default::default()
            },
            gemini: ProviderConfig::default(),
            vllm: ProviderConfig::default(),
            deepseek: ProviderConfig {
                api_base: "https://api.deepseek.com/v1".to_string(),
                ..Default::default()
            },
        }
    }
}

/// Individual provider configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub api_base: String,
    #[serde(default)]
    pub proxy: String,
    #[serde(default)]
    pub auth_method: String,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            api_base: String::new(),
            proxy: String::new(),
            auth_method: String::new(),
        }
    }
}

/// Gateway configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayConfig {
    pub host: String,
    pub port: u16,
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 18790,
        }
    }
}

/// Tools configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsConfig {
    pub web: WebToolsConfig,
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            web: WebToolsConfig::default(),
        }
    }
}

/// Web tools configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebToolsConfig {
    pub search: WebSearchConfig,
}

impl Default for WebToolsConfig {
    fn default() -> Self {
        Self {
            search: WebSearchConfig::default(),
        }
    }
}

/// Web search configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSearchConfig {
    pub api_key: String,
    pub max_results: usize,
}

impl Default for WebSearchConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            max_results: 5,
        }
    }
}

/// Expand home directory in path
pub fn expand_home(path: &str) -> PathBuf {
    if path.is_empty() {
        return PathBuf::new();
    }
    
    if path.starts_with('~') {
        if let Some(home) = dirs::home_dir() {
            if path.len() > 1 && &path[1..2] == "/" {
                return home.join(&path[2..]);
            }
            return home;
        }
    }
    
    PathBuf::from(path)
}

/// Get the default config path
pub fn get_config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("picoclaw")
        .join("config.json")
}
