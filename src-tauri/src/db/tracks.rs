use std::collections::{HashMap, HashSet};

use rusqlite::{named_params, params, Connection, Transaction};
use serde::Serialize;

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackFileState {
    pub file_mtime: i64,
    pub file_size: i64,
}

#[derive(Debug, Clone)]
pub struct NewTrack {
    pub relative_path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub genre: Option<String>,
    pub track_no: Option<i64>,
    pub disc_no: Option<i64>,
    pub year: Option<i64>,
    pub duration_ms: i64,
    pub bitrate: Option<i64>,
    pub format: String,
    pub file_size: i64,
    pub file_mtime: i64,
}

#[derive(Debug, Clone)]
pub struct TrackIngest {
    pub track: NewTrack,
    pub is_new: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    Title,
    Artist,
    Album,
    Genre,
    Year,
    Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackSort {
    field: SortField,
    descending: bool,
}

impl TrackSort {
    pub fn parse(raw: &str) -> Result<Self, AppError> {
        let normalized = raw.trim().to_ascii_lowercase();
        let (field, direction) = normalized
            .rsplit_once('_')
            .unwrap_or((normalized.as_str(), "asc"));

        let field = match field {
            "title" => SortField::Title,
            "artist" => SortField::Artist,
            "album" => SortField::Album,
            "genre" => SortField::Genre,
            "year" => SortField::Year,
            "duration" => SortField::Duration,
            _ => {
                return Err(AppError::Validation(format!(
                    "unsupported track sort: {raw}"
                )));
            }
        };

        let descending = match direction {
            "asc" => false,
            "desc" => true,
            _ => {
                return Err(AppError::Validation(format!(
                    "unsupported track sort: {raw}"
                )));
            }
        };

        Ok(Self { field, descending })
    }

    fn order_by(self) -> String {
        let direction = if self.descending { "DESC" } else { "ASC" };
        match self.field {
            SortField::Title => format!("t.title COLLATE NOCASE {direction}"),
            SortField::Artist => format!("ar.name COLLATE NOCASE {direction}"),
            SortField::Album => format!("al.title COLLATE NOCASE {direction}"),
            SortField::Genre => {
                format!("g.name IS NULL ASC, g.name COLLATE NOCASE {direction}")
            }
            SortField::Year => format!("t.year IS NULL ASC, t.year {direction}"),
            SortField::Duration => format!("t.duration_ms {direction}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackRow {
    pub id: i64,
    pub relative_path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: Option<String>,
    pub year: Option<i64>,
    pub duration_ms: i64,
    pub track_no: Option<i64>,
    pub disc_no: Option<i64>,
}

const TRACK_SELECT: &str = "
    SELECT t.id, t.relative_path, t.title, ar.name, al.title, g.name,
           t.year, t.duration_ms, t.track_no, t.disc_no
    FROM tracks t
    JOIN artists ar ON ar.id = t.artist_id
    JOIN albums al ON al.id = t.album_id
    LEFT JOIN genres g ON g.id = t.genre_id
    WHERE t.title LIKE :pattern ESCAPE '\\'
       OR ar.name LIKE :pattern ESCAPE '\\'
       OR al.title LIKE :pattern ESCAPE '\\'";

const TRACK_COUNT: &str = "
    SELECT COUNT(*)
    FROM tracks t
    JOIN artists ar ON ar.id = t.artist_id
    JOIN albums al ON al.id = t.album_id
    WHERE t.title LIKE :pattern ESCAPE '\\'
       OR ar.name LIKE :pattern ESCAPE '\\'
       OR al.title LIKE :pattern ESCAPE '\\'";

pub fn get_tracks(
    connection: &Connection,
    query: &str,
    sort: TrackSort,
    offset: i64,
    limit: i64,
) -> Result<Vec<TrackRow>, AppError> {
    let sql = format!(
        "{TRACK_SELECT} ORDER BY {}, t.id ASC LIMIT :limit OFFSET :offset",
        sort.order_by()
    );
    let mut statement = connection.prepare(&sql)?;
    let pattern = like_pattern(query);
    let rows = statement.query_map(
        named_params! {
            ":pattern": pattern,
            ":limit": limit,
            ":offset": offset,
        },
        track_row,
    )?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn get_track_count(connection: &Connection, query: &str) -> Result<i64, AppError> {
    let count = connection.query_row(
        TRACK_COUNT,
        named_params! { ":pattern": like_pattern(query) },
        |row| row.get(0),
    )?;
    Ok(count)
}

pub fn track_file_states(
    connection: &Connection,
) -> Result<HashMap<String, TrackFileState>, AppError> {
    let mut statement =
        connection.prepare("SELECT relative_path, file_mtime, file_size FROM tracks")?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            TrackFileState {
                file_mtime: row.get(1)?,
                file_size: row.get(2)?,
            },
        ))
    })?;

    Ok(rows.collect::<Result<HashMap<_, _>, _>>()?)
}

pub fn upsert_tracks(
    connection: &mut Connection,
    ingests: &[TrackIngest],
) -> Result<(usize, usize), AppError> {
    let transaction = connection.transaction()?;
    let mut added = 0;
    let mut updated = 0;

    for ingest in ingests {
        upsert_track(&transaction, &ingest.track)?;
        if ingest.is_new {
            added += 1;
        } else {
            updated += 1;
        }
    }

    transaction.commit()?;
    Ok((added, updated))
}

pub fn remove_missing_tracks(
    connection: &mut Connection,
    seen: &HashSet<String>,
) -> Result<usize, AppError> {
    let existing = {
        let mut statement = connection.prepare("SELECT relative_path FROM tracks")?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>()?
    };
    let missing: Vec<String> = existing
        .into_iter()
        .filter(|path| !seen.contains(path))
        .collect();

    if missing.is_empty() {
        return Ok(0);
    }

    let transaction = connection.transaction()?;
    {
        let mut statement = transaction.prepare("DELETE FROM tracks WHERE relative_path = ?1")?;
        for path in &missing {
            statement.execute(params![path])?;
        }
    }
    transaction.commit()?;

    Ok(missing.len())
}

fn upsert_track(transaction: &Transaction, track: &NewTrack) -> Result<(), AppError> {
    let track_artist_id = artist_id(transaction, &track.artist)?;
    let album_artist_id = artist_id(transaction, &track.album_artist)?;
    let album_id = album_id(transaction, &track.album, album_artist_id, track.year)?;
    let genre_id = genre_id(transaction, track.genre.as_deref())?;

    transaction.execute(
        "INSERT INTO tracks (
            relative_path, title, artist_id, album_id, genre_id, track_no, disc_no,
            year, duration_ms, bitrate, format, file_size, file_mtime
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
        ON CONFLICT(relative_path) DO UPDATE SET
            title = excluded.title,
            artist_id = excluded.artist_id,
            album_id = excluded.album_id,
            genre_id = excluded.genre_id,
            track_no = excluded.track_no,
            disc_no = excluded.disc_no,
            year = excluded.year,
            duration_ms = excluded.duration_ms,
            bitrate = excluded.bitrate,
            format = excluded.format,
            file_size = excluded.file_size,
            file_mtime = excluded.file_mtime",
        params![
            track.relative_path,
            track.title,
            track_artist_id,
            album_id,
            genre_id,
            track.track_no,
            track.disc_no,
            track.year,
            track.duration_ms,
            track.bitrate,
            track.format,
            track.file_size,
            track.file_mtime,
        ],
    )?;

    Ok(())
}

fn artist_id(transaction: &Transaction, name: &str) -> Result<i64, AppError> {
    transaction.execute(
        "INSERT INTO artists (name) VALUES (?1)
         ON CONFLICT(name) DO NOTHING",
        params![name],
    )?;
    let id = transaction.query_row(
        "SELECT id FROM artists WHERE name = ?1",
        params![name],
        |row| row.get(0),
    )?;
    Ok(id)
}

fn album_id(
    transaction: &Transaction,
    title: &str,
    album_artist_id: i64,
    year: Option<i64>,
) -> Result<i64, AppError> {
    transaction.execute(
        "INSERT INTO albums (title, album_artist_id, year) VALUES (?1, ?2, ?3)
         ON CONFLICT(title, album_artist_id) DO UPDATE SET
            year = COALESCE(albums.year, excluded.year)",
        params![title, album_artist_id, year],
    )?;
    let id = transaction.query_row(
        "SELECT id FROM albums WHERE title = ?1 AND album_artist_id = ?2",
        params![title, album_artist_id],
        |row| row.get(0),
    )?;
    Ok(id)
}

fn genre_id(transaction: &Transaction, name: Option<&str>) -> Result<Option<i64>, AppError> {
    let Some(name) = name else {
        return Ok(None);
    };

    transaction.execute(
        "INSERT INTO genres (name) VALUES (?1)
         ON CONFLICT(name) DO NOTHING",
        params![name],
    )?;
    let id = transaction.query_row(
        "SELECT id FROM genres WHERE name = ?1",
        params![name],
        |row| row.get(0),
    )?;
    Ok(Some(id))
}

fn track_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TrackRow> {
    Ok(TrackRow {
        id: row.get(0)?,
        relative_path: row.get(1)?,
        title: row.get(2)?,
        artist: row.get(3)?,
        album: row.get(4)?,
        genre: row.get(5)?,
        year: row.get(6)?,
        duration_ms: row.get(7)?,
        track_no: row.get(8)?,
        disc_no: row.get(9)?,
    })
}

fn like_pattern(query: &str) -> String {
    let mut pattern = String::with_capacity(query.len() + 2);
    pattern.push('%');
    for character in query.chars() {
        if matches!(character, '%' | '_' | '\\') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    fn track(title: &str, artist: &str, album: &str) -> NewTrack {
        NewTrack {
            relative_path: format!("{artist}/{album}/{title}.wav"),
            title: title.into(),
            artist: artist.into(),
            album: album.into(),
            album_artist: artist.into(),
            genre: None,
            track_no: None,
            disc_no: None,
            year: None,
            duration_ms: 60_000,
            bitrate: Some(1_411),
            format: "wav".into(),
            file_size: 1_000,
            file_mtime: 1,
        }
    }

    fn insert(database: &Database, tracks: Vec<NewTrack>) {
        let ingests: Vec<TrackIngest> = tracks
            .into_iter()
            .map(|track| TrackIngest {
                track,
                is_new: true,
            })
            .collect();
        database.upsert_tracks(&ingests).expect("insert tracks");
    }

    fn sample_library() -> Database {
        let database = Database::open_in_memory().expect("open database");
        let mut alpha = track("Alpha", "A Band", "First");
        alpha.genre = Some("Rock".into());
        alpha.year = Some(2001);
        alpha.duration_ms = 61_000;
        let mut beta = track("Beta", "B Band", "Second");
        beta.year = None;
        beta.duration_ms = 125_000;
        let mut gamma = track("Gamma", "A Band", "First");
        gamma.genre = Some("Jazz".into());
        gamma.year = Some(1999);
        gamma.duration_ms = 30_000;
        let mut delta = track("Delta", "C Band", "Third");
        delta.genre = Some("Rock".into());
        delta.year = Some(2020);
        delta.duration_ms = 90_000;

        insert(&database, vec![alpha, beta, gamma, delta]);
        database
    }

    fn titles(database: &Database, query: &str, sort: &str) -> Vec<String> {
        database
            .get_tracks(query, TrackSort::parse(sort).expect("valid sort"), 0, 100)
            .expect("query tracks")
            .into_iter()
            .map(|track| track.title)
            .collect()
    }

    #[test]
    fn searches_title_artist_and_album() {
        let database = sample_library();

        assert_eq!(titles(&database, "alpha", "title_asc"), ["Alpha"]);
        assert_eq!(titles(&database, "A Band", "title_asc"), ["Alpha", "Gamma"]);
        assert_eq!(titles(&database, "First", "title_asc"), ["Alpha", "Gamma"]);
        assert!(titles(&database, "Rock", "title_asc").is_empty());
    }

    #[test]
    fn sorts_by_columns_and_direction() {
        let database = sample_library();

        assert_eq!(
            titles(&database, "", "title_asc"),
            ["Alpha", "Beta", "Delta", "Gamma"]
        );
        assert_eq!(
            titles(&database, "", "title_desc"),
            ["Gamma", "Delta", "Beta", "Alpha"]
        );
        assert_eq!(
            titles(&database, "", "artist_asc"),
            ["Alpha", "Gamma", "Beta", "Delta"]
        );
        assert_eq!(
            titles(&database, "", "duration_desc"),
            ["Beta", "Delta", "Alpha", "Gamma"]
        );
        assert_eq!(
            titles(&database, "", "year_asc"),
            ["Gamma", "Alpha", "Delta", "Beta"]
        );
    }

    #[test]
    fn pages_tracks_and_counts_the_full_search() {
        let database = sample_library();

        let page = database
            .get_tracks("", TrackSort::parse("title_asc").expect("valid sort"), 1, 2)
            .expect("query page");
        assert_eq!(
            page.into_iter()
                .map(|track| track.title)
                .collect::<Vec<_>>(),
            ["Beta", "Delta"]
        );
        assert_eq!(database.get_track_count("A Band").expect("count tracks"), 2);
        assert_eq!(database.get_track_count("").expect("count tracks"), 4);
    }

    #[test]
    fn escapes_like_wildcards_in_search() {
        let database = Database::open_in_memory().expect("open database");
        insert(&database, vec![track("100% Real", "A Band", "First")]);

        assert_eq!(
            database
                .get_tracks(
                    "100%",
                    TrackSort::parse("title_asc").expect("valid sort"),
                    0,
                    10
                )
                .expect("query tracks")
                .len(),
            1
        );
        assert_eq!(
            database
                .get_tracks(
                    "100_",
                    TrackSort::parse("title_asc").expect("valid sort"),
                    0,
                    10
                )
                .expect("query tracks")
                .len(),
            0
        );
    }

    #[test]
    fn upserts_update_metadata_without_resetting_play_state() {
        let database = Database::open_in_memory().expect("open database");
        let mut original = track("Alpha", "A Band", "First");
        original.year = Some(2001);
        insert(&database, vec![original.clone()]);

        let id = database
            .get_tracks(
                "Alpha",
                TrackSort::parse("title_asc").expect("valid sort"),
                0,
                10,
            )
            .expect("query tracks")[0]
            .id;
        database
            .with_connection(|connection| {
                connection.execute(
                    "UPDATE tracks SET play_count = 7 WHERE id = ?1",
                    params![id],
                )?;
                Ok(())
            })
            .expect("seed play count");

        original.title = "Alpha (Remastered)".into();
        original.year = Some(2024);
        database
            .upsert_tracks(&[TrackIngest {
                track: original,
                is_new: false,
            }])
            .expect("update track");

        let updated = database
            .get_tracks(
                "Remastered",
                TrackSort::parse("title_asc").expect("valid sort"),
                0,
                10,
            )
            .expect("query tracks");
        assert_eq!(updated.len(), 1);
        assert_eq!(updated[0].year, Some(2024));
        let play_count: i64 = database
            .with_connection(|connection| {
                Ok(connection.query_row(
                    "SELECT play_count FROM tracks WHERE id = ?1",
                    params![id],
                    |row| row.get(0),
                )?)
            })
            .expect("read play count");
        assert_eq!(play_count, 7);
    }

    #[test]
    fn file_states_and_missing_track_removal() {
        let database = sample_library();
        assert_eq!(database.track_file_states().expect("file states").len(), 4);

        let mut seen = HashSet::new();
        seen.insert("A Band/First/Alpha.wav".to_string());

        assert_eq!(
            database
                .remove_missing_tracks(&seen)
                .expect("remove tracks"),
            3
        );
        assert_eq!(database.track_count().expect("count tracks"), 1);
    }

    #[test]
    fn rejects_invalid_sort_values() {
        assert!(TrackSort::parse("title_asc").is_ok());
        assert!(TrackSort::parse("duration_desc").is_ok());
        assert!(TrackSort::parse("unknown_asc").is_err());
        assert!(TrackSort::parse("title_sideways").is_err());
    }
}
