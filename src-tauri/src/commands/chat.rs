use tauri::State;

use crate::error::AppError;
use crate::llm::{anthropic, ChatMessage};
use crate::state::AppState;

#[tauri::command]
pub async fn chat_send(message: String, state: State<'_, AppState>) -> Result<String, AppError> {
    let api_key = std::env::var("ANTHROPIC_API_KEY").map_err(|_| AppError::MissingApiKey)?;

    let history_snapshot = {
        let mut history = state.history.lock().unwrap();
        history.push(ChatMessage {
            role: "user".to_string(),
            content: message,
        });
        history.clone()
    };

    let reply = anthropic::send_message(&state.http, &api_key, &history_snapshot).await?;

    {
        let mut history = state.history.lock().unwrap();
        history.push(ChatMessage {
            role: "assistant".to_string(),
            content: reply.clone(),
        });
    }

    Ok(reply)
}
