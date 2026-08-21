mod commands;
mod db;
mod error;
mod llm;
mod secrets;
mod stage;
mod state;
mod tools;

use std::sync::Mutex;

use tauri::Manager;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "anvilcrest=debug".into()),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let app_config_dir = app.path().app_config_dir()?;

            let pool = db::init_pool(&app_data_dir)?;
            let secrets_key = secrets::load_or_create_key(&app_config_dir)?;

            let default_project_id = {
                let conn = pool.get()?;
                db::repo::projects::get_or_create_default(&conn)?.id
            };

            app.manage(AppState {
                http: reqwest::Client::new(),
                db: pool,
                active_project_id: Mutex::new(default_project_id),
                active_stream: Mutex::new(None),
                secrets_key,
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::chat::chat_get_history,
            commands::chat::chat_start_stream,
            commands::chat::chat_cancel_stream,
            commands::settings::settings_get,
            commands::settings::settings_update,
            commands::settings::secrets_set_api_key,
            commands::settings::secrets_test_connection,
            commands::project::project_get,
            commands::project::project_list,
            commands::project::project_create,
            commands::project::project_switch,
            commands::project::project_rename,
            commands::project::project_delete,
            commands::project::project_set_stage,
            commands::stack::stack_list,
            commands::mockup::mockup_list,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
