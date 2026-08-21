use serde::Serialize;
use tauri::State;

use crate::db::repo::{secrets as secrets_repo, settings as settings_repo};
use crate::error::AppError;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct SettingsView {
    pub active_provider: String,
    pub anthropic_model: String,
    pub openai_model: String,
    pub ollama_model: String,
    pub ollama_base_url: String,
    pub has_anthropic_key: bool,
    pub has_openai_key: bool,
}

#[tauri::command]
pub fn settings_get(state: State<'_, AppState>) -> Result<SettingsView, AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    let settings = settings_repo::get(&conn)?;
    let has_anthropic_key = secrets_repo::has_key(&conn, "anthropic")?;
    let has_openai_key = secrets_repo::has_key(&conn, "openai")?;

    Ok(SettingsView {
        active_provider: settings.active_provider,
        anthropic_model: settings.anthropic_model,
        openai_model: settings.openai_model,
        ollama_model: settings.ollama_model,
        ollama_base_url: settings.ollama_base_url,
        has_anthropic_key,
        has_openai_key,
    })
}

#[tauri::command]
pub fn settings_update(
    state: State<'_, AppState>,
    active_provider: String,
    anthropic_model: String,
    openai_model: String,
    ollama_model: String,
    ollama_base_url: String,
) -> Result<(), AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    let settings = settings_repo::Settings {
        active_provider,
        anthropic_model,
        openai_model,
        ollama_model,
        ollama_base_url,
    };
    settings_repo::save(&conn, &settings)
}

#[tauri::command]
pub fn secrets_set_api_key(
    state: State<'_, AppState>,
    provider: String,
    api_key: String,
) -> Result<(), AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    secrets_repo::set_api_key(&conn, &state.secrets_key, &provider, &api_key)
}

#[tauri::command]
pub async fn secrets_test_connection(
    state: State<'_, AppState>,
    provider: String,
) -> Result<bool, AppError> {
    let (settings, api_key) = {
        let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
        let settings = settings_repo::get(&conn)?;
        let api_key = secrets_repo::get_decrypted(&conn, &state.secrets_key, &provider)?;
        (settings, api_key)
    };

    match provider.as_str() {
        "ollama" => {
            let url = format!("{}/api/tags", settings.ollama_base_url.trim_end_matches('/'));
            let resp = state.http.get(url).send().await;
            Ok(resp.map(|r| r.status().is_success()).unwrap_or(false))
        }
        "openai" => {
            let Some(api_key) = api_key else { return Ok(false) };
            let resp = state
                .http
                .get("https://api.openai.com/v1/models")
                .bearer_auth(api_key)
                .send()
                .await;
            Ok(resp.map(|r| r.status().is_success()).unwrap_or(false))
        }
        _ => {
            let Some(api_key) = api_key else { return Ok(false) };
            let resp = state
                .http
                .post("https://api.anthropic.com/v1/messages")
                .header("x-api-key", api_key)
                .header("anthropic-version", "2023-06-01")
                .json(&serde_json::json!({
                    "model": settings.anthropic_model,
                    "max_tokens": 1,
                    "messages": [{"role": "user", "content": "hi"}]
                }))
                .send()
                .await;
            Ok(resp.map(|r| r.status().is_success()).unwrap_or(false))
        }
    }
}
