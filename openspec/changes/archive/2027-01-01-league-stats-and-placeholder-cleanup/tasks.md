# Tasks

## 1. Navigation & stats engine polish

- [x] 1.1 Add `AppScreen::Stats` in `crates/fulltime-ui/src/ui/app_state.rs` and update `AppScreen::PRIMARY_NAV` to `[Standings, Match, History, Team, Stats]` (replacing `Player` in primary nav).
- [x] 1.2 Filter `clean_sheet_leaders` in `crates/fulltime-ui/src/ui/views/competition_stats.rs` to exclude zero-clean-sheet clubs (`value > 0`) and add/update a unit test in `competition_stats/tests.rs`.

## 2. League Stats screen & Standings live Top Scorers state

- [x] 2.1 Create `crates/fulltime-ui/src/ui/views/stats.rs` (declared in `crates/fulltime-ui/src/lib.rs`) rendering the League Stats screen from `compute_league_stats`: hero summary, Last-5 Form Table, Top Attack / Best Defense / Clean Sheets leaderboards (clickable to Team detail), Biggest Wins / Highest-Scoring highlights (clickable to Match detail), and a clean empty state when no completed matches exist.
- [x] 2.2 Wire `AppScreen::Stats` into `crates/fulltime-ui/src/ui/views/root_view.rs` (including loading-state and fetch-error-banner handling) and update `crates/fulltime-ui/src/ui/views/standings.rs` so `Top Scorers` shows `standings.top_scorers_unsupported` when live plugin data is active (keeping placeholder rows only when no live data is loaded).
- [x] 2.3 Add localized strings in `crates/fulltime-ui/i18n/en.yaml` for `screen.stats`, `stats.*`, and `standings.top_scorers_unsupported`.
- [x] 2.4 Add GPUI tests in `crates/fulltime-ui/src/ui/views/root_view/tests.rs` verifying `PRIMARY_NAV` includes `Stats` and omits `Player`, and switching to `AppScreen::Stats` works cleanly.

## 3. Verification

- [x] 3.1 Run `make all` (`fmt-check`, `size-check`, `declared-check`, `pins-check`, `lint`, `test`, `build`) and `openspec validate league-stats-and-placeholder-cleanup --strict`; confirm zero warnings and every `.rs` file <= 500 lines.
