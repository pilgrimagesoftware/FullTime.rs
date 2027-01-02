# Tasks

## 1. Error propagation from `PluginManager`

- [x] 1.1 Update `PluginManager::{fetch_standings, fetch_fixtures, fetch_results}` in `crates/fulltime-ui/src/ui/plugin_manager.rs` to return `Result<..., String>` with clear doc comments.
- [x] 1.2 Update `FulltimePluginManager` in `crates/fulltime-core/src/app/plugin_manager.rs` to return concise error strings on `PluginHost` failures (still logging full context via `tracing::warn!`) and keep zero prod `.unwrap()`/`.expect()`.

## 2. Activity alerts clear & inline retry banner

- [x] 2.1 Add `ActivityController::clear_alerts(&mut self, cx: &mut Context<Self>)` + unit tests in `crates/fulltime-ui/src/ui/activity.rs` (removes `Failed` entries, preserves `InProgress`/`Complete`, clears unread flag).
- [x] 2.2 Add a Clear action button to `crates/fulltime-ui/src/ui/views/components/alert_history_panel.rs` (wired via `status_bar.rs`) when alerts exist.
- [x] 2.3 Update `crates/fulltime-ui/src/ui/views/root_view/fetch.rs` and `root_view.rs` to preserve partial data on partial failure, record the real error message in `ActivityController` and `RootView::last_fetch_error`, and render a theme-styled inline error banner with a **Retry** button on content screens when `!is_loading` and `last_fetch_error` is `Some`.

## 3. Manual refresh & live plugin-toggle refresh

- [x] 3.1 Add `RootView::refresh_competition`, a Refresh button in `crates/fulltime-ui/src/ui/views/components/league_selector.rs` (disabled while loading or without a selected competition), and a `RefreshCompetition` shortcut (`cmd-r` / `ctrl-r`) in `crates/fulltime-ui/src/ui/actions.rs` + `root_view.rs`.
- [x] 3.2 Add `RootView::refresh_leagues` (in `root_view.rs` or `root_view/leagues.rs` to stay <= 500 lines) and invoke it from `crates/fulltime-ui/src/ui/views/plugins.rs` when toggling a plugin so the league/competition selectors update immediately without a restart (never holding the manager lock across UI updates).
- [x] 3.3 Add localized strings for Refresh, Retry, Clear alerts, and fetch error UI in `crates/fulltime-ui/i18n/en.yaml`.

## 4. Resilient default matchday & tests

- [x] 4.1 Refine `default_matchday_index` in `crates/fulltime-ui/src/ui/views/competition_data.rs` to prefer any `Live` group, then the first unfinished group after the last fully finished group, and add unit tests for an early-season postponed/rescheduled fixture.
- [x] 4.2 Add/update GPUI tests in `crates/fulltime-ui/src/ui/views/root_view/tests.rs` covering failed fetch recording the real error + `last_fetch_error` + Retry clearing it, manual refresh triggering a new fetch generation, and live plugin enable/disable refreshing the league selector.

## 5. Verification

- [x] 5.1 Run `make all` (`fmt-check`, `size-check`, `declared-check`, `pins-check`, `lint`, `test`, `build`) and `openspec validate refresh-and-alerts-retry --strict`; confirm zero warnings and every `.rs` file <= 500 lines.
