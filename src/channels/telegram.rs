//! Telegram channel implementation

use crate::bus::MessageBus;
use async_trait::async_trait;
use super::manager::Channel;
use anyhow::Result;
use std::sync::Arc;

/// Telegram channel
pub struct TelegramChannel {
    token: String,
    message_bus: Arc<MessageBus>,
}

impl TelegramChannel {
    pub fn new(token: String, message_bus: Arc<MessageBus>) -> Self {
        Self { token, message_bus }
    }
}

#[async_trait]
impl Channel for TelegramChannel {
    fn name(&self) -> &str {
        "telegram"
    }
    
    async fn start(&self) -> Result<()> {
        // Placeholder for Telegram bot start
        tracing::info!("Telegram channel started");
        Ok(())
    }
    
    async fn stop(&self) {
        tracing::info!("Telegram channel stopped");
    }
    
    fn is_enabled(&self) -> bool {
        !self.token.is_empty()
    }
}
