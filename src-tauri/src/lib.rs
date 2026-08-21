mod commands;
mod error;
mod llm;
mod state;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![commands::chat::chat_send])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
