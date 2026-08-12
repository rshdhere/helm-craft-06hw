use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub username: String,
    pub text: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Clone)]
pub struct AppState {
    pub messages: Arc<RwLock<Vec<Message>>>,
    pub broadcast: broadcast::Sender<Message>,
}

impl AppState {
    pub fn new() -> Self {
        let (broadcast, _) = broadcast::channel(256);
        Self {
            messages: Arc::new(RwLock::new(Vec::new())),
            broadcast,
        }
    }

    pub fn add_message(&self, username: String, text: String) -> Message {
        let message = Message {
            id: Uuid::new_v4().to_string(),
            username,
            text,
            timestamp: Utc::now(),
        };
        self.messages.write().push(message.clone());
        let _ = self.broadcast.send(message.clone());
        message
    }

    pub fn list_messages(&self) -> Vec<Message> {
        self.messages.read().clone()
    }
}

#[derive(Deserialize)]
pub struct CreateMessageRequest {
    pub username: String,
    pub text: String,
}
