use tauri::State;

use crate::{error::AppError, AppState};

const SUPPORTED_SETTINGS: &[&str] = &["theme", "music_folder"];
const THEMES: &[&str] = &["dark", "light", "amoled"];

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
}
