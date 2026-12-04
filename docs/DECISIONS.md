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

Milestone 1 has a single screen. A router adds a dependency and URL-sync
complexity that a desktop app does not need yet. Views will be selected through
a small Svelte store until navigation genuinely requires more structure.

### Theme tokens are CSS custom properties from day one

Components only reference `var(--token)`. This makes the milestone 6 theme
editor a data change rather than a component rewrite, and it prevents colors
from leaking into markup. Defaults for the dark palette live in `src/app.css`
until the runtime theme loader is added in phase 2.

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

- Tauri capabilities stay minimal: `core:default` only in milestone 1.
- Dialog permissions will be added only when the folder picker lands.
- The default CSP is left unset in development. It should be tightened before
  shipping.

## Planned choices (implemented in later phases, recorded here early)

### SQLite through `rusqlite` with the `bundled` feature

Synchronous, small, and the bundled feature compiles SQLite into the app, so
there is no dependency on a system SQLite installation. `sqlx` would add an
async runtime and query macro machinery that this app does not need. Database
work runs in `spawn_blocking` so commands never stall the UI.

### Numbered migrations with `PRAGMA user_version`

Migrations are `.sql` files under `src-tauri/src/db/migrations/`, applied in
order inside a transaction. A small runner using `user_version` avoids adding a
migration crate and keeps the rules ("never edit an applied migration") visible
in the repository.

### Settings are key/value rows in SQLite

The `settings` table stores both the chosen music folder and the active theme.
A generic `get_setting`/`set_setting` command pair keeps the command surface
small; validation stays in the command layer, and SQL stays in `db::queries`.

### Folder picking goes through `lib/api`

`@tauri-apps/plugin-dialog` is imported only by `src/lib/api/`. Components and
stores never call plugin APIs or `invoke()` directly.

### Playback and downloads are interfaces

Playback will sit behind a `Player` interface with an HTML audio implementation
first. Downloader sources will implement a `Source` trait and run through
yt-dlp/ffmpeg sidecars with argument arrays, never shell strings.
