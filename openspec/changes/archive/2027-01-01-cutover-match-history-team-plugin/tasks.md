# Tasks

## 1. PluginManager Boundary & Core Bridge

- [x] 1.1 Add `team_id` and `team_short_name` to `StandingsRowSnapshot`, add `FixtureStatusSnapshot`, `ScoreSnapshot`, and `FixtureSnapshot` types, and add `fetch_fixtures` / `fetch_results` methods to `PluginManager` in `crates/fulltime-ui/src/ui/plugin_manager.rs`.
- [x] 1.2 Implement `fetch_fixtures` and `fetch_results` (and populate `team_id`/`team_short_name` in `fetch_standings`) in `crates/fulltime-core/src/app/plugin_manager.rs`.

## 2. Pure Competition Data Helpers & Tests

- [x] 2.1 Add `crates/fulltime-ui/src/ui/views/competition_data.rs` (declared in `views/mod.rs` or `lib.rs`) providing `merge_fixtures`, `team_recent_form`, `group_matchdays`, `pick_default_fixture`, and `matchday_rail_fixtures` plus comprehensive unit tests.

## 3. RootView & Screen Cutovers

- [x] 3.1 Update `RootView` (`crates/fulltime-ui/src/ui/views/root_view.rs`) to cache merged competition matches alongside standings, track `selected_team_id` and `selected_fixture_id`, expose `open_team` / `open_match`, and pass the data into Standings, Match, History, and Team renderers.
- [x] 3.2 Update `standings.rs`: make club cells clickable (`open_team`), populate real form dots via `team_recent_form`, and populate the Matchday rail from `matchday_rail_fixtures` (clickable via `open_match`, mockup fallback when empty).
- [x] 3.3 Update `history.rs`: render real matchday accordion groups from `group_matchdays` (clickable fixture rows → `open_match`, `"View standings →"` → `Standings`), falling back to placeholder rows when no matches are loaded.
- [x] 3.4 Update `match_view.rs`: render the selected (or default) `FixtureSnapshot` in the score header and real match metadata in `Summary` (clear schema-gap notes in `Lineups`/`Stats`), falling back to placeholder content when no matches are loaded.
- [x] 3.5 Update `team.rs`: render the selected (or #1) `StandingsRowSnapshot` in the detail hero and `StatGrid`, computed form dots via `team_recent_form`, and the team's recent/upcoming fixtures (clickable → `open_match`), falling back to `"Sample FC"` mockup when standings are absent.

## 4. Verification

- [x] 4.1 Verify every touched `.rs` file stays under 500 lines (`make size-check`) and all modules are declared (`make declared-check`).
- [x] 4.2 Run `make all` (`fmt-check`, `size-check`, `declared-check`, `pins-check`, `lint`, `test`, `build`) and confirm all gates pass with zero warnings.
