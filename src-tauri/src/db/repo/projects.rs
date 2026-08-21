use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub current_stage: String,
}

pub fn get_or_create_default(conn: &Connection) -> Result<Project, AppError> {
    let existing = conn
        .query_row(
            "SELECT id, name, current_stage FROM projects ORDER BY created_at ASC LIMIT 1",
            [],
            |row| {
                Ok(Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    current_stage: row.get(2)?,
                })
            },
        )
        .optional()
        .map_err(|e| AppError::Db(e.to_string()))?;

    if let Some(project) = existing {
        return Ok(project);
    }

    let id = uuid::Uuid::new_v4().to_string();
    let name = "Default";
    conn.execute(
        "INSERT INTO projects (id, name, created_at, updated_at, current_stage)
         VALUES (?1, ?2, strftime('%s','now'), strftime('%s','now'), 'discovery')",
        rusqlite::params![id, name],
    )
    .map_err(|e| AppError::Db(e.to_string()))?;

    Ok(Project {
        id,
        name: name.to_string(),
        current_stage: "discovery".to_string(),
    })
}
