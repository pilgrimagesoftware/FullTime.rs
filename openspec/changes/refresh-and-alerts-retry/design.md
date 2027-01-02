# Design

## Context

`RootView` runs competition fetches off the UI thread (`root_view/fetch.rs`) using `SharedPluginManager`, updates `ActivityController` via `start`/`finish`, and populates the league/competition comboboxes once in `RootView::new`. Today:
- `PluginManager::{fetch_standings, fetch_fixtures, fetch_results}` return `Option`/`Vec`, hiding underlying plugin/network errors behind `tracing::warn!`.
- `plugins.rs::toggle_plugin` updates the host and calls `cx.refresh_windows()`, which re-renders but never updates `RootView::league_combobox`, `competition_combobox`, or `league_selector_fallback`.
- There is no manual refresh trigger, no way to clear alert history, and no inline error banner with Retry.

## Decisions

### 1. Real Error Propagation from `PluginManager`
- Change the three fetch methods on `PluginManager`:
  - `fetch_standings(&mut self, plugin_id: &str, competition_id: &str) -> Result<StandingsSnapshot, String>`
  - `fetch_fixtures(&mut self, plugin_id: &str, competition_id: &str) -> Result<Vec<FixtureSnapshot>, String>`
  - `fetch_results(&mut self, plugin_id: &str, competition_id: &str) -> Result<Vec<FixtureSnapshot>, String>`
- In `FulltimePluginManager`, map `PluginHost` errors to concise, user-safe error strings (never exposing secrets or raw panic internals; log full detail with `tracing::warn!`).
- In `root_view/fetch.rs`:
  - Capture all three `Result`s. Keep whatever partial data succeeded (e.g., standings succeeded even if fixtures failed, or vice versa) while collecting any error messages into `fetch_error: Option<String>`.
  - Store `last_fetch_error: Option<String>` on `RootView` (cleared at the start of `refetch_competition` and on clean success).
  - Pass the real error message to `ActivityController::finish(id, Status::Failed(msg), cx)`.
- When `!is_loading` and `last_fetch_error` is `Some(msg)`, render a compact inline error banner at the top of the main content area (on Standings, History, Match, Team) displaying `msg` and a **Retry** button that calls `RootView::refresh_competition(cx)`.

### 2. Manual Refresh & Keyboard Shortcut
- Add `RootView::refresh_competition(&mut self, cx: &mut Context<Self>)` which calls `refetch_competition(cx)` when a plugin + competition are selected and `!self.is_loading`.
- Add a compact Refresh button at the trailing edge of the league/competition selector row (`league_selector.rs`), disabled when `is_loading` or no competition is selected.
- Define a `RefreshCompetition` GPUI action (in `actions.rs`) bound to `cmd-r` on macOS and `ctrl-r` on Linux/Windows, handled on `RootView`'s root element.

### 3. Live Plugin-Toggle Refresh
- Change `plugins.rs` switch click handler to use `cx.listener(|this, checked, window, cx| this.toggle_plugin(&id, *checked, window, cx))` (or invoke `this.refresh_leagues(window, cx)` right after `toggle_plugin`).
- Add `RootView::refresh_leagues(&mut self, window: &mut Window, cx: &mut Context<Self>)`:
  - Re-reads `available_leagues()` from `PluginManagerHandle` and updates `league_combobox` items and `league_selector_fallback`.
  - If `selected_plugin_id` is still in `available_leagues()`: preserve `selected_plugin_id` and `selected_competition_id` (no spurious refetch), simply ensuring combobox items/selection stay synced.
  - If `selected_plugin_id` was removed (plugin disabled): select the first remaining league via `select_league`, or if none remain, clear `selected_plugin_id`, `selected_competition_id`, `competition_data`, `last_fetch_error`, and competition combobox items.
  - If `selected_plugin_id` was `None` and at least one league is now available: auto-select the first league via `select_league`.
  - Extract combobox/league-refresh helpers into a submodule (e.g. `root_view/leagues.rs`) if `root_view.rs` approaches 450 lines so every `.rs` file stays strictly `<= 500` lines.

### 4. Alerts Clear Action
- Add `ActivityController::clear_alerts(&mut self, cx: &mut Context<Self>)`: retains only non-`Failed` entries (`InProgress`, `Complete`), sets `has_unread_alert = false`, and calls `cx.notify()`.
- In `alert_history_panel.rs` / `status_bar.rs`: when alert entries are non-empty, render a header row with a compact **Clear** ghost button that invokes `ActivityController::clear_alerts`.

### 5. Resilient `default_matchday_index`
- Update `competition_data::default_matchday_index(groups)`:
  1. First, if any group contains a `FixtureStatusSnapshot::Live` fixture, return the index of that group.
  2. Otherwise, find the last group where every fixture is terminal (`Finished` or `Cancelled`, non-empty). If there is a subsequent group (`last_done + 1 < groups.len()`) containing a `Scheduled` fixture, return the first such group after `last_done`.
  3. Otherwise, fall back to the first group with any `Scheduled` fixture, else `groups.len().checked_sub(1)`.
- Add unit tests proving a single postponed/scheduled game in matchday 3 does not override an active matchday 18 (live or next scheduled after finished matchdays 4..17).

## Risks / Trade-offs
- Changing `PluginManager` trait signatures touches fake managers in `root_view/tests.rs` and `fulltime-core/src/app/plugin_manager.rs`; update all implementations cleanly.
- Keep `root_view.rs` and every other `.rs` file strictly `<= 500` lines (`make size-check`) by placing league-refresh logic in `root_view/leagues.rs` if needed.
- Zero `.unwrap()` / `.expect()` in production code; never hold `PluginManagerHandle` lock across GPUI state mutations or `ActivityController::update`.
