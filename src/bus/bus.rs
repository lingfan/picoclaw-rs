//! Message bus implementation

use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Message types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageType {
    /// User message
    UserMessage,
    /// Agent response
    AgentResponse,
    /// Tool result
    ToolResult,
    /// System notification
    SystemNotification,
    /// Scheduled task
    ScheduledTask,
}

/// Message from channels
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Unique message ID
    pub id: String,
    /// Message type
    pub message_type: MessageType,
    /// Source channel
    pub source: String,
    /// User ID
    pub user_id: String,
    /// Session ID
    pub session_id: String,
    /// Message content
    pub content: String,
    /// Reply-to message ID (for threaded conversations)
    pub reply_to: Option<String>,
    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

impl Message {
    /// Create a new user message
    pub fn user_message(source: &str, user_id: &str, content: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            message_type: MessageType::UserMessage,
            source: source.to_string(),
            user_id: user_id.to_string(),
            session_id: format!("{}:{}", source, user_id),
            content: content.to_string(),
            reply_to: None,
            metadata: HashMap::new(),
        }
    }
    
    /// Create a new agent response
    pub fn agent_response(session_id: &str, content: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            message_type: MessageType::AgentResponse,
            source: "agent".to_string(),
            user_id: String::new(),
            session_id: session_id.to_string(),
            content: content.to_string(),
            reply_to: None,
            metadata: HashMap::new(),
        }
    }
}

/// Response to be sent to channels
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    /// Target channel
    pub target: String,
    /// Target user/chat ID
    pub target_id: String,
    /// Response content
    pub content: String,
    /// Reply-to message ID
    pub reply_to: Option<String>,
}

/// Message bus for inter-component communication
pub struct MessageBus {
    /// Incoming messages from channels
    incoming_tx: mpsc::UnboundedSender<Message>,
    incoming_rx: RwLock<Option<mpsc::UnboundedReceiver<Message>>>,
    /// Outgoing responses to channels
    outgoing_tx: mpsc::UnboundedSender<Response>,
    outgoing_rx: RwLock<Option<mpsc::UnboundedReceiver<Response>>>,
    /// Subscribers for specific channels
    subscribers: Arc<RwLock<HashMap<String, Vec<mpsc::UnboundedSender<Response>>>>>,
}

impl MessageBus {
    /// Create a new message bus
    pub fn new() -> Self {
        let (incoming_tx, incoming_rx) = mpsc::unbounded_channel();
        let (outgoing_tx, outgoing_rx) = mpsc::unbounded_channel();
        
        Self {
            incoming_tx,
            incoming_rx: RwLock::new(Some(incoming_rx)),
            outgoing_tx,
            outgoing_rx: RwLock::new(Some(outgoing_rx)),
            subscribers: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// Send a message to the bus
    pub fn send(&self, message: Message) -> anyhow::Result<()> {
        self.incoming_tx.send(message)?;
        Ok(())
    }
    
    /// Receive messages from the bus
    pub async fn receive(&self) -> Option<Message> {
        let mut rx = self.incoming_rx.write().await;
        if let Some(ref mut receiver) = *rx {
            receiver.recv().await
        } else {
            None
        }
    }
    
    /// Send a response to channels
    pub fn send_response(&self, response: Response) -> anyhow::Result<()> {
        // Send to global channel
        self.outgoing_tx.send(response.clone())?;
        
        // Also send to specific channel subscribers (async)
        let subscribers = self.subscribers.clone();
        let target = response.target.clone();
        tokio::spawn(async move {
            let subs = subscribers.read().await;
            if let Some(senders) = subs.get(&target) {
                for sender in senders {
                    let _ = sender.send(response.clone());
                }
            }
        });
        
        Ok(())
    }
    
    /// Receive responses from the bus
    pub async fn receive_response(&self) -> Option<Response> {
        let mut rx = self.outgoing_rx.write().await;
        if let Some(ref mut receiver) = *rx {
            receiver.recv().await
        } else {
            None
        }
    }
    
    /// Subscribe to responses for a specific channel
    pub async fn subscribe(&self, channel: &str) -> mpsc::UnboundedReceiver<Response> {
        let (tx, rx) = mpsc::unbounded_channel();
        
        let mut subscribers = self.subscribers.write().await;
        subscribers.entry(channel.to_string())
            .or_insert_with(Vec::new)
            .push(tx);
        
        rx
    }
    
    /// Take ownership of the incoming receiver
    pub async fn take_incoming_receiver(&self) -> Option<mpsc::UnboundedReceiver<Message>> {
        let mut rx = self.incoming_rx.write().await;
        rx.take()
    }
    
    /// Take ownership of the outgoing receiver
    pub async fn take_outgoing_receiver(&self) -> Option<mpsc::UnboundedReceiver<Response>> {
        let mut rx = self.outgoing_rx.write().await;
        rx.take()
    }
}

impl Default for MessageBus {
    fn default() -> Self {
        Self::new()
    }
}
