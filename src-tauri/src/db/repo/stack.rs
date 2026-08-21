use rusqlite::Connection;
use serde::Serialize;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize)]
pub struct StackEntry {
    pub id: String,
    pub category: String,
    pub label: String,
    pub detail: Option<String>,
    pub status: String,
}

pub fn upsert(
    conn: &Connection,
    project_id: &str,
    category: &str,
    label: &str,
    detail: Option<&str>,
) -> Result<(), AppError> {
    let id = uuid::Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO stack_entries (id, project_id, category, label, detail, status, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 'confirmed', strftime('%s','now'), strftime('%s','now'))
         ON CONFLICT(project_id, category, label) DO UPDATE SET
            detail = excluded.detail,
            status = 'confirmed',
            updated_at = strftime('%s','now')",
        rusqlite::params![id, project_id, category, label, detail],
    )
    .map_err(|e| AppError::Db(e.to_string()))?;
    Ok(())
}

pub fn list_for_project(conn: &Connection, project_id: &str) -> Result<Vec<StackEntry>, AppError> {
    let mut stmt = conn
        .prepare(
            "SELECT id, category, label, detail, status FROM stack_entries
             WHERE project_id = ?1 ORDER BY category, label",
        )
        .map_err(|e| AppError::Db(e.to_string()))?;

    let rows = stmt
        .query_map([project_id], |row| {
            Ok(StackEntry {
                id: row.get(0)?,
                category: row.get(1)?,
                label: row.get(2)?,
                detail: row.get(3)?,
                status: row.get(4)?,
            })
        })
        .map_err(|e| AppError::Db(e.to_string()))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(e.to_string()))
}
