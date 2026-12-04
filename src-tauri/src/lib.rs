mod commands;
mod db;
mod error;
mod library;

use std::sync::Arc;

use db::Database;
use library::scanner::ScanManager;
use tauri::Manager;

pub struct AppState {
    pub database: Arc<Database>,
    pub scans: Arc<ScanManager>,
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
                scans: Arc::new(ScanManager::default()),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_setting,
            commands::set_setting,
            commands::get_tracks,
            commands::get_track_count,
            commands::start_scan,
            commands::cancel_scan
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
