use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
    sync::{Mutex, MutexGuard},
    time::Duration,
};

use rusqlite::Connection;

use super::{migrations, queries, tracks};
use crate::error::AppError;
use tracks::{TrackFileState, TrackIngest, TrackRow, TrackSort};

pub struct Database {
    connection: Mutex<Connection>,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, AppError> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent)?;
        }

        Self::from_connection(Connection::open(path)?)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, AppError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(mut connection: Connection) -> Result<Self, AppError> {
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        migrations::apply(&mut connection)?;

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, AppError> {
        let connection = self.lock()?;
        queries::get_setting(&connection, key)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), AppError> {
        let connection = self.lock()?;
        queries::set_setting(&connection, key, value)
    }

    pub fn get_tracks(
        &self,
        query: &str,
        sort: TrackSort,
        offset: i64,
        limit: i64,
    ) -> Result<Vec<TrackRow>, AppError> {
        let connection = self.lock()?;
        tracks::get_tracks(&connection, query, sort, offset, limit)
    }

    pub fn get_track_count(&self, query: &str) -> Result<i64, AppError> {
        let connection = self.lock()?;
        tracks::get_track_count(&connection, query)
    }

    pub fn track_file_states(&self) -> Result<HashMap<String, TrackFileState>, AppError> {
        let connection = self.lock()?;
        tracks::track_file_states(&connection)
    }

    pub fn upsert_tracks(&self, ingests: &[TrackIngest]) -> Result<(usize, usize), AppError> {
        let mut connection = self.lock()?;
        tracks::upsert_tracks(&mut connection, ingests)
    }

    pub fn remove_missing_tracks(&self, seen: &HashSet<String>) -> Result<usize, AppError> {
        let mut connection = self.lock()?;
        tracks::remove_missing_tracks(&mut connection, seen)
    }

    #[cfg(test)]
    pub fn track_count(&self) -> Result<i64, AppError> {
        self.get_track_count("")
    }

    #[cfg(test)]
    pub fn with_connection<T>(
        &self,
        operation: impl FnOnce(&Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let connection = self.lock()?;
        operation(&connection)
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, AppError> {
        self.connection
            .lock()
            .map_err(|_| AppError::Internal("database lock was poisoned".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip() {
        let database = Database::open_in_memory().expect("open database");
        assert_eq!(
            database.get_setting("theme").expect("read missing setting"),
            None
        );

        database
            .set_setting("theme", "light")
            .expect("write setting");
        assert_eq!(
            database.get_setting("theme").expect("read setting"),
            Some("light".to_string())
        );
    }

    #[test]
    fn setting_writes_replace_existing_values() {
        let database = Database::open_in_memory().expect("open database");
        database
            .set_setting("music_folder", "C:\\Music")
            .expect("write setting");
        database
            .set_setting("music_folder", "D:\\Audio")
            .expect("replace setting");

        assert_eq!(
            database.get_setting("music_folder").expect("read setting"),
            Some("D:\\Audio".to_string())
        );
    }
}
