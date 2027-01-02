# Design

## Context

`fulltime-core` already resolves a platform-standard app-data directory (`app_data_dir()` in `crates/fulltime-core/src/app/plugin_manager.rs`: `~/Library/Application Support/com.pilgrimagesoftware.fulltime` on macOS, `dirs::data_local_dir()/com.pilgrimagesoftware.fulltime` elsewhere) where `plugin_state.json` is stored. `fulltime-ui` already depends on `serde`, `serde_json`, `dirs`, and `tracing`.

## Decisions

### 1. Preferences Model & Atomic Store (`crates/fulltime-ui/src/data/preferences.rs`)
- Define `UserPreferences`:
  ```rust
  #[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
  #[serde(default)]
  pub struct UserPreferences {
      pub theme:                   ThemeKey,
      pub selected_plugin_id:      Option<String>,
      pub selected_competition_id: Option<String>,
  }
  ```
- Derive `Serialize` and `Deserialize` with `#[serde(rename_all = "kebab-case")]` on `ThemeKey` (`"pitch"`, `"pitch-night"`).
- `#[serde(default)]` ensures partially populated or older JSON files deserialize cleanly without failing.
- Wrap in `PreferencesStore` (implementing `gpui_kit::Global`):
  - `load_from_file(path: PathBuf) -> Self`: reads and parses JSON; returns `Default::default()` when missing; logs `tracing::warn!` and returns `Default::default()` when unreadable or invalid JSON.
  - `update(&mut self, mutate: impl FnOnce(&mut UserPreferences))`: clones/compares before saving so unchanged mutations do not hit disk; saves via write-to-sibling-temp-file + `std::fs::rename` (creating parent dirs as needed, logging `tracing::warn!` on failure and never panicking).
  - Never touches real user directories during tests: callers inject a `PathBuf` (production uses `app_data_dir().join("preferences.json")`; tests use a temp directory or omit the global entirely).

### 2. Startup Theme & Selection Restore
- Make `app_data_dir()` `pub(super)` in `crates/fulltime-core/src/app/plugin_manager.rs` so `crates/fulltime-core/src/app/mod.rs` loads `PreferencesStore::load_from_file(app_data_dir().join("preferences.json"))` and registers it with `cx.set_global(...)` before calling `fulltime_ui::ui::app::setup(cx)`.
- In `fulltime_ui::ui::app::setup(cx)` (where `FullTimeTheme` is initialized): read `ThemeKey` from `cx.try_global::<PreferencesStore>()` (defaulting to `ThemeKey::Pitch`) and initialize `FullTimeTheme` + `gpui_kit` theme colors with that key before opening the main window so there is no light-to-dark flicker.
- In `RootView::new`:
  - Read `(saved_plugin, saved_competition)` from `PreferencesStore` (if present).
  - Choose initial `plugin_id`: `saved_plugin` if it appears in `league_items`, else `league_items.first()`.
  - Pass `saved_competition` (only when `saved_plugin` matched!) into `select_league_with_competition(plugin_id, preferred_competition, window, cx)`: select `preferred_competition` if present in that plugin's `competitions()`, else fall back to `competitions.first()`.

### 3. Saving Changes
- Persist inside:
  - `RootView::toggle_theme`: saves updated `theme`.
  - `RootView::select_league` / `select_league_with_competition`: saves `selected_plugin_id` and `selected_competition_id`.
  - `RootView::select_competition`: saves `selected_competition_id`.
  - `RootView::refresh_leagues`: saves updated selection if disabling a plugin switched or cleared the active league.
- No-op cleanly when `PreferencesStore` is not registered as a global.

## Risks / Trade-offs
- Writes happen synchronously on user interaction (a ~100-byte JSON file); atomic temp-file + rename keeps the file valid even on crash.
- Avoid saving a stale competition ID from plugin A when falling back to plugin B: only honor `saved_competition_id` when `saved_plugin_id` matched.
- Keep all `.rs` files `<= 500` lines (`make size-check`) and zero prod `.unwrap()`/`.expect()`.
