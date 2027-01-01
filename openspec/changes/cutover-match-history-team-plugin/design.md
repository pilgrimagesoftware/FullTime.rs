## Context

`fulltime-ui` intentionally has no Cargo dependency on `wasmtime` or `fulltime-plugin-api`; `fulltime-core::app::plugin_manager::FulltimePluginManager` bridges `PluginHost` into `fulltime-ui`'s `PluginManager` trait using UI-owned snapshot types (`StandingsSnapshot`, `StandingsRowSnapshot`). Right now `RootView` caches only `current_standings`, leaving the Match, History, and Team screens (and the Standings matchday rail and form dots) on static mockup data.

`fulltime-plugin-api`'s WIT contract already exposes `fetch-fixtures` and `fetch-results` returning canonical `fixture` records (`id`, `competition-id`, `group`, `kickoff`, `home-team`, `away-team`, `venue`, `status`, `score`), and `Plugins/Bundesliga` populates `group` (e.g. `"21. Spieltag"`), `venue` (stadium), `short_name`, `kickoff`, `status`, and `score`.

## Goals / Non-Goals

**Goals:**
- Cut over Match, History, Team, and the Standings matchday rail & form-dot column to consume real plugin data through `PluginManager`.
- Support direct drill-down navigation: clicking a club in Standings opens Team; clicking a fixture in Standings' matchday rail, History, or Team opens Match.
- Preserve existing empty-state mockup layouts as fallbacks whenever no plugin is loaded or a competition has no fetched data.
- Keep every Rust source file under the 500-line `make size-check` limit with pure, unit-testable data helpers.

**Non-Goals:**
- Cutting over the Player screen or Top Scorers panel (canonical `fulltime-plugin-api` has no `Player` or goal-scorer schema; tracked in `fulltime-plugin-api#10`).
- Removing the `plugin-host` Cargo feature flag (`plugin-host-runtime` task 5.3 — kept separate).
- Background async fetching / spinner state (existing synchronous `refetch_*` pattern in `RootView` is preserved for now).

## Decisions

- **Add `FixtureSnapshot`, `FixtureStatusSnapshot`, and `ScoreSnapshot` to `fulltime-ui::ui::plugin_manager`** and add `team_id: String` / `team_short_name: String` to `StandingsRowSnapshot`. Add `fetch_fixtures(&mut self, plugin_id, competition_id) -> Vec<FixtureSnapshot>` and `fetch_results(&mut self, plugin_id, competition_id) -> Vec<FixtureSnapshot>` to `PluginManager`, implemented in `FulltimePluginManager`.
- **Deduplicate merged fixtures + results by `fixture.id` in a pure UI helper module** (`crates/fulltime-ui/src/ui/views/competition_data.rs`):
  - Per WIT, some plugins return only upcoming/live matches from `fetch-fixtures` and completed matches from `fetch-results`, whereas `Plugins/Bundesliga`'s `fetch_fixtures` returns all matches and `fetch_results` filters for `Finished`. Merging both lists keyed by `fixture.id` (preferring `results` on collision) works for both contracts without duplicate rows.
  - Pure helper functions in `competition_data.rs` (unit-tested with zero GPUI window setup):
    1. `merge_fixtures(fixtures, results) -> Vec<FixtureSnapshot>` (deduplicated, sorted by `kickoff` ascending, tie-broken by `id`).
    2. `team_recent_form(matches, team_id) -> Vec<FormResult>` (up to 5 most recent `Finished` matches with scores for `team_id`, ordered oldest→newest or newest→oldest consistently with the 5-dot strip, returning `Win`/`Draw`/`Loss`).
    3. `group_matchdays(matches) -> Vec<MatchdayGroup>` (groups by `fixture.group`, falling back to `kickoff` date prefix `YYYY-MM-DD`, preserving chronological order).
    4. `pick_default_fixture(matches) -> Option<&FixtureSnapshot>` (first `Live`, else first `Scheduled`, else last `Finished`, else first match).
    5. `matchday_rail_fixtures(matches, limit) -> Vec<&FixtureSnapshot>` (live + upcoming fixtures first, or the latest group's matches if the season is finished, capped at `limit`).
- **View cutover & fallback behavior**:
  - **Standings**: Club cell is clickable (`on_click` → `RootView::open_team`); Form column renders `team_recent_form` when results exist; Matchday rail renders `matchday_rail_fixtures` (clickable → `RootView::open_match`) with mockup fallback when `matches` is empty.
  - **History**: Renders `group_matchdays` in the accordion (hero shows competition name + matchday count; clicking a fixture row opens Match; clicking `"View standings →"` navigates to Standings). Falls back to 6 placeholder matchdays when `matches` is empty.
  - **Match**: Renders `selected_fixture_id` (or `pick_default_fixture`). Score header displays real team names, short-name avatars, `MatchStatus` tag (`Postponed`/`Cancelled` mapped to `Scheduled`/`Secondary` badge with clear label), score (or `"vs"` when unplayed), and `group · venue · kickoff`. `Summary` tab renders structured match metadata (competition, matchday/group, kickoff, venue, status); `Lineups` and `Stats` tabs explicitly state that the plugin schema does not yet provide lineups/match stats. Falls back to mockup when `matches` is empty.
  - **Team**: Renders `selected_team_id` (or first row of `current_standings`). Hero shows `team_name`, `team_short_name` avatar, and `"{competition_name} · #{rank}"`; `StatGrid` shows real `Played`, `Wins`, `Points`, `Goals for`, `Goals against`, `Goal difference`; form dots show `team_recent_form`; below form dots, shows up to 5 recent/upcoming fixtures for that team (clickable → Match). Falls back to `"Sample FC"` mockup when standings are absent.

## Risks / Trade-offs

- [Two sequential plugin fetches on competition change (`fetch_fixtures` + `fetch_results`) hit the upstream API twice for `Plugins/Bundesliga`] -> Acceptable for this cutover since `Plugins/Bundesliga` fetches a single season JSON endpoint quickly; can be cached at the host or plugin layer in a future pass.
- [File size limit (500 lines)] -> Placing pure grouping/form/selection helpers in `views/competition_data.rs` (with unit tests in `competition_data_tests.rs` if needed) keeps `root_view.rs`, `standings.rs`, `match_view.rs`, `history.rs`, and `team.rs` comfortably under 500 lines.

## Open Questions

None.
