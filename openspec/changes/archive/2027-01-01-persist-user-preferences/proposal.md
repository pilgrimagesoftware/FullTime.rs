# Proposal

## Why

Every time the user closes and relaunches Full Time, the app resets to the default light theme (`Pitch`) and the first available league and competition. Users who prefer dark mode (`PitchNight`) or follow a specific league/competition must re-select them on every launch.

## What Changes

- Add a `UserPreferences` model and atomic JSON persistence store (`preferences.json` in the existing platform app-data directory alongside `plugin_state.json`) with corrupt-file and missing-file fallback.
- Install `PreferencesStore` as a GPUI global at startup so the saved theme (`Pitch` / `PitchNight`) is applied before the main window opens (preventing a theme flash).
- Restore the saved league/plugin and competition on `RootView` startup when still available, falling back gracefully to the first available league/competition when the saved one is missing or disabled.
- Persist updates whenever the user toggles the theme or changes the selected league or competition.

## Capabilities

### New Capabilities

- `user-preferences`: Persists and restores the user's selected theme, league/plugin, and competition across app launches with graceful fallback when saved selections are unavailable or the preferences file is corrupt.

### Modified Capabilities

*(none)*

## Impact

- `crates/fulltime-ui/src/data/preferences.rs` (new) & `crates/fulltime-ui/src/lib.rs`: `UserPreferences` + `PreferencesStore` (`gpui_kit::Global`) with atomic file save, safe fallback on missing/corrupt JSON, and unit tests.
- `crates/fulltime-ui/src/data/theme.rs`: Derive `Serialize`/`Deserialize` (`kebab-case`) on `ThemeKey`.
- `crates/fulltime-ui/src/ui/app/mod.rs` & `crates/fulltime-core/src/app/{mod,plugin_manager}.rs`: Share `app_data_dir()`, load `PreferencesStore` from `preferences.json`, and apply the saved theme before opening the window.
- `crates/fulltime-ui/src/ui/views/{root_view,root_view/leagues,root_view/tests}.rs`: Restore saved league/competition on startup with fallback, persist theme/league/competition changes, and add GPUI tests using isolated temp paths.
