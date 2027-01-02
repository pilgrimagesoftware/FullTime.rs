# FullTime

A native desktop app for Bundesliga football league tables and scores, built with [GPUI](https://github.com/zed-industries/zed) (the UI framework behind Zed).

## Stack

- **UI**: [GPUI](https://github.com/zed-industries/zed) + [gpui-component](https://github.com/longbridge/gpui-component), via [`gpui-kit`](https://crates.io/crates/gpui-kit), in `crates/fulltime-ui`
- **App shell**: `crates/fulltime-core` — window/menu bootstrap, logging, the `FullTime` binary
- **Data**: [OpenLigaDB](https://www.openligadb.de/) REST API (planned; not yet wired into the UI)
- **i18n**: `rust-i18n`, locale catalogs under `crates/fulltime-ui/i18n/`

## Development

**Prerequisites**: Rust 1.100 (see `rust-toolchain.toml`)

```bash
# Run the app
cargo run -p fulltime-core

# Build the workspace
cargo build

# Format with the pinned nightly rustfmt
make fmt

# Full local gate (same as `make`)
make all
```

`make all` checks formatting, fails on any `.rs` file over 500 lines, any source file no module
declares and any third-party workflow `uses:` not pinned to a commit SHA, then runs clippy, tests
and the build.

## Plugin API keys

Plugins that declare `[auth]` read their key from `FULLTIME_PLUGIN_KEY_<PLUGIN_ID>` (uppercase, `-`
becomes `_`), else from `credentials.json` in the app's config directory
(`~/Library/Application Support/com.pilgrimagesoftware.fulltime/` on macOS):

```json
{ "plugin-id": "your-key" }
```

On Unix it must be a regular file (not a symlink) and is restricted to its owner when read.

## Architecture

`fulltime-ui` is the reusable GPUI application crate: theming (`data/theme.rs`), the header
nav (brand, league tabs, screen nav, light/dark toggle), and the five app screens (Standings,
Match, History, Team, Stats) under `ui/views/`, built from shared shell components in
`ui/views/components/`. `fulltime-core` is a thin binary crate that boots the GPUI app and
opens the main window; its `[[bin]]` target is named `FullTime`.

The UI currently renders the Claude Design mockup's layout as an empty-state skeleton —
league/match/team data and the OpenLigaDB integration land in a later change.

**Binary entry**: `crates/fulltime-core/src/main.rs`
**UI root view**: `crates/fulltime-ui/src/ui/views/root_view.rs`
