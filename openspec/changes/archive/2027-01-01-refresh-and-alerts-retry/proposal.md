# Proposal

## Why

Three friction points remain in the live plugin-backed UI:
1. **No manual refresh:** Once a competition loads, users have no button or shortcut (`Cmd+R` / `Ctrl+R`) to re-fetch live scores or standings without switching away and back.
2. **Plugin toggles require a restart:** Enabling or disabling a plugin on the Plugins screen updates the host registry, but `RootView`'s league/competition comboboxes are only populated at startup, so toggled plugins do not appear or disappear in the selector until relaunch.
3. **Silent fetch failures and read-only alerts:** `PluginManager` swallows plugin fetch errors into `None`/`Vec::new()`, so failed fetches show a generic message in Alerts with no way to clear alerts or retry, and the main content area silently falls back to static mockup placeholders without telling the user what failed.

In addition, PR #94's `default_matchday_index` picks the first matchday containing any scheduled match, so a single postponed/rescheduled early-season fixture can override a live or current later matchday.

## What Changes

- Propagate structured error messages (`Result<..., String>`) from `PluginManager::fetch_standings`, `fetch_fixtures`, and `fetch_results` through `RootView`'s async fetch into `ActivityController` and a `last_fetch_error` banner with a **Retry** action.
- Add a manual **Refresh** button to the league/competition selector row (disabled while loading or when no competition is selected) and a `RefreshCompetition` shortcut (`cmd-r` on macOS, `ctrl-r` elsewhere).
- Refresh the header league and competition selectors immediately whenever a plugin is enabled or disabled on the Plugins screen, keeping the current selection when still valid or auto-selecting/clearing cleanly otherwise.
- Add a **Clear** action to `ActivityController` and the Alerts popover so users can dismiss alert history without restarting, plus a **Retry** action when a competition is selected.
- Improve `default_matchday_index` to prefer any matchday with a `Live` fixture, else the first unfinished matchday after the last fully finished matchday (so a single rescheduled early-season game does not hijack the default matchday).

## Capabilities

### New Capabilities

*(none)*

### Modified Capabilities

- `view-shell-layouts`: Adds manual competition refresh (button + keyboard shortcut), an inline retryable error banner when a competition fetch fails, and resilient default matchday selection when earlier matchdays contain postponed/rescheduled games.
- `activity-and-alerts`: Adds clearing alert history (`Failed` entries) from the Alerts panel and surfacing real fetch failure messages.
- `plugin-management-ui`: Toggling a plugin's enabled state immediately refreshes the app's league and competition selectors without requiring a restart.

## Impact

- `crates/fulltime-ui/src/ui/plugin_manager.rs` & `crates/fulltime-core/src/app/plugin_manager.rs`: Return `Result<..., String>` from `fetch_standings`, `fetch_fixtures`, and `fetch_results` instead of swallowing errors.
- `crates/fulltime-ui/src/ui/activity.rs` & `crates/fulltime-ui/src/ui/views/components/alert_history_panel.rs` & `status_bar.rs`: Add `clear_alerts` on `ActivityController` and a Clear button in the Alerts popover.
- `crates/fulltime-ui/src/ui/actions.rs`, `crates/fulltime-ui/src/ui/views/components/league_selector.rs`, `crates/fulltime-ui/src/ui/views/plugins.rs`, `crates/fulltime-ui/src/ui/views/root_view.rs`, `root_view/fetch.rs`, `root_view/tests.rs`: Wire manual refresh + shortcut, live `refresh_leagues` on plugin toggle, and inline fetch error banner with Retry.
- `crates/fulltime-ui/src/ui/views/competition_data.rs`: Refine `default_matchday_index` + unit test for rescheduled early-season match.
- `crates/fulltime-ui/i18n/en.yaml`: Add localized strings for Refresh, Retry, Clear alerts, and fetch error banner.
