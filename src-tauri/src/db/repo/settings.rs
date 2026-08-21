use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

const SETTINGS_KEY: &str = "app_settings";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub active_provider: String,
    pub anthropic_model: String,
    pub openai_model: String,
    pub ollama_model: String,
    pub ollama_base_url: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            active_provider: "anthropic".to_string(),
            anthropic_model: "claude-sonnet-5".to_string(),
            openai_model: "gpt-5".to_string(),
            ollama_model: "llama3.1".to_string(),
            ollama_base_url: "http://localhost:11434".to_string(),
        }
    }
}

pub fn get(conn: &Connection) -> Result<Settings, AppError> {
    let value: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            [SETTINGS_KEY],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| AppError::Db(e.to_string()))?;

    match value {
        Some(json) => serde_json::from_str(&json).map_err(|e| AppError::Db(e.to_string())),
        None => Ok(Settings::default()),
    }
}

pub fn save(conn: &Connection, settings: &Settings) -> Result<(), AppError> {
    let json = serde_json::to_string(settings).map_err(|e| AppError::Db(e.to_string()))?;
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        rusqlite::params![SETTINGS_KEY, json],
    )
    .map_err(|e| AppError::Db(e.to_string()))?;
    Ok(())
}
