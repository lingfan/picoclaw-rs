//! Channel manager implementation

use crate::bus::MessageBus;
use crate::config::Config;
use anyhow::Result;
use std::sync::Arc;
use async_trait::async_trait;

use super::telegram::TelegramChannel;

/// Channel trait
#[async_trait]
pub trait Channel: Send + Sync {
    /// Get channel name
    fn name(&self) -> &str;
    
    /// Start the channel
    async fn start(&self) -> Result<()>;
    
    /// Stop the channel
    async fn stop(&self);
    
    /// Check if channel is enabled
    fn is_enabled(&self) -> bool;
}

/// Channel manager
pub struct ChannelManager {
    channels: Vec<Box<dyn Channel>>,
    enabled_channels: Vec<String>,
}

impl ChannelManager {
    pub fn new(config: &Config, message_bus: Arc<MessageBus>) -> Result<Self> {
        let mut channels: Vec<Box<dyn Channel>> = Vec::new();
        let mut enabled_channels = Vec::new();
        
        // Telegram
        if config.channels.telegram.enabled {
            let telegram = TelegramChannel::new(
                config.channels.telegram.token.clone(),
                message_bus.clone(),
            );
            enabled_channels.push("telegram".to_string());
            channels.push(Box::new(telegram));
        }
        
        Ok(Self {
            channels,
            enabled_channels,
        })
    }
    
    /// Get enabled channel names
    pub fn get_enabled_channels(&self) -> &[String] {
        &self.enabled_channels
    }
    
    /// Get a channel by name
    pub fn get_channel(&self, name: &str) -> Option<&Box<dyn Channel>> {
        self.channels.iter().find(|c| c.name() == name)
    }
    
    /// Start all channels
    pub async fn start_all(&self) -> Result<()> {
        for channel in &self.channels {
            if channel.is_enabled() {
                channel.start().await?;
            }
        }
        Ok(())
    }
    
    /// Stop all channels
    pub async fn stop_all(&self) {
        for channel in &self.channels {
            channel.stop().await;
        }
    }
}
