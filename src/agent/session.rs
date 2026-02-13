//! Session management for conversations

use crate::providers::ChatMessage;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Conversation session
pub struct Session {
    pub id: String,
    pub messages: Vec<ChatMessage>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Session {
    pub fn new(id: &str) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: id.to_string(),
            messages: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }
    
    /// Add a message to the session
    pub fn add_message(&mut self, message: ChatMessage) {
        self.messages.push(message);
        self.updated_at = chrono::Utc::now();
    }
    
    /// Get conversation history
    pub fn get_history(&self) -> &[ChatMessage] {
        &self.messages
    }
    
    /// Clear the session
    pub fn clear(&mut self) {
        self.messages.clear();
        self.updated_at = chrono::Utc::now();
    }
}

/// Session manager
pub struct SessionManager {
    sessions: Arc<RwLock<HashMap<String, Arc<RwLock<Session>>>>>,
    workspace: PathBuf,
}

impl SessionManager {
    pub fn new(workspace: PathBuf) -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            workspace,
        }
    }
    
    /// Get or create a session
    pub fn get_or_create(&self, session_id: &str) -> Arc<RwLock<Session>> {
        let sessions = self.sessions.blocking_read();
        if let Some(session) = sessions.get(session_id) {
            return session.clone();
        }
        drop(sessions);
        
        let mut sessions = self.sessions.blocking_write();
        let session = Arc::new(RwLock::new(Session::new(session_id)));
        sessions.insert(session_id.to_string(), session.clone());
        session
    }
    
    /// Get a session if it exists
    pub async fn get(&self, session_id: &str) -> Option<Arc<RwLock<Session>>> {
        let sessions = self.sessions.read().await;
        sessions.get(session_id).cloned()
    }
    
    /// Delete a session
    pub async fn delete(&self, session_id: &str) {
        let mut sessions = self.sessions.write().await;
        sessions.remove(session_id);
    }
    
    /// List all sessions
    pub async fn list(&self) -> Vec<String> {
        let sessions = self.sessions.read().await;
        sessions.keys().cloned().collect()
    }
    
    /// Clear all sessions
    pub async fn clear_all(&self) {
        let mut sessions = self.sessions.write().await;
        sessions.clear();
    }
}
