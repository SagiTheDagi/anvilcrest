use tauri::State;

use crate::db::repo::mockups as mockups_repo;
use crate::error::AppError;
use crate::state::AppState;

#[tauri::command]
pub fn mockup_list(state: State<'_, AppState>) -> Result<Vec<mockups_repo::Mockup>, AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    let active_id = state.active_project_id.lock().unwrap().clone();
    mockups_repo::list_for_project(&conn, &active_id)
}
