# Project: Offline Music Player (Tauri + Svelte + TypeScript)

Personal-use, offline-first desktop music player. Library management, playlists,
full theming, and an optional downloader. Everything except downloading and
metadata lookup MUST work with no internet.

## Stack

- Shell: Tauri 2 (Rust backend in `src-tauri/`)
- UI: Svelte + TypeScript + Vite (in `src/`)
- DB: SQLite via `rusqlite` (or `sqlx`), stored in the app data dir
- Tags: `lofty` crate. Scanning: `walkdir`, watching: `notify`
- Playback: HTML `<audio>` first, behind a `Player` interface (Rust `rodio`/`symphonia` may replace it later)
- Downloader: yt-dlp + ffmpeg as Tauri sidecars, wrapped in a source plugin

## Folder structure

```
src/
  lib/
    api/          # ONLY place that calls Tauri invoke(); typed wrappers
    player/       # Player interface + implementations
    stores/       # Svelte stores (library, queue, settings, theme)
    components/   # dumb, reusable UI
    views/        # screens (Library, Artists, Albums, Playlists, Settings)
    themes/       # theme JSON files + loader
src-tauri/src/
  main.rs
  commands.rs     # thin Tauri commands; no business logic
  db/             # connection, migrations/, queries
  library/        # scanner, tag reading, watcher, organizer
  downloader/     # queue, sources/ (one file per source), sidecar runner
  audio/          # (later) Rust playback engine
  error.rs        # one AppError type
docs/DECISIONS.md # log every non-obvious decision here
```

## Architecture rules (do not break)

1. **Layering**: UI -> `lib/api` -> Tauri commands -> domain modules (library, downloader, db). Never skip a layer. Components never call `invoke()` directly.
2. **Commands are thin**: `commands.rs` validates input and delegates. Logic lives in domain modules so it is testable without Tauri.
3. **Modules are independent**: `downloader` talks to `library` only through one function (`import_file(path)`). `library` knows nothing about downloading. The UI knows nothing about yt-dlp.
4. **Downloader sources are plugins**: each source implements a `Source` trait (`search`, `fetch`). Adding or removing a source must not touch core code.
5. **Playback behind an interface**: the UI uses `Player` (`play`, `pause`, `seek`, `setVolume`, `onEnded`, ...). Never use `<audio>` directly in components.
6. **Long work is async/background**: scanning, tag writing, downloading, and conversion run on background threads/tasks and report progress through Tauri events. Never block the UI thread or a command.
7. **Paths**: store paths relative to the library root. Resolve to absolute only at the file-access boundary. Use `PathBuf`, never string concatenation.
8. **Database**: all schema changes go through numbered migrations in `db/migrations/`. Never edit an applied migration. Playlist order uses a `position` column. Use transactions for bulk inserts.
9. **Errors**: one `AppError` enum (`thiserror`), serialisable to the frontend. No `unwrap()`/`expect()` outside tests and startup. Show user-friendly errors in the UI.
10. **Offline-first**: network features (MusicBrainz, downloads, updates) are optional, fail gracefully, and are never required at startup.
11. **Security**: keep Tauri capabilities/permissions minimal; only allow the fs scopes and sidecar commands actually needed. Never pass user strings into a shell; pass args as arrays.

## Theming rules (customization is a core feature)

- NEVER hard-code colors, fonts, radii, spacing, or shadows in components. Use CSS variables only (`--bg`, `--surface`, `--text`, `--text-muted`, `--accent`, `--radius`, `--font-ui`, ...).
- A theme is a JSON file of token -> value. Loader applies tokens to `:root` at runtime.
- Ship built-in themes (dark, light, AMOLED). Support import/export of theme files.
- Layout options (sidebar, list/grid, density, art size) are settings stored in the DB, not code branches.
- New components must work under every theme; check at least dark and light before finishing.

## Code style

- TypeScript `strict: true`. No `any` without a comment explaining why.
- Rust: `cargo fmt` and `cargo clippy -- -D warnings` must pass.
- Frontend: ESLint + Prettier; `svelte-check` must pass.
- Small files, single responsibility. Prefer clear names over comments; comment the *why*.
- Shared types between Rust and TS should be kept in sync (consider `ts-rs` or `specta` to generate them).

## Workflow rules for the AI agent

- Work in **small vertical slices** (e.g. "scan folder -> store -> show in table"), not big-bang rewrites.
- Before coding a feature: state the plan in a few lines and which files you will touch.
- After each slice: it must compile, run, and be committed with a clear message (`feat:`, `fix:`, `refactor:`, `chore:`).
- Do not add dependencies without saying why. Prefer the standard library and the crates listed above.
- Do not implement features outside the current milestone. Put ideas in `docs/DECISIONS.md` or a TODO list.
- Write tests for: tag parsing, path/organizer rules, DB queries, migrations, and download-pipeline logic.
- Ask before: changing the DB schema in a breaking way, changing folder structure, or replacing a core library.
- Update `docs/DECISIONS.md` when making a non-obvious choice.

## Milestones (build in this order)

1. Scaffold, window, folder picker
2. Scanner -> SQLite -> track table
3. Playback (Player interface) + queue/shuffle/repeat
4. Library views (artists, albums, genres), search, sort
5. Playlists (CRUD, reorder, add/remove)
6. Theming system + built-in themes + theme editor
7. Tag editing, MusicBrainz lookup (optional), auto-organize files
8. Downloader (sidecars, queue, progress, import pipeline)
9. Polish: smart playlists, EQ, media keys, M3U import/export, shortcuts

## Definition of done (every slice)

- Builds with no warnings, lint and type checks pass
- Works offline (unless it is a network feature)
- Respects the theme tokens
- Background work does not freeze the UI
- Committed with a clear message
