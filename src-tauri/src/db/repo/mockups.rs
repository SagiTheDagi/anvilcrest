use rusqlite::Connection;
use serde::Serialize;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize)]
pub struct Mockup {
    pub id: String,
    pub title: String,
    pub html: String,
    pub created_at: i64,
}

pub fn insert(
    conn: &Connection,
    project_id: &str,
    title: &str,
    html: &str,
) -> Result<Mockup, AppError> {
    let id = uuid::Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO mockups (id, project_id, title, html, created_at)
         VALUES (?1, ?2, ?3, ?4, strftime('%s','now'))",
        rusqlite::params![id, project_id, title, html],
    )
    .map_err(|e| AppError::Db(e.to_string()))?;

    let created_at: i64 = conn
        .query_row("SELECT created_at FROM mockups WHERE id = ?1", [&id], |row| {
            row.get(0)
        })
        .map_err(|e| AppError::Db(e.to_string()))?;

    Ok(Mockup {
        id,
        title: title.to_string(),
        html: html.to_string(),
        created_at,
    })
}

pub fn list_for_project(conn: &Connection, project_id: &str) -> Result<Vec<Mockup>, AppError> {
    let mut stmt = conn
        .prepare(
            "SELECT id, title, html, created_at FROM mockups
             WHERE project_id = ?1 ORDER BY created_at ASC",
        )
        .map_err(|e| AppError::Db(e.to_string()))?;

    let rows = stmt
        .query_map([project_id], |row| {
            Ok(Mockup {
                id: row.get(0)?,
                title: row.get(1)?,
                html: row.get(2)?,
                created_at: row.get(3)?,
            })
        })
        .map_err(|e| AppError::Db(e.to_string()))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(e.to_string()))
}
