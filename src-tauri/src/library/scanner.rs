use std::{
    collections::HashSet,
    fs,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::UNIX_EPOCH,
};

use serde::Serialize;
use walkdir::WalkDir;

use super::metadata;
use crate::{
    db::{Database, TrackFileState, TrackIngest},
    error::AppError,
};

const BATCH_SIZE: usize = 500;
const SUPPORTED_EXTENSIONS: &[&str] = &["mp3", "flac", "ogg", "opus", "m4a", "wav", "aac"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub scanned: usize,
    pub total: usize,
    pub current_file: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
    pub skipped: usize,
    pub errors: usize,
    pub cancelled: bool,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct ScanManager {
    running: Mutex<Option<Arc<AtomicBool>>>,
}

impl ScanManager {
    pub fn try_start(&self) -> Result<Arc<AtomicBool>, AppError> {
        let mut running = self
            .running
            .lock()
            .map_err(|_| AppError::Internal("scan lock was poisoned".into()))?;
        if running.is_some() {
            return Err(AppError::Validation("a scan is already running".into()));
        }

        let token = Arc::new(AtomicBool::new(false));
        *running = Some(token.clone());
        Ok(token)
    }

    pub fn cancel(&self) -> Result<bool, AppError> {
        let running = self
            .running
            .lock()
            .map_err(|_| AppError::Internal("scan lock was poisoned".into()))?;
        Ok(running.as_ref().is_some_and(|token| {
            token.store(true, Ordering::Relaxed);
            true
        }))
    }

    pub fn finish(&self, token: &Arc<AtomicBool>) {
        if let Ok(mut running) = self.running.lock() {
            if running
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(current, token))
            {
                *running = None;
            }
        }
    }
}

pub fn scan(
    database: &Database,
    root: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(ScanProgress),
) -> Result<ScanSummary, AppError> {
    if !root.is_dir() {
        return Err(AppError::Validation(
            "the music folder is not available".into(),
        ));
    }

    let existing = database.track_file_states()?;
    let mut summary = ScanSummary::default();
    let mut candidates = Vec::new();
    let mut walk_errors = 0;

    for entry in WalkDir::new(root).follow_links(false).into_iter() {
        if cancel.load(Ordering::Relaxed) {
            summary.cancelled = true;
            summary.errors = walk_errors;
            return Ok(summary);
        }

        match entry {
            Ok(entry) if entry.file_type().is_file() && is_supported(entry.path()) => {
                candidates.push(entry.into_path());
            }
            Ok(_) => {}
            Err(_) => walk_errors += 1,
        }
    }

    summary.errors = walk_errors;
    let total = candidates.len();
    let mut seen = HashSet::with_capacity(total);
    let mut pending: Vec<TrackIngest> = Vec::with_capacity(BATCH_SIZE);

    for (index, path) in candidates.into_iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            summary.cancelled = true;
            break;
        }

        let relative_path = match path.strip_prefix(root) {
            Ok(path) => normalize_relative(path),
            Err(_) => {
                summary.errors += 1;
                report(progress, index, total, path.to_string_lossy().into_owned());
                continue;
            }
        };
        seen.insert(relative_path.clone());

        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(_) => {
                summary.errors += 1;
                report(progress, index, total, relative_path);
                continue;
            }
        };
        let file_size = i64::try_from(metadata.len()).unwrap_or(i64::MAX);
        let file_mtime = modified_millis(&metadata);

        if let Some(state) = existing.get(&relative_path) {
            if unchanged(state, file_mtime, file_size) {
                summary.skipped += 1;
                report(progress, index, total, relative_path);
                continue;
            }
        }

        match metadata::read_track(&path, &relative_path, file_size, file_mtime) {
            Ok(track) => {
                let is_new = !existing.contains_key(&relative_path);
                pending.push(TrackIngest { track, is_new });

                if pending.len() >= BATCH_SIZE {
                    flush(database, &mut pending, &mut summary)?;
                }
            }
            Err(_) => summary.errors += 1,
        }

        report(progress, index, total, relative_path);
    }

    flush(database, &mut pending, &mut summary)?;

    if summary.cancelled {
        return Ok(summary);
    }

    // A walk error means part of the tree was not seen. Pruning would remove
    // valid rows for files we simply failed to visit.
    if walk_errors == 0 {
        summary.removed = database.remove_missing_tracks(&seen)?;
    }

    Ok(summary)
}

fn flush(
    database: &Database,
    pending: &mut Vec<TrackIngest>,
    summary: &mut ScanSummary,
) -> Result<(), AppError> {
    if pending.is_empty() {
        return Ok(());
    }

    let (added, updated) = database.upsert_tracks(pending)?;
    summary.added += added;
    summary.updated += updated;
    pending.clear();
    Ok(())
}

fn report(
    progress: &mut dyn FnMut(ScanProgress),
    index: usize,
    total: usize,
    current_file: String,
) {
    progress(ScanProgress {
        scanned: index + 1,
        total,
        current_file,
    });
}

fn unchanged(state: &TrackFileState, file_mtime: i64, file_size: i64) -> bool {
    state.file_mtime == file_mtime && state.file_size == file_size
}

fn is_supported(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            SUPPORTED_EXTENSIONS
                .iter()
                .any(|supported| extension.eq_ignore_ascii_case(supported))
        })
}

fn normalize_relative(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn modified_millis(metadata: &fs::Metadata) -> i64 {
    metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .and_then(|duration| i64::try_from(duration.as_millis()).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use std::{
        env, fs,
        path::PathBuf,
        sync::atomic::{AtomicBool, AtomicU64, Ordering},
    };

    use super::*;

    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempLibrary {
        path: PathBuf,
    }

    impl TempLibrary {
        fn new() -> Self {
            let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = env::temp_dir().join(format!(
                "offline-music-player-scan-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create temp library");
            Self { path }
        }
    }

    impl Drop for TempLibrary {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn write_wav(path: &Path, tags: &[(&str, &str)], sample_count: usize) {
        let fmt = {
            let mut data = Vec::new();
            data.extend_from_slice(&1_u16.to_le_bytes());
            data.extend_from_slice(&1_u16.to_le_bytes());
            data.extend_from_slice(&8_000_u32.to_le_bytes());
            data.extend_from_slice(&16_000_u32.to_le_bytes());
            data.extend_from_slice(&2_u16.to_le_bytes());
            data.extend_from_slice(&16_u16.to_le_bytes());
            data
        };
        let samples = vec![0_u8; sample_count * 2];
        let mut body = b"WAVE".to_vec();
        body.extend_from_slice(&riff_chunk(b"fmt ", &fmt));
        body.extend_from_slice(&riff_chunk(b"data", &samples));

        if !tags.is_empty() {
            let mut info = b"INFO".to_vec();
            for (key, value) in tags {
                let mut value = value.as_bytes().to_vec();
                value.push(0);
                info.extend_from_slice(&riff_chunk(
                    key.as_bytes().try_into().expect("four character tag"),
                    &value,
                ));
            }
            body.extend_from_slice(&riff_chunk(b"LIST", &info));
        }

        let mut file = Vec::new();
        file.extend_from_slice(b"RIFF");
        file.extend_from_slice(&(body.len() as u32).to_le_bytes());
        file.extend_from_slice(&body);
        fs::write(path, file).expect("write wav fixture");
    }

    fn riff_chunk(fourcc: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut chunk = Vec::with_capacity(data.len() + 9);
        chunk.extend_from_slice(fourcc);
        chunk.extend_from_slice(&(data.len() as u32).to_le_bytes());
        chunk.extend_from_slice(data);
        if !data.len().is_multiple_of(2) {
            chunk.push(0);
        }
        chunk
    }

    fn tagged_tags(title: &str) -> Vec<(&'static str, String)> {
        vec![
            ("INAM", title.to_string()),
            ("IART", "Fixture Artist".to_string()),
            ("IPRD", "Fixture Album".to_string()),
            ("IGNR", "Rock".to_string()),
            ("ICRD", "2021".to_string()),
            ("IPRT", "3".to_string()),
        ]
    }

    fn tags_as_refs<'a>(tags: &'a [(&'static str, String)]) -> Vec<(&'a str, &'a str)> {
        tags.iter()
            .map(|(key, value)| (*key, value.as_str()))
            .collect()
    }

    fn scan_library(
        database: &Database,
        library: &TempLibrary,
        cancel: &AtomicBool,
    ) -> ScanSummary {
        let mut last_progress: Option<ScanProgress> = None;
        let mut progress = |event| last_progress = Some(event);
        let summary = scan(database, &library.path, cancel, &mut progress).expect("scan library");
        if let Some(event) = last_progress {
            if event.total > 0 {
                assert_eq!(event.scanned, event.total);
            }
        }
        summary
    }

    fn insert_fixtures(library: &TempLibrary) {
        let tags = tagged_tags("First Song");
        write_wav(&library.path.join("tagged.wav"), &tags_as_refs(&tags), 800);
        write_wav(&library.path.join("untagged.wav"), &[], 800);
        fs::write(library.path.join("broken.mp3"), b"not audio").expect("write corrupt fixture");
    }

    #[test]
    fn scans_tags_fallbacks_and_corrupt_files() {
        let database = Database::open_in_memory().expect("open database");
        let library = TempLibrary::new();
        insert_fixtures(&library);

        let cancel = AtomicBool::new(false);
        let summary = scan_library(&database, &library, &cancel);

        assert_eq!(summary.added, 2);
        assert_eq!(summary.updated, 0);
        assert_eq!(summary.removed, 0);
        assert_eq!(summary.skipped, 0);
        assert_eq!(summary.errors, 1);
        assert!(!summary.cancelled);
        assert_eq!(database.get_track_count("").expect("count tracks"), 2);

        let tagged = database
            .get_tracks(
                "First Song",
                crate::db::TrackSort::parse("title_asc").expect("sort"),
                0,
                10,
            )
            .expect("query tagged track");
        assert_eq!(tagged.len(), 1);
        assert_eq!(tagged[0].artist, "Fixture Artist");
        assert_eq!(tagged[0].album, "Fixture Album");
        assert_eq!(tagged[0].genre.as_deref(), Some("Rock"));
        assert_eq!(tagged[0].year, Some(2021));
        assert_eq!(tagged[0].track_no, Some(3));
        assert!(tagged[0].duration_ms > 0);

        let untagged = database
            .get_tracks(
                "untagged",
                crate::db::TrackSort::parse("title_asc").expect("sort"),
                0,
                10,
            )
            .expect("query untagged track");
        assert_eq!(untagged.len(), 1);
        assert_eq!(untagged[0].artist, metadata::UNKNOWN_ARTIST);
        assert_eq!(untagged[0].album, metadata::UNKNOWN_ALBUM);
        assert_eq!(untagged[0].genre, None);
    }

    #[test]
    fn incremental_scan_skips_updates_and_removes() {
        let database = Database::open_in_memory().expect("open database");
        let library = TempLibrary::new();
        insert_fixtures(&library);
        let cancel = AtomicBool::new(false);

        let first = scan_library(&database, &library, &cancel);
        assert_eq!(first.added, 2);

        let unchanged = scan_library(&database, &library, &cancel);
        assert_eq!(unchanged.added, 0);
        assert_eq!(unchanged.updated, 0);
        assert_eq!(unchanged.removed, 0);
        assert_eq!(unchanged.skipped, 2);
        assert_eq!(unchanged.errors, 1);

        let tags = tagged_tags("Updated Song");
        write_wav(&library.path.join("tagged.wav"), &tags_as_refs(&tags), 801);
        let changed = scan_library(&database, &library, &cancel);
        assert_eq!(changed.added, 0);
        assert_eq!(changed.updated, 1);
        assert_eq!(changed.removed, 0);
        assert_eq!(changed.skipped, 1);
        assert_eq!(
            database
                .get_tracks(
                    "Updated Song",
                    crate::db::TrackSort::parse("title_asc").expect("sort"),
                    0,
                    10,
                )
                .expect("query updated track")
                .len(),
            1
        );

        fs::remove_file(library.path.join("untagged.wav")).expect("remove fixture");
        let removed = scan_library(&database, &library, &cancel);
        assert_eq!(removed.added, 0);
        assert_eq!(removed.updated, 0);
        assert_eq!(removed.removed, 1);
        assert_eq!(database.get_track_count("").expect("count tracks"), 1);
    }

    #[test]
    fn cancelled_scan_does_not_prune_existing_rows() {
        let database = Database::open_in_memory().expect("open database");
        let library = TempLibrary::new();
        insert_fixtures(&library);
        let cancel = AtomicBool::new(false);
        scan_library(&database, &library, &cancel);

        write_wav(
            &library.path.join("new.wav"),
            &tags_as_refs(&tagged_tags("New Song")),
            800,
        );
        cancel.store(true, Ordering::Relaxed);
        let summary = scan_library(&database, &library, &cancel);

        assert!(summary.cancelled);
        assert_eq!(summary.removed, 0);
        assert_eq!(database.get_track_count("").expect("count tracks"), 2);
    }

    #[test]
    fn scan_manager_allows_one_scan_at_a_time() {
        let manager = ScanManager::default();
        let first = manager.try_start().expect("start first scan");
        assert!(manager.try_start().is_err());
        assert!(manager.cancel().expect("cancel scan"));
        manager.finish(&first);
        assert!(manager.try_start().is_ok());
    }

    #[test]
    fn modified_millis_is_stable_for_a_file() {
        let library = TempLibrary::new();
        let path = library.path.join("timed.wav");
        write_wav(&path, &[], 800);
        let metadata = fs::metadata(&path).expect("read metadata");
        let first = modified_millis(&metadata);
        let second = modified_millis(&metadata);
        assert_eq!(first, second);
        assert!(first > 0);
    }

    #[test]
    fn rejects_a_missing_root() {
        let database = Database::open_in_memory().expect("open database");
        let library = TempLibrary::new();
        let root = library.path.join("missing");
        let cancel = AtomicBool::new(false);
        let mut progress = |_| {};
        let error =
            scan(&database, &root, &cancel, &mut progress).expect_err("missing root must fail");
        assert!(matches!(error, AppError::Validation(_)));
    }
}
