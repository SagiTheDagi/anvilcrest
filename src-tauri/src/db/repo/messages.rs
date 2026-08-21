use rusqlite::Connection;

use crate::error::AppError;
use crate::llm::ChatMessage;

pub fn insert(
    conn: &Connection,
    project_id: &str,
    role: &str,
    content: &str,
    stage: &str,
) -> Result<(), AppError> {
    let id = uuid::Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO messages (id, project_id, role, content, stage, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, strftime('%s','now'))",
        rusqlite::params![id, project_id, role, content, stage],
    )
    .map_err(|e| AppError::Db(e.to_string()))?;
    Ok(())
}

pub fn list_for_project(conn: &Connection, project_id: &str) -> Result<Vec<ChatMessage>, AppError> {
    let mut stmt = conn
        .prepare("SELECT role, content FROM messages WHERE project_id = ?1 ORDER BY created_at ASC")
        .map_err(|e| AppError::Db(e.to_string()))?;

    let rows = stmt
        .query_map([project_id], |row| {
            Ok(ChatMessage {
                role: row.get(0)?,
                content: row.get(1)?,
            })
        })
        .map_err(|e| AppError::Db(e.to_string()))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(e.to_string()))
}
