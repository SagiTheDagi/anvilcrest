use tauri::State;

use crate::db::repo::stack as stack_repo;
use crate::error::AppError;
use crate::state::AppState;

#[tauri::command]
pub fn stack_list(state: State<'_, AppState>) -> Result<Vec<stack_repo::StackEntry>, AppError> {
    let conn = state.db.get().map_err(|e| AppError::Db(e.to_string()))?;
    let active_id = state.active_project_id.lock().unwrap().clone();
    stack_repo::list_for_project(&conn, &active_id)
}
