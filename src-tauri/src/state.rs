use std::sync::Mutex;

use crate::llm::ChatMessage;

pub struct AppState {
    pub http: reqwest::Client,
    pub history: Mutex<Vec<ChatMessage>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            http: reqwest::Client::new(),
            history: Mutex::new(Vec::new()),
        }
    }
}
