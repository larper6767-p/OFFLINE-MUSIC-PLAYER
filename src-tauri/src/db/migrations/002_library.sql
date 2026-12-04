CREATE TABLE artists (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);

CREATE TABLE albums (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    album_artist_id INTEGER NOT NULL REFERENCES artists(id),
    year INTEGER,
    UNIQUE (title, album_artist_id)
);

CREATE TABLE genres (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);

CREATE TABLE tracks (
    id INTEGER PRIMARY KEY,
    relative_path TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    artist_id INTEGER NOT NULL REFERENCES artists(id),
    album_id INTEGER NOT NULL REFERENCES albums(id),
    genre_id INTEGER REFERENCES genres(id),
    track_no INTEGER,
    disc_no INTEGER,
    year INTEGER,
    duration_ms INTEGER NOT NULL,
    bitrate INTEGER,
    format TEXT NOT NULL,
    file_size INTEGER NOT NULL,
    file_mtime INTEGER NOT NULL,
    added_at TEXT NOT NULL DEFAULT (datetime('now')),
    play_count INTEGER NOT NULL DEFAULT 0,
    last_played TEXT
);

CREATE INDEX tracks_artist_id_idx ON tracks(artist_id);
CREATE INDEX tracks_album_id_idx ON tracks(album_id);
CREATE INDEX tracks_genre_id_idx ON tracks(genre_id);
CREATE INDEX tracks_title_idx ON tracks(title);
