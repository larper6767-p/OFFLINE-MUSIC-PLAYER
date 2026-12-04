mod commands;
mod db;
mod error;

use std::sync::Arc;

use db::Database;
use tauri::Manager;

pub struct AppState {
    pub database: Arc<Database>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_directory = app.path().app_data_dir()?;
            let database = Database::open(&data_directory.join("offline-music-player.db"))?;
            app.manage(AppState {
                database: Arc::new(database),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_setting,
            commands::set_setting
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
