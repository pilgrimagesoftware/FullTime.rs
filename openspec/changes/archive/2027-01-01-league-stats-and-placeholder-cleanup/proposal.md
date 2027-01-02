# Proposal

## Why

With the pure `competition_stats` engine now in place, users still have no League Stats screen to view season-wide form, attack/defense/clean-sheet leaders, or biggest wins/highest-scoring matches. Meanwhile, the header navigation still exposes a placeholder `Player` screen ("Player Placeholder / Sample FC") and the Standings screen still renders static mockup `Top Scorers` rows even when live plugin data is active.

## What Changes

- Add `AppScreen::Stats` and replace `Player` with `Stats` in `AppScreen::PRIMARY_NAV` (`Standings | Match | History | Team | Stats`) until the plugin schema supports player profiles.
- Add a League Stats screen (`crates/fulltime-ui/src/ui/views/stats.rs`) powered by `competition_stats::compute_league_stats`: hero summary (completed matches, total goals, goals/match), last-5 Form Table, Top Attack / Best Defense / Clean Sheet leaderboards (clickable to Team detail), and Biggest Wins / Highest-Scoring Match highlights (clickable to Match detail), with loading-state and error-banner support.
- Update the Standings `Top Scorers` panel to display a clear "Not provided by this plugin yet" message when live competition data is active (matching Match Lineups/Stats), reserving mockup rows for placeholder fallback mode only.
- Filter `clean_sheet_leaders` in `competition_stats.rs` to exclude zero-clean-sheet clubs preseason.

## Capabilities

### New Capabilities

*(none)*

### Modified Capabilities

- `app-header-nav`: Primary screen navigation lists `Standings`, `Match`, `History`, `Team`, and `Stats` (hiding `Player` from primary nav until player schema support exists).
- `view-shell-layouts`: Adds the plugin-backed League Stats view and replaces live-mode `Top Scorers` mockup rows with an explicit unsupported-by-plugin state.

## Impact

- `crates/fulltime-ui/src/ui/app_state.rs`: Add `AppScreen::Stats`, update `PRIMARY_NAV` to `[Standings, Match, History, Team, Stats]`.
- `crates/fulltime-ui/src/ui/views/stats.rs` (new, declared in `crates/fulltime-ui/src/lib.rs`): Render League Stats screen from `LeagueStats` with clickable club/match drill-down and empty-state handling.
- `crates/fulltime-ui/src/ui/views/competition_stats.rs` & `competition_stats/tests.rs`: Filter `clean_sheet_leaders` to `value > 0` + unit test.
- `crates/fulltime-ui/src/ui/views/standings.rs`: Show `standings.top_scorers_unsupported` in live mode instead of static placeholder rows.
- `crates/fulltime-ui/src/ui/views/root_view.rs` & `root_view/tests.rs`: Route `AppScreen::Stats` (including loading state and fetch error banner) + GPUI tests.
- `crates/fulltime-ui/i18n/en.yaml`: Add localized strings for `screen.stats`, `stats.*`, and `standings.top_scorers_unsupported`.
