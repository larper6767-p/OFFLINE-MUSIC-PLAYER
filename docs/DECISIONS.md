# Decisions

Non-obvious choices made in this project. Add an entry whenever a decision would
make a future reader ask "why was it done this way?".

## 2026-12-04 — Milestone 1 scaffold

### Tauri 2 + Svelte 5 + TypeScript + Vite

Chosen for a small native shell with a fast, typed UI. Tauri gives access to the
filesystem, SQLite, sidecars, and native dialogs without shipping a browser
runtime. Svelte keeps the UI small and has no virtual DOM overhead. Vite is the
standard Tauri frontend toolchain and starts quickly.

### Svelte 5 (runes) instead of Svelte 4

Svelte 5 is the current stable release. Runes (`$state`, `$derived`, `$props`)
keep component state explicit and work well with TypeScript `strict` mode.

### npm as the package manager

It ships with Node and needs no extra global tooling for a personal project.
`package-lock.json` keeps installs reproducible.

### No frontend router (for now)

Milestone 1 has a single window and a small view store (`library`/`settings`). A
router adds a dependency and URL-sync complexity that a desktop app does not need
yet. Views will move to a router only if navigation genuinely requires it.

### Theme tokens are CSS custom properties from day one

Components only reference `var(--token)`. This makes the milestone 6 theme
editor a data change rather than a component rewrite, and it prevents colors
from leaking into markup. The dark values in `src/app.css` remain only as
pre-hydration fallbacks; `src/lib/themes/dark.json` is the source of truth once
the app starts.

### App identity

- Product name: **Offline Music Player**
- Bundle identifier: **`com.offlinemusicplayer.desktop`**

The identifier determines the per-user app data directory, so changing it later
moves the database and settings. It should be reviewed before the first release.
A `.app` suffix was avoided because Tauri warns that it conflicts with the macOS
bundle extension.

### Tooling

- TypeScript `strict`, `noUnusedLocals`, `noUnusedParameters`, and
  `noUncheckedIndexedAccess`.
- ESLint 9 flat config with `typescript-eslint`, `eslint-plugin-svelte`, and
  `eslint-config-prettier`.
- Prettier for TS, Svelte, JSON, CSS, and Markdown.
- `svelte-check` for component types; `cargo fmt` and `cargo clippy -D warnings`
  for Rust.
- Vitest for frontend unit tests (unit-level only; no jsdom until a test needs
  it) and Rust's built-in test harness for backend logic.

### Security posture

- Tauri capabilities stay minimal: `core:default` plus `dialog:allow-open` for
  the folder picker. No `fs:` permissions or scopes are granted to the webview.
- The default CSP is left unset in development. It should be tightened before
  shipping.

## 2026-12-04 — Theme engine

### Theme JSON shape and validation

A theme is `{ id, name, colorScheme, tokens }`. Tokens are CSS custom property
names (`--bg`, `--accent`, ...) mapped to non-empty strings, so a theme can be
applied without a translation layer. All tokens in `REQUIRED_TOKENS` are
mandatory; extra `--custom` tokens are allowed so newer themes can add tokens
without breaking old ones. Malformed JSON, wrong types, invalid names, and
missing required tokens are rejected. Built-ins are parsed at module load; if
one is broken the app logs it and uses Dark.

`--sidebar-width` and `--content-max-width` are structural layout values, not
theme tokens. User-configurable layout belongs in the database settings later.

### First-paint theme cache

The selected theme id is mirrored to `localStorage` under
`offline-music-player.theme` and applied in `src/main.ts` before Svelte mounts.
SQLite is the source of truth; the cache is refreshed whenever the theme is
read from or saved to SQLite. It only prevents a flash of the wrong theme on
startup. The cached id is validated, and unknown/invalid values fall back to
Dark. This is the only localStorage use; real settings live in SQLite.

### Theme switcher lives in Settings

There is a real Settings view with a radio-style theme picker and live previews,
not a temporary debug button. The previews read each theme's tokens, so no
colors are hard-coded in the component. Changes are persisted through the
settings API; a save failure is shown in the panel instead of being ignored.

## 2026-12-04 — SQLite settings

### Database location and connection model

The database is `offline-music-player.db` in Tauri's per-user app data
directory (`app_data_dir`), created on first launch. A single `rusqlite`
connection lives behind a `std::sync::Mutex` in managed state. Commands run
database work through `spawn_blocking` so the UI thread never blocks. A pool or
async SQLite layer would add dependencies and complexity for a single-user app
with one writer. The scanner now writes in 500-row transactions and only holds
the connection lock for each batch, which keeps this model sufficient.

### Migrations

Migrations are numbered `.sql` files embedded with `include_str!`; adding one
means adding a file and an entry to the static list, so it cannot be skipped at
runtime. `schema_migrations` records the applied version, name, and timestamp.
Each migration runs inside a transaction, and an already-applied version is
skipped. If the database contains a version newer than this build, startup
fails instead of running old code against a newer schema. Tests cover a fresh
database, an idempotent re-run, and the newer-schema guard.

### Settings commands and validation

`get_setting`/`set_setting` are generic key/value commands, but the command
layer enforces an allowlist (`theme`, `music_folder`), non-empty values, and
valid theme ids. SQL stays in `db::queries`; commands only validate and
delegate. This keeps the IPC surface small without letting the frontend write
arbitrary keys.

### Theme persistence and the first-paint cache

SQLite is the source of truth. On startup the app applies the cached theme
immediately, then reads the DB and reconciles: a valid saved theme wins and
refreshes the cache; a missing value persists the cached choice; an invalid
value falls back to the cache and is repaired. Theme changes are applied
optimistically and saved through `lib/api`; a failed save is reported in
Settings instead of being silently lost. The cache only prevents a flash of the
wrong theme; it is not a second settings store.

### Phase 2 dependencies

- `rusqlite` with `bundled`: chosen in the project spec; compiles SQLite into
  the app so there is no system SQLite dependency.
- `thiserror`: one serializable `AppError` type, as required by `CLAUDE.md`.
- `serde`: `AppError` implements `Serialize` for Tauri IPC. It was already in
  the dependency tree; this makes the direct use explicit.
- `@tauri-apps/api`: the official `invoke` client, imported only by
  `src/lib/api/`.
- `tauri-plugin-dialog` + `@tauri-apps/plugin-dialog`: the official native
  folder picker. The JavaScript half is imported only by
  `src/lib/api/folders.ts`; the capability grants only `dialog:allow-open`.

## 2026-12-04 — Folder picker

### Native dialog behind `lib/api`

The picker uses the official Tauri dialog plugin. The plugin is registered in
Rust, and `@tauri-apps/plugin-dialog` is imported only by
`src/lib/api/folders.ts`; components and stores call that wrapper. The selected
path is persisted through the existing thin `set_setting` command, so no
component or store touches `invoke()` or a plugin API directly.

### No webview filesystem scope

The capability adds only `dialog:allow-open`. No `fs:` permission or scope is
granted to the webview. The scanner reads files from Rust, where filesystem
access is deliberate and testable, instead of broadening webview permissions.

### Picker and persistence failure handling

Cancelling the dialog is a no-op. The store shows a notice if the dialog or the
database write fails, and it only updates the displayed folder after the save
succeeds. The button is disabled while the dialog is open, and startup loading
does not overwrite a selection made while it was in flight.

## 2026-12-04 — Library scanner

### Library schema

Migration `002_library.sql` adds normalized `artists`, `albums`, `genres`, and
`tracks` tables. Albums are unique by `(title, album_artist_id)`, so compilations
and same-titled albums by different artists do not collapse into one row.
`tracks.relative_path` is unique and is the scanner's identity for a file.
`artists.name` and `genres.name` are unique; unknown fallbacks are inserted as
normal rows (`Unknown Artist`, `Unknown Album`) only when a tag is missing.
Indexes cover the track foreign keys and title for the initial library queries.
`duration_ms` is integer milliseconds, `bitrate` is integer kbps (nullable), and
`file_mtime` is integer Unix milliseconds. `file_size` is bytes. These units are
chosen for exact incremental comparisons rather than display convenience.

### Scanner semantics

The scanner walks the saved folder with `walkdir` and accepts mp3, flac, ogg,
opus, m4a, wav, and aac case-insensitively. Paths are stored relative to the
library root with `/` separators, even on Windows, so the database is portable
and does not expose machine-specific absolute paths. A title falls back to the
file stem; artist/album fall back to the constants above; missing genre is NULL;
album artist falls back to the track artist. A corrupt file is counted in
`errors` and skipped; it never aborts the scan.

Incremental scans compare `file_mtime` and `file_size` against the DB and skip
unchanged files. Changed files are upserted (preserving `added_at`, `play_count`,
and `last_played`), and rows whose relative paths were not seen are deleted. A
walk error suppresses pruning for that scan because an unvisited part of the
tree would otherwise look deleted. Cancellation stops new work, flushes parsed
tracks already queued, and also suppresses pruning. Rows for corrupt files are
left alone rather than deleted; they will be retried on the next scan.

### Scanner runtime and events

One `ScanManager` lives in managed state and holds an `AtomicBool` cancellation
token; a second start is rejected. The scan runs in `spawn_blocking` so the UI
thread is never blocked. Upserts are committed in batches of 500. Progress is
emitted as `scan-progress` with `scanned`, `total`, and the current relative
path; the command wrapper throttles these events to roughly 10 per second while
always sending the final one. `scan-finished` contains `added`, `updated`,
`removed`, `skipped`, `errors`, `cancelled`, and an optional fatal `error`.
`skipped` and the extra fields make the incremental result observable without
changing the required event name. The manager is cleared before the finish event
so a new scan can start from the UI.

### Why `lofty`, `walkdir`, and serde derive

- `lofty` is the project-specified tag parser and supports every accepted
  container, tags, duration, and bitrate. It avoids format-specific parsing code.
- `walkdir` is the project-specified recursive walker and handles directory
  errors as entries instead of panicking.
- `serde`'s `derive` feature serializes command rows and scan event payloads.
  It was already a direct dependency; only the derive feature is new.
- Test fixtures are generated WAV files in the test, including one untagged and
  one corrupt file. This avoids committing binary audio while still exercising
  `lofty` and the scanner.

### Library UI and paging

The table loads 100 rows per page through `get_tracks(query, sort, offset,
limit)` and gets the matching count separately. Paging is used instead of a
virtualized list because it keeps the DOM small at 10k+ tracks with no extra
dependency. Search is debounced (250 ms) and matches title, artist, or album
with escaped SQL `LIKE` wildcards. Sort fields and directions are parsed from a
whitelist in `db::tracks`; SQL never interpolates arbitrary input. The UI uses
only theme tokens, and search/sort/page state is kept in `lib/stores/library.ts`
behind the typed `lib/api` wrappers.

## Planned choices (implemented in later phases, recorded here early)

### Playback and downloads are interfaces

Playback will sit behind a `Player` interface with an HTML audio implementation
first. Downloader sources will implement a `Source` trait and run through
yt-dlp/ffmpeg sidecars with argument arrays, never shell strings.
