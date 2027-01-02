# Proposal

## Why

The Standings screen currently renders a static matchday rail locked to upcoming/latest fixtures with no way to step backward or forward across the season's matchdays, even though the full matchday list is already loaded in `CompetitionData`. In addition, while a background competition fetch is in flight (`RootView::is_loading()`), Standings, History, Match, and Team views flash static placeholder mockup content ("Sample FC", "2025/26") until data arrives, and the status bar continues to display "Prototype data is illustrative, not live sports data." even after real plugin data is loaded.

## What Changes

- Add pure matchday-stepping helpers in `competition_data.rs` to compute the default active matchday index and slice fixtures for any selected matchday.
- Wire an interactive Matchday Stepper (previous / matchday label / next, plus a "Current" reset control when stepped away from the default matchday) in `RootView` and the Standings view so users can browse any matchday in the season directly from Standings.
- Render clean loading states on Standings, History, Match, and Team views while `RootView::is_loading()` is true instead of flashing static mockup data.
- Replace the static prototype disclaimer in the status bar with live-data status text (showing the loaded competition/plugin or loading state) when plugin data is active, keeping the prototype disclaimer only when viewing placeholder data.

## Capabilities

### New Capabilities

*(none)*

### Modified Capabilities

- `view-shell-layouts`: Standings gains an interactive matchday stepper across loaded matchdays; Standings, History, Match, and Team render loading states while competition data is being fetched; the status bar adapts its footer text when live plugin data is displayed.

## Impact

- `crates/fulltime-ui/src/ui/views/competition_data.rs`: Add `default_matchday_index` and `matchday_for_index` (or equivalent) helpers + unit tests.
- `crates/fulltime-ui/src/ui/views/root_view.rs`, `root_view/fetch.rs`, `root_view/tests.rs`: Track `selected_matchday_index: Option<usize>` (reset on competition switch), add `step_matchday` / `reset_matchday`, pass `is_loading` and matchday state to views, and add unit tests.
- `crates/fulltime-ui/src/ui/views/standings.rs`: Wire interactive prev/next/current stepper controls and loading skeleton.
- `crates/fulltime-ui/src/ui/views/{history,match_view,team}.rs`: Render loading states when `is_loading` is true.
- `crates/fulltime-ui/src/ui/views/status_bar.rs`: Adapt left-side footer text when live plugin data is loaded or loading.
- `crates/fulltime-ui/i18n/en.yaml`: Add localized strings for stepper tooltips/labels, loading copy, and live status-bar label.
