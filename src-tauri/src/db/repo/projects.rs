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

    match existing {
        Some(project) => Ok(project),
        None => create(conn, "Default"),
    }
}

pub fn create(conn: &Connection, name: &str) -> Result<Project, AppError> {
    let id = uuid::Uuid::new_v4().to_string();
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

pub fn list(conn: &Connection) -> Result<Vec<Project>, AppError> {
    let mut stmt = conn
        .prepare("SELECT id, name, current_stage FROM projects ORDER BY updated_at DESC")
        .map_err(|e| AppError::Db(e.to_string()))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                current_stage: row.get(2)?,
            })
        })
        .map_err(|e| AppError::Db(e.to_string()))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Db(e.to_string()))
}

pub fn get(conn: &Connection, project_id: &str) -> Result<Option<Project>, AppError> {
    conn.query_row(
        "SELECT id, name, current_stage FROM projects WHERE id = ?1",
        [project_id],
        |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                current_stage: row.get(2)?,
            })
        },
    )
    .optional()
    .map_err(|e| AppError::Db(e.to_string()))
}

pub fn rename(conn: &Connection, project_id: &str, name: &str) -> Result<(), AppError> {
    conn.execute(
        "UPDATE projects SET name = ?1, updated_at = strftime('%s','now') WHERE id = ?2",
        rusqlite::params![name, project_id],
    )
    .map_err(|e| AppError::Db(e.to_string()))?;
    Ok(())
}

pub fn delete(conn: &Connection, project_id: &str) -> Result<(), AppError> {
    conn.execute("DELETE FROM projects WHERE id = ?1", [project_id])
        .map_err(|e| AppError::Db(e.to_string()))?;
    Ok(())
}

pub fn set_stage(conn: &Connection, project_id: &str, stage: &str) -> Result<(), AppError> {
    conn.execute(
        "UPDATE projects SET current_stage = ?1, updated_at = strftime('%s','now') WHERE id = ?2",
        rusqlite::params![stage, project_id],
    )
    .map_err(|e| AppError::Db(e.to_string()))?;
    Ok(())
}
