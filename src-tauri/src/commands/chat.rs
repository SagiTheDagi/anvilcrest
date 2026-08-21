use tauri::{Emitter, State};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::db::repo::{messages, mockups as mockups_repo, projects as projects_repo, stack as stack_repo};
use crate::error::AppError;
use crate::llm::{registry, ChatMessage, ChatRequest, StreamEvent};
use crate::stage::{self, Stage};
use crate::state::AppState;
use crate::tools::{mockup_tool, sanitize, stack_tool};

const MAX_TOKENS_DEFAULT: u32 = 4096;
// Mockup HTML is far more token-dense than a short stack entry, and it's
// JSON-escaped inside the tool call on top of that — 4096 wasn't enough and
// the whole tool call silently dropped mid-generation (no content_block_stop
// event, so we never emit it). Give the UI Design stage much more headroom.
const MAX_TOKENS_UI_DESIGN: u32 = 16000;

#[tauri::command]
pub async fn chat_get_history(state: State<'_, AppState>) -> Result<Vec<ChatMessage>, AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    let active_id = state.active_project_id.lock().unwrap().clone();
    messages::list_for_project(&conn, &active_id)
}

#[tauri::command]
pub async fn chat_start_stream(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    message: String,
) -> Result<(), AppError> {
    let project_id = state.active_project_id.lock().unwrap().clone();

    let (current_stage, stack_summary) = {
        let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
        let project = projects_repo::get(&conn, &project_id)?
            .ok_or_else(|| AppError::Db("active project not found".to_string()))?;
        let entries = stack_repo::list_for_project(&conn, &project_id)?;
        let summary = entries
            .iter()
            .map(|e| match &e.detail {
                Some(detail) => format!("- {} ({}): {}", e.label, e.category, detail),
                None => format!("- {} ({})", e.label, e.category),
            })
            .collect::<Vec<_>>()
            .join("\n");
        (Stage::from_str(&project.current_stage), summary)
    };

    {
        let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
        messages::insert(&conn, &project_id, "user", &message, current_stage.as_str())?;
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

    let mut tools = vec![
        stack_tool::upsert_stack_entry_tool(),
        stack_tool::advance_stage_tool(),
    ];
    let max_tokens = if current_stage == Stage::UiDesign {
        tools.push(mockup_tool::generate_mockup_tool());
        MAX_TOKENS_UI_DESIGN
    } else {
        MAX_TOKENS_DEFAULT
    };

    let (tx, mut rx) = mpsc::unbounded_channel();
    let request = ChatRequest {
        messages: history,
        max_tokens,
        system: Some(stage::prompts::system_prompt(current_stage, &stack_summary)),
        tools,
    };

    let http = state.http.clone();
    let cancel_for_task = cancel.clone();
    let stream_task = tokio::spawn(async move {
        provider.stream_chat(&http, request, tx, cancel_for_task).await
    });

    let mut full_text = String::new();
    let mut stop_reason: Option<String> = None;
    while let Some(event) = rx.recv().await {
        match event {
            StreamEvent::TextDelta(text) => {
                full_text.push_str(&text);
                let _ = app.emit("chat:stream", &text);
            }
            StreamEvent::ToolUse { name, input } => {
                // Tool handlers process LLM-controlled input (e.g. sanitizing
                // arbitrary generated HTML) — a panic here must not hang the
                // whole command forever with no feedback, as it did before
                // this guard existed.
                let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    handle_tool_use(&app, &state, &project_id, &name, &input);
                }))
                .is_err();
                if panicked {
                    tracing::error!(tool = %name, "tool handler panicked; continuing turn");
                }
            }
            StreamEvent::MessageEnd { stop_reason: reason } => {
                stop_reason = Some(reason);
                break;
            }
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
        messages::insert(&conn, &project_id, "assistant", &full_text, current_stage.as_str())?;
    }

    let _ = app.emit(
        "chat:stream:end",
        serde_json::json!({ "stop_reason": stop_reason }),
    );

    Ok(())
}

fn handle_tool_use(
    app: &tauri::AppHandle,
    state: &State<'_, AppState>,
    project_id: &str,
    name: &str,
    input: &serde_json::Value,
) {
    match name {
        "upsert_stack_entry" => {
            let category = input.get("category").and_then(|v| v.as_str());
            let label = input.get("label").and_then(|v| v.as_str());
            let detail = input.get("detail").and_then(|v| v.as_str());
            if let (Some(category), Some(label)) = (category, label) {
                if let Ok(conn) = state.db.get() {
                    if stack_repo::upsert(&conn, project_id, category, label, detail).is_ok() {
                        let _ = app.emit(
                            "stack:updated",
                            serde_json::json!({ "category": category, "label": label }),
                        );
                    }
                }
            }
        }
        "advance_stage" => {
            let next_stage = input.get("next_stage").and_then(|v| v.as_str());
            let rationale = input.get("rationale").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(next_stage) = next_stage {
                let _ = app.emit(
                    "stage:suggested",
                    serde_json::json!({ "next_stage": next_stage, "rationale": rationale }),
                );
            }
        }
        "generate_mockup" => {
            let title = input.get("title").and_then(|v| v.as_str());
            let html = input.get("html").and_then(|v| v.as_str());
            if let (Some(title), Some(html)) = (title, html) {
                let sanitized = sanitize::sanitize_mockup_html(html);
                if let Ok(conn) = state.db.get() {
                    if let Ok(mockup) = mockups_repo::insert(&conn, project_id, title, &sanitized) {
                        let _ = app.emit("mockup:created", &mockup);
                    }
                }
            }
        }
        _ => {}
    }
}

#[tauri::command]
pub fn chat_cancel_stream(state: State<'_, AppState>) {
    let active = state.active_stream.lock().unwrap();
    if let Some(token) = active.as_ref() {
        token.cancel();
    }
}
