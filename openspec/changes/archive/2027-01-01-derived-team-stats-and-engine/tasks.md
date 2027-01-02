# Tasks

## 1. Pure competition statistics engine

- [x] 1.1 Create `crates/fulltime-ui/src/ui/views/competition_stats.rs` (declared in `crates/fulltime-ui/src/lib.rs`) implementing `SplitRecord`, `MatchHighlight`, `TeamStats`, `FormTableRow`, `TeamMetric`, `LeagueStats`, `compute_team_stats`, and `compute_league_stats` with doc comments and zero `.unwrap()`/`.expect()`.
- [x] 1.2 Add comprehensive unit tests (in `competition_stats.rs` or `competition_stats/tests.rs` to stay <= 500 lines) covering empty data, zero-played clubs, home/away splits, PPG, clean sheets, failed-to-score, current/longest win & unbeaten streaks, biggest win/loss tie-breaking, remaining matches / max possible points, form table ordering, attack/defense/clean-sheet leaders, and highest-scoring matches.

## 2. Team Detail derived stats & expandable fixtures

- [x] 2.1 Add `all_team_fixtures` in `crates/fulltime-ui/src/ui/views/competition_data.rs` (returning all chronological fixtures involving `team_id`) + unit test.
- [x] 2.2 Add `team_show_all_fixtures: bool` and `toggle_team_all_fixtures` to `RootView` (`root_view.rs`, reset in `open_team` and `refetch_competition`), and update `crates/fulltime-ui/src/ui/views/team.rs` + `crates/fulltime-ui/i18n/en.yaml` to render the derived Team Statistics grid, clickable Biggest Win / Biggest Defeat highlights, and the "Show all / Show recent" fixtures toggle.
- [x] 2.3 Add GPUI tests in `crates/fulltime-ui/src/ui/views/root_view/tests.rs` verifying `toggle_team_all_fixtures` toggles and resets cleanly on team switch and competition switch.

## 3. Verification

- [x] 3.1 Run `make all` (`fmt-check`, `size-check`, `declared-check`, `pins-check`, `lint`, `test`, `build`) and `openspec validate derived-team-stats-and-engine --strict`; confirm zero warnings and every `.rs` file <= 500 lines.
