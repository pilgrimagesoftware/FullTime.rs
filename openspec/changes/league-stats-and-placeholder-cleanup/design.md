# Design

## Context

`competition_stats::compute_league_stats` (added in PR #97) already computes all season-wide derived statistics (`completed_matches`, `total_goals`, `goals_per_match`, `form_table`, `top_attack`, `best_defense`, `clean_sheet_leaders`, `biggest_wins`, `highest_scoring`) from `CompetitionData`. Per resolved product decisions Q1(a) and Q2(a):
- `Stats` joins the header's 5-item primary navigation (`Standings | Match | History | Team | Stats`), replacing `Player` until `fulltime-plugin-api` supports player profiles.
- Live-mode `Top Scorers` on Standings shows a clear "not provided by this plugin yet" message instead of static placeholder rows.

## Decisions

### 1. Header Navigation (`app_state.rs` & `root_view.rs`)
- Add `AppScreen::Stats` with localized label `t!("screen.stats")`.
- Set `AppScreen::PRIMARY_NAV: [AppScreen; 5] = [Standings, Match, History, Team, Stats]`.
- Keep `AppScreen::Player` and `player.rs` in the crate (not in `PRIMARY_NAV`) so future player-schema work can re-enable it cleanly without breaking public module structure.
- Include `AppScreen::Stats` alongside `Standings | Match | History | Team` for both `render_loading_screen` (when loading with no data) and `render_fetch_error_banner` (when a fetch fails).

### 2. League Stats Screen (`crates/fulltime-ui/src/ui/views/stats.rs`)
- Layout matches the existing `Standings` / `Team` visual grammar (`ColorTokens`, `render_hero`, `render_stat_grid`, `render_form_dots`, rounded `surface` cards with `border`):
  1. **Hero Band**: Competition name eyebrow (or empty-state eyebrow when no data), `"Stats"` title, and a 3-cell summary grid (`Completed matches`, `Total goals`, `Goals / match` formatted `"{:.2}"`).
  2. **Empty State**: If `compute_league_stats(data)` is `None` or `completed_matches == 0`, display a clean localized empty-state card (no fake mockup rows).
  3. **Last-5 Form Table**: Full-width card listing clubs in `stats.form_table` order: rank, clickable club name (`this.open_team(team_id, cx)`), 5-dot form strip (`render_form_dots`), last-5 GD, and last-5 points.
  4. **Leaderboards Row (3 columns)**:
     - **Top Attack** (`stats.top_attack`, goals for)
     - **Best Defense** (`stats.best_defense`, goals against)
     - **Clean Sheets** (`stats.clean_sheet_leaders`, filtered to `value > 0` in `competition_stats.rs` so 0-clean-sheet clubs are omitted; show concise empty label when none yet)
     - Each leaderboard row is clickable to navigate to `this.open_team(team_id, cx)`.
  5. **Match Highlights Row (2 columns)**:
     - **Biggest Wins** (`stats.biggest_wins`)
     - **Highest-Scoring** (`stats.highest_scoring`)
     - Each highlight row shows matchup + score and is clickable to navigate to `this.open_match(fixture_id, cx)`.

### 3. Standings `Top Scorers` Live Empty State (`standings.rs`)
- Pass `has_live_data: bool` (`data.standings.is_some() || !data.matches.is_empty()`) into `render_top_scorers`.
- When `has_live_data` is `true`, render the `Top Scorers` card header + a single secondary/tertiary message `t!("standings.top_scorers_unsupported")` ("The data plugin does not provide top scorers yet."), matching `match_view.rs`'s Lineups/Stats unsupported copy.
- When `has_live_data` is `false`, preserve the existing placeholder mockup rows for placeholder fallback mode.

## Risks / Trade-offs
- Keep every `.rs` file strictly `<= 500` lines (`make size-check`); `stats.rs` should stay well under 350 lines by reusing shared components (`render_hero`, `render_stat_grid`, `render_form_dots`) and helper functions for leaderboard/highlight cards.
- Zero `.unwrap()`/`.expect()` in production UI code; every new `pub` item has a doc comment.
