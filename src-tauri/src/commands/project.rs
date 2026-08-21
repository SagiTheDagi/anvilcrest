use tauri::State;

use crate::db::repo::projects as projects_repo;
use crate::error::AppError;
use crate::state::AppState;

#[tauri::command]
pub fn project_list(state: State<'_, AppState>) -> Result<Vec<projects_repo::Project>, AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    projects_repo::list(&conn)
}

#[tauri::command]
pub fn project_get(state: State<'_, AppState>) -> Result<projects_repo::Project, AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    let active_id = state.active_project_id.lock().unwrap().clone();
    projects_repo::get(&conn, &active_id)?
        .ok_or_else(|| AppError::Db("active project not found".to_string()))
}

#[tauri::command]
pub fn project_create(
    state: State<'_, AppState>,
    name: String,
) -> Result<projects_repo::Project, AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    let name = if name.trim().is_empty() {
        "Untitled".to_string()
    } else {
        name
    };
    let project = projects_repo::create(&conn, &name)?;
    *state.active_project_id.lock().unwrap() = project.id.clone();
    Ok(project)
}

#[tauri::command]
pub fn project_switch(
    state: State<'_, AppState>,
    project_id: String,
) -> Result<projects_repo::Project, AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    let project = projects_repo::get(&conn, &project_id)?
        .ok_or_else(|| AppError::Db("project not found".to_string()))?;
    *state.active_project_id.lock().unwrap() = project.id.clone();
    Ok(project)
}

#[tauri::command]
pub fn project_rename(
    state: State<'_, AppState>,
    project_id: String,
    name: String,
) -> Result<(), AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    projects_repo::rename(&conn, &project_id, &name)
}

#[tauri::command]
pub fn project_delete(
    state: State<'_, AppState>,
    project_id: String,
) -> Result<projects_repo::Project, AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    projects_repo::delete(&conn, &project_id)?;

    let mut active = state.active_project_id.lock().unwrap();
    if *active != project_id {
        return projects_repo::get(&conn, &active)?
            .ok_or_else(|| AppError::Db("active project not found".to_string()));
    }

    let remaining = projects_repo::list(&conn)?;
    let next = match remaining.into_iter().next() {
        Some(p) => p,
        None => projects_repo::create(&conn, "Default")?,
    };
    *active = next.id.clone();
    Ok(next)
}

#[tauri::command]
pub fn project_set_stage(state: State<'_, AppState>, stage: String) -> Result<(), AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    let active_id = state.active_project_id.lock().unwrap().clone();
    projects_repo::set_stage(&conn, &active_id, &stage)
}
