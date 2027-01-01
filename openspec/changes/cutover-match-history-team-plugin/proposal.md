# Proposal: Cut Over Match, History, and Team Views to Plugin Data

## Why

Currently only the Standings table consumes live canonical data from the active plugin; the Match, History, and Team screens (plus the Standings matchday rail and form-dot strips) remain static mockup placeholders. Cutting these views over to `PluginManager`'s canonical fixture, result, and standings snapshots completes the league-data plugin cutover for every screen supported by `fulltime-plugin-api` (leaving only Player, which has no canonical `Player` schema type).

## What Changes

- Extend `fulltime-ui`'s `PluginManager` trait and `fulltime-core`'s `FulltimePluginManager` with `fetch_fixtures` and `fetch_results` returning UI-owned `FixtureSnapshot` / `FixtureStatusSnapshot` / `ScoreSnapshot` types, and add `team_id` / `team_short_name` to `StandingsRowSnapshot` (preserving the strict dependency boundary: `fulltime-ui` never depends on `wasmtime` or `fulltime-plugin-api`).
- Cache the selected competition's fetched fixtures and results alongside standings in `RootView`, deduplicated by `fixture.id`, with `selected_team_id` and `selected_fixture_id` navigation state (`open_team`, `open_match`).
- Wire **Standings** club cells to open the **Team** screen, derive real last-5 W/D/L form dots from completed results, and populate the **Matchday** rail from live/upcoming fixtures (clickable to open the **Match** screen).
- Cut over **History** to render real competition matchdays/groups from fetched fixtures & results (expandable accordion rows whose matches open the **Match** screen), falling back to the mockup only when no plugin data is loaded.
- Cut over **Match** to render the selected fixture (defaulting to first live, then first upcoming, then most recent finished match) with real teams, score, status pill, group/venue/kickoff metadata, and real summary metadata (explicitly noting schema-unsupported Lineups/Stats tabs), falling back to the mockup when no plugin data is loaded.
- Cut over **Team** to render the selected club (defaulting to #1 in standings) with real rank/competition meta, 6-cell `StatGrid`, computed last-5 form dots, and recent/upcoming fixtures (clickable to open **Match**), falling back to the mockup when no plugin data is loaded.

## Capabilities

### New Capabilities

(None)

### Modified Capabilities

- `view-shell-layouts`: Add plugin-backed rendering and cross-view navigation for Match, History, Team, and the Standings matchday rail/form strip while retaining empty-state mockup fallbacks when no plugin data is available.

## Impact

- `Apps/rust`: `crates/fulltime-ui/src/ui/plugin_manager.rs`, `crates/fulltime-core/src/app/plugin_manager.rs`, `crates/fulltime-ui/src/ui/views/{root_view,standings,match_view,history,team}.rs` (plus a small pure helper module for fixture grouping & team form derivation to keep all files under the 500-line gate).
- Unblocks `plugin-host-runtime` task 5.3 as a subsequent follow-up.
