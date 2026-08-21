use tauri::{Emitter, State};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::db::repo::messages;
use crate::error::AppError;
use crate::llm::{registry, ChatMessage, ChatRequest, StreamEvent};
use crate::state::AppState;

const MAX_TOKENS: u32 = 1024;
const CURRENT_STAGE: &str = "discovery";

#[tauri::command]
pub async fn chat_get_history(state: State<'_, AppState>) -> Result<Vec<ChatMessage>, AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    messages::list_for_project(&conn, &state.default_project_id)
}

#[tauri::command]
pub async fn chat_start_stream(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    message: String,
) -> Result<(), AppError> {
    let project_id = state.default_project_id.clone();

    {
        let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
        messages::insert(&conn, &project_id, "user", &message, CURRENT_STAGE)?;
    }

    let history = {
        let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
        messages::list_for_project(&conn, &project_id)?
    };

    let provider = {
        let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
        registry::build_provider(&conn, &state.secrets_key)?
    };

    let cancel = CancellationToken::new();
    {
        let mut active = state.active_stream.lock().unwrap();
        *active = Some(cancel.clone());
    }

    let (tx, mut rx) = mpsc::unbounded_channel();
    let request = ChatRequest {
        messages: history,
        max_tokens: MAX_TOKENS,
    };

    let http = state.http.clone();
    let cancel_for_task = cancel.clone();
    let stream_task = tokio::spawn(async move {
        provider.stream_chat(&http, request, tx, cancel_for_task).await
    });

    let mut full_text = String::new();
    while let Some(event) = rx.recv().await {
        match event {
            StreamEvent::TextDelta(text) => {
                full_text.push_str(&text);
                let _ = app.emit("chat:stream", &text);
            }
            StreamEvent::MessageEnd { .. } => break,
            StreamEvent::Error(err) => {
                let _ = app.emit("chat:stream:error", &err);
                break;
            }
        }
    }

    let _ = stream_task.await;

    {
        let mut active = state.active_stream.lock().unwrap();
        *active = None;
    }

    if !full_text.is_empty() {
        let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
        messages::insert(&conn, &project_id, "assistant", &full_text, CURRENT_STAGE)?;
    }

    let _ = app.emit("chat:stream:end", ());

    Ok(())
}

#[tauri::command]
pub fn chat_cancel_stream(state: State<'_, AppState>) {
    let active = state.active_stream.lock().unwrap();
    if let Some(token) = active.as_ref() {
        token.cancel();
    }
}
