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

- Tauri capabilities stay minimal: `core:default` only in milestone 1.
- Dialog permissions will be added only when the folder picker lands.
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
SQLite is the source of truth once the settings store lands; the cache only
prevents a flash of the wrong theme on startup. The cached id is validated, and
unknown/invalid values fall back to Dark. This is the only localStorage use;
real settings live in SQLite.

### Theme switcher lives in Settings

There is a real Settings view with a radio-style theme picker and live previews,
not a temporary debug button. The previews read each theme's tokens, so no
colors are hard-coded in the component.

## Planned choices (implemented in later phases, recorded here early)

### SQLite through `rusqlite` with the `bundled` feature

Synchronous, small, and the bundled feature compiles SQLite into the app, so
there is no dependency on a system SQLite installation. `sqlx` would add an
async runtime and query macro machinery that this app does not need. Database
work runs in `spawn_blocking` so commands never stall the UI.

### Numbered migrations with a `schema_migrations` table

Migrations are `.sql` files under `src-tauri/src/db/migrations/`, applied in
order inside a transaction. A small `schema_migrations` table records the
applied version, which makes the history inspectable with plain SQL and avoids
adding a migration crate. The rules ("never edit an applied migration", one
transaction per migration) stay visible in the repository.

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
