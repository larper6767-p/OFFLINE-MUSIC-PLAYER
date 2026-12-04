use std::path::Path;

use lofty::{
    file::{AudioFile, TaggedFileExt},
    tag::{Accessor, ItemKey},
};
use thiserror::Error;

use crate::db::NewTrack;

pub const UNKNOWN_ARTIST: &str = "Unknown Artist";
pub const UNKNOWN_ALBUM: &str = "Unknown Album";
pub const UNKNOWN_TITLE: &str = "Unknown Title";

#[derive(Debug, Error)]
pub enum MetadataError {
    #[error("could not read audio file: {0}")]
    Audio(#[from] lofty::error::FileParseError),
}

pub fn read_track(
    path: &Path,
    relative_path: &str,
    file_size: i64,
    file_mtime: i64,
) -> Result<NewTrack, MetadataError> {
    let tagged_file = lofty::read_from_path(path)?;
    let tag = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag());
    let properties = tagged_file.properties();

    let title = tag
        .and_then(|tag| text(tag.title()))
        .unwrap_or_else(|| file_title(path));
    let artist = tag
        .and_then(|tag| text(tag.artist()))
        .unwrap_or_else(|| UNKNOWN_ARTIST.to_string());
    let album_artist = tag
        .and_then(|tag| tag.get_string(ItemKey::AlbumArtist))
        .and_then(clean_text)
        .or_else(|| tag.and_then(|tag| text(tag.artist())))
        .unwrap_or_else(|| UNKNOWN_ARTIST.to_string());
    let album = tag
        .and_then(|tag| text(tag.album()))
        .unwrap_or_else(|| UNKNOWN_ALBUM.to_string());
    let genre = tag.and_then(|tag| text(tag.genre()));
    let year = tag
        .and_then(|tag| tag.date())
        .map(|date| i64::from(date.year));

    let format = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let duration_ms = i64::try_from(properties.duration().as_millis()).unwrap_or(i64::MAX);
    let bitrate = properties
        .audio_bitrate()
        .or_else(|| properties.overall_bitrate())
        .map(i64::from);

    Ok(NewTrack {
        relative_path: relative_path.to_string(),
        title,
        artist,
        album,
        album_artist,
        genre,
        track_no: tag.and_then(|tag| tag.track()).map(i64::from),
        disc_no: tag.and_then(|tag| tag.disk()).map(i64::from),
        year,
        duration_ms,
        bitrate,
        format,
        file_size,
        file_mtime,
    })
}

fn text(value: Option<std::borrow::Cow<'_, str>>) -> Option<String> {
    value.and_then(|value| clean_text(value.as_ref()))
}

fn clean_text(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn file_title(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(clean_text)
        .unwrap_or_else(|| UNKNOWN_TITLE.to_string())
}
