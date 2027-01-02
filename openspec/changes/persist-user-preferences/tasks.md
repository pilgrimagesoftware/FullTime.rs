# Tasks

## 1. Preferences model & atomic file store

- [x] 1.1 Derive `Serialize` and `Deserialize` (`#[serde(rename_all = "kebab-case")]`) on `ThemeKey` in `crates/fulltime-ui/src/data/theme.rs` and add a helper `FullTimeTheme::for_key(key: ThemeKey) -> Self` (or equivalent) with doc comments.
- [x] 1.2 Create `crates/fulltime-ui/src/data/preferences.rs` (declared in `crates/fulltime-ui/src/lib.rs`) with `UserPreferences` (`theme`, `selected_plugin_id`, `selected_competition_id`) and `PreferencesStore` (`gpui_kit::Global`) implementing `load_from_file` (graceful missing/corrupt fallback) and atomic `save` / `update` (zero prod `.unwrap()`/`.expect()`).
- [x] 1.3 Add unit tests in `crates/fulltime-ui/src/data/preferences.rs` covering round-trip save/load, missing file defaults, corrupt JSON fallback, partial/unknown JSON fields, and no leftover temp file after save.

## 2. Startup wiring & `RootView` integration

- [x] 2.1 Expose `app_data_dir()` as `pub(super)` in `crates/fulltime-core/src/app/plugin_manager.rs`, load `PreferencesStore::load_from_file(app_data_dir().join("preferences.json"))` in `crates/fulltime-core/src/app/mod.rs`, and apply the saved `ThemeKey` in `crates/fulltime-ui/src/ui/app/mod.rs` before opening the main window.
- [x] 2.2 Update `RootView` (`root_view.rs` & `root_view/leagues.rs`) to restore saved `selected_plugin_id` and `selected_competition_id` on startup (falling back gracefully when missing/disabled) and persist updates on theme toggle, league selection, competition selection, and plugin-toggle selection changes.
- [x] 2.3 Add GPUI tests in `crates/fulltime-ui/src/ui/views/root_view/tests.rs` (using an isolated temp path) verifying startup restore of saved theme + league + competition, fallback when saved plugin or competition is unavailable, and persistence on theme toggle and selection changes.

## 3. Verification

- [x] 3.1 Run `make all` (`fmt-check`, `size-check`, `declared-check`, `pins-check`, `lint`, `test`, `build`) and `openspec validate persist-user-preferences --strict`; confirm zero warnings and every `.rs` file <= 500 lines.
