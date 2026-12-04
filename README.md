# Offline Music Player

Personal-use, offline-first desktop music player built with Tauri 2, Svelte 5, and
TypeScript. Library management, playlists, theming, and an optional downloader.

## Prerequisites

- Node.js 20.19+ (project is developed on Node 24)
- Rust stable (MSVC toolchain)
- Visual Studio 2022 Build Tools with the **Desktop development with C++** workload
- WebView2 runtime (preinstalled on current Windows builds)

## Getting started

```sh
npm install
npm run dev
```

`npm run dev` starts Vite and launches the Tauri window.

## Scripts

| Script               | Purpose                                 |
| -------------------- | --------------------------------------- |
| `npm run dev`        | Run the desktop app (Vite + Tauri)      |
| `npm run dev:web`    | Run the UI in a browser (no Tauri APIs) |
| `npm run build`      | Build the desktop application           |
| `npm run build:web`  | Build the frontend only                 |
| `npm run check`      | `svelte-check` type checking            |
| `npm run lint`       | ESLint + Prettier checks                |
| `npm run test`       | Vitest + `cargo test`                   |
| `npm run check:rust` | `cargo clippy -- -D warnings`           |
| `npm run fmt:rust`   | `cargo fmt`                             |

## Status

Milestone 1, phase 1: project scaffold, tooling, and themed shell. The theme
loader, SQLite settings, and folder picker follow in the next phases.
