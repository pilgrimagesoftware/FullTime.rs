# Proposal

## Why

The Team Detail screen currently displays only six basic standings numbers (played, wins, points, goals for/against, goal difference), five form dots, and five fixtures, even though `CompetitionData` already holds every match in the season. Users cannot see a club's home/away split, points per game, clean sheets, streaks, biggest win/defeat, or full season schedule — and the upcoming League Stats screen needs a pure, canonical-schema stats computation engine decoupled from the legacy OpenLigaDB client.

## What Changes

- Add a pure, unit-tested competition statistics engine (`crates/fulltime-ui/src/ui/views/competition_stats.rs`) computing both per-team (`TeamStats`) and league-wide (`LeagueStats`) derived metrics directly from canonical `CompetitionData` (zero network calls, zero plugin-API changes).
- Enhance the Team Detail screen (`crates/fulltime-ui/src/ui/views/team.rs`) with a derived **Season Statistics** section (PPG, clean sheets, home/away splits, unbeaten/win streaks, max possible points, and clickable biggest win/defeat highlights) when live competition data is loaded.
- Add a **"Show all / Show recent"** toggle on the Team Detail fixtures list so users can expand beyond the 5-match window to browse and open any fixture in the club's season.

## Capabilities

### New Capabilities

*(none)*

### Modified Capabilities

- `view-shell-layouts`: Team screen displays derived per-team statistics (home/away splits, PPG, clean sheets, streaks, max possible points, clickable biggest win/defeat) and supports toggling between recent and all season fixtures when plugin data is loaded.

## Impact

- `crates/fulltime-ui/src/ui/views/competition_stats.rs` (new, declared in `crates/fulltime-ui/src/lib.rs`): Pure `TeamStats`, `SplitRecord`, `MatchHighlight`, `LeagueStats`, `FormTableRow`, `TeamMetric`, `compute_team_stats`, `compute_league_stats`, and comprehensive unit tests.
- `crates/fulltime-ui/src/ui/views/competition_data.rs`: Add `all_team_fixtures` helper (or generalize `team_fixtures`) so Team Detail can show all fixtures for a club in chronological order.
- `crates/fulltime-ui/src/ui/views/team.rs` & `crates/fulltime-ui/src/ui/views/root_view.rs` & `root_view/{fetch,tests}.rs`: Wire derived Team Statistics section and `team_show_all_fixtures` toggle (reset on team/competition change) + GPUI tests.
- `crates/fulltime-ui/i18n/en.yaml`: Add localized labels for the Team Statistics section and fixtures toggle.
