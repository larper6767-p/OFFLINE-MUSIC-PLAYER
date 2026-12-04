use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use tauri::{AppHandle, Emitter, State};

use crate::{
    db::{TrackRow, TrackSort},
    error::AppError,
    library::scanner::{self, ScanProgress, ScanSummary},
    AppState,
};

const SUPPORTED_SETTINGS: &[&str] = &["theme", "music_folder"];
const THEMES: &[&str] = &["dark", "light", "amoled"];
const SCAN_PROGRESS_INTERVAL: Duration = Duration::from_millis(100);
const MAX_TRACK_LIMIT: i64 = 500;

fn validate_key(key: &str) -> Result<(), AppError> {
    if SUPPORTED_SETTINGS.contains(&key) {
        Ok(())
    } else {
        Err(AppError::Validation(format!("unsupported setting: {key}")))
    }
}

fn validate_setting(key: &str, value: &str) -> Result<(), AppError> {
    validate_key(key)?;

    if value.trim().is_empty() {
        return Err(AppError::Validation(format!("{key} cannot be empty")));
    }

    if key == "theme" && !THEMES.contains(&value) {
        return Err(AppError::Validation(format!("unsupported theme: {value}")));
    }

    Ok(())
}

async fn run_blocking<T, F>(operation: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, AppError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(|error| AppError::Internal(format!("background task failed: {error}")))?
}

#[tauri::command]
pub async fn get_setting(
    state: State<'_, AppState>,
    key: String,
) -> Result<Option<String>, AppError> {
    validate_key(&key)?;
    let database = state.database.clone();
    run_blocking(move || database.get_setting(&key)).await
}

#[tauri::command]
pub async fn set_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<(), AppError> {
    validate_setting(&key, &value)?;
    let database = state.database.clone();
    run_blocking(move || database.set_setting(&key, &value)).await
}

fn validate_paging(offset: i64, limit: i64) -> Result<(), AppError> {
    if offset < 0 {
        return Err(AppError::Validation("offset cannot be negative".into()));
    }
    if !(1..=MAX_TRACK_LIMIT).contains(&limit) {
        return Err(AppError::Validation(format!(
            "limit must be between 1 and {MAX_TRACK_LIMIT}"
        )));
    }
    Ok(())
}

#[tauri::command]
pub async fn get_tracks(
    state: State<'_, AppState>,
    query: String,
    sort: String,
    offset: i64,
    limit: i64,
) -> Result<Vec<TrackRow>, AppError> {
    let sort = TrackSort::parse(&sort)?;
    validate_paging(offset, limit)?;
    let query = query.trim().to_string();
    let database = state.database.clone();
    run_blocking(move || database.get_tracks(&query, sort, offset, limit)).await
}

#[tauri::command]
pub async fn get_track_count(state: State<'_, AppState>, query: String) -> Result<i64, AppError> {
    let query = query.trim().to_string();
    let database = state.database.clone();
    run_blocking(move || database.get_track_count(&query)).await
}

#[tauri::command]
pub async fn start_scan(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    let database = state.database.clone();
    let folder = run_blocking(move || database.get_setting("music_folder")).await?;
    let Some(folder) = folder else {
        return Err(AppError::Validation(
            "choose a music folder before scanning".into(),
        ));
    };

    let root = PathBuf::from(folder);
    if !root.is_dir() {
        return Err(AppError::Validation(
            "the music folder is not available".into(),
        ));
    }

    let cancel = state.scans.try_start()?;
    let database = state.database.clone();
    let scans = state.scans.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut last_emit: Option<Instant> = None;
        let mut progress = |event: ScanProgress| {
            let should_emit = match last_emit {
                Some(last) => {
                    last.elapsed() >= SCAN_PROGRESS_INTERVAL || event.scanned == event.total
                }
                None => true,
            };

            if should_emit {
                let _ = app.emit("scan-progress", event);
                last_emit = Some(Instant::now());
            }
        };

        let summary = match scanner::scan(&database, &root, &cancel, &mut progress) {
            Ok(summary) => summary,
            Err(error) => ScanSummary {
                errors: 1,
                error: Some(error.to_string()),
                ..ScanSummary::default()
            },
        };

        scans.finish(&cancel);
        let _ = app.emit("scan-finished", summary);
    });

    Ok(())
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, AppState>) -> Result<bool, AppError> {
    state.scans.cancel()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_supported_settings() {
        assert!(validate_setting("theme", "dark").is_ok());
        assert!(validate_setting("theme", "amoled").is_ok());
        assert!(validate_setting("music_folder", r"C:\Music").is_ok());
    }

    #[test]
    fn rejects_unknown_keys() {
        assert!(validate_key("volume").is_err());
    }

    #[test]
    fn rejects_invalid_values() {
        assert!(validate_setting("theme", "sepia").is_err());
        assert!(validate_setting("theme", "").is_err());
        assert!(validate_setting("music_folder", "   ").is_err());
    }

    #[test]
    fn validates_track_paging() {
        assert!(validate_paging(0, 100).is_ok());
        assert!(validate_paging(100, MAX_TRACK_LIMIT).is_ok());
        assert!(validate_paging(-1, 100).is_err());
        assert!(validate_paging(0, 0).is_err());
        assert!(validate_paging(0, MAX_TRACK_LIMIT + 1).is_err());
    }
}
