# Design

## Context

`CompetitionData` already holds the selected competition's `StandingsSnapshot` and merged `Vec<FixtureSnapshot>` (scheduled, live, finished, postponed, cancelled). All season-level and team-level derived statistics can be computed deterministically in memory without extra plugin calls or schema changes.

## Decisions

### 1. Pure Stats Engine (`crates/fulltime-ui/src/ui/views/competition_stats.rs`)
- Declare `pub mod competition_stats;` under `ui::views` in `crates/fulltime-ui/src/lib.rs` (split unit tests into `competition_stats/tests.rs` or keep under 500 lines to satisfy `make size-check`).
- Types (all `Debug, Clone, PartialEq`, zero `.unwrap()`/`.expect()`):
  - `SplitRecord { played, won, drawn, lost, goals_for, goals_against, points }` (all `u16`).
  - `MatchHighlight { fixture_id, label, score_line, margin, total_goals }` (capturing home/away names, score, and fixture ID so UI rows can navigate straight to Match detail via `open_match`).
  - `TeamStats`:
    - `points_per_game: f64` (`0.0` when `played == 0`)
    - `clean_sheets: u16`, `failed_to_score: u16`
    - `home: SplitRecord`, `away: SplitRecord`
    - `current_unbeaten_streak: u16`, `longest_win_streak: u16`, `longest_unbeaten_streak: u16`
    - `biggest_win: Option<MatchHighlight>`, `biggest_loss: Option<MatchHighlight>`
    - `remaining_matches: u16`, `max_possible_points: u16`
  - `FormTableRow { team_id, team_name, team_short_name, form: Vec<FormResult>, points: u16, goals_for: u16, goals_against: u16 }`.
  - `TeamMetric { team_id, team_name, team_short_name, value: u16 }`.
  - `LeagueStats`:
    - `completed_matches: usize`, `total_goals: u32`, `goals_per_match: f64`
    - `form_table: Vec<FormTableRow>` (last 5 finished matches per club, sorted by points desc, GD desc, GF desc, name asc)
    - `top_attack: Vec<TeamMetric>` (top 5 by `goals_for` desc)
    - `best_defense: Vec<TeamMetric>` (top 5 by `goals_against` asc among clubs with `played > 0`)
    - `clean_sheet_leaders: Vec<TeamMetric>` (top 5 by `clean_sheets` desc)
    - `biggest_wins: Vec<MatchHighlight>` (top 5 by goal margin desc, total goals desc)
    - `highest_scoring: Vec<MatchHighlight>` (top 5 by total goals desc, margin desc)
- Only count fixtures with `status == FixtureStatusSnapshot::Finished` and `score.is_some()` for completed-match stats; count `Scheduled | Live | Postponed` for `remaining_matches`.

### 2. Team Detail Statistics UI (`crates/fulltime-ui/src/ui/views/team.rs`)
- When live standings are present for the selected club, compute `TeamStats` via `compute_team_stats(data, &row.team_id)` and render:
  1. **Derived Stats grid** (reusing `render_stat_grid`): PPG (`"{:.2}"`), Clean Sheets, Home Record (`"{w}-{d}-{l} ({gf}:{ga})"`), Away Record (`"{w}-{d}-{l} ({gf}:{ga})"`), Longest Unbeaten Streak, Max Possible Points.
  2. **Notable Results** (when `biggest_win` or `biggest_loss` exists): compact cards displaying the fixture matchup & score, clickable via `this.open_match(fixture_id, cx)`.
- Placeholder fallback mode (no plugin data) remains unchanged so empty-state tests/specs keep passing.

### 3. Expandable Team Fixtures List
- Store `team_show_all_fixtures: bool` on `RootView` (defaults to `false`; reset to `false` inside `open_team` and `refetch_competition`).
- Add `RootView::toggle_team_all_fixtures(&mut self, cx: &mut Context<Self>)`.
- When a club has more than `TEAM_FIXTURE_LIMIT` (5) fixtures, show a compact ghost toggle button in the Fixtures section header ("Show all (N)" / "Show recent") switching between the 5-match window around "now" and all chronological fixtures for that club.

## Risks / Trade-offs
- Keep every `.rs` file strictly `<= 500` lines (`make size-check`); put stats engine tests in a submodule (`competition_stats/tests.rs` or `competition_stats_tests.rs`) if `competition_stats.rs` exceeds ~350 lines.
- All `LeagueStats` items are `pub` in library crate `fulltime-ui` and exercised by unit tests, avoiding any `dead_code` warnings before the League Stats UI view lands.
