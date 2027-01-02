# view-shell-layouts Specification

## Purpose

TBD - created by archiving change ui-skeleton. Update Purpose after archive.

## Requirements

### Requirement: App screen state
The system SHALL define an `AppScreen` enum with five variants - Standings, Match, History, Player, Team - and hold the currently active screen in application state, defaulting to Standings.

#### Scenario: Default screen is Standings
- **WHEN** the app window first opens
- **THEN** the active screen is Standings and the Standings layout renders in the content area

### Requirement: Standings view empty-state layout
The system SHALL render a Standings screen layout consisting of a hero band (league name, kicker text, season pill, matchday stepper, club-count chip) above a two-column content area: a standings table shell (rank, club, P/W/D/L/GF/GA/GD/Pts columns, a 5-dot form strip per row, and a zone-legend row) on the left, and a matchday-fixture-rail shell plus top-scorers-list shell on the right - all populated with static placeholder content, no live data.

#### Scenario: Standings layout renders both columns
- **WHEN** the active screen is Standings
- **THEN** the content area shows the hero band, a left column containing the standings table shell, and a right column containing the matchday rail shell and top-scorers shell

### Requirement: Match view empty-state layout
The system SHALL render a Match screen layout consisting of a back button, a score header shell (two team badges, center status pill, score, venue/matchday text), and a three-tab row (Summary, Lineups, Stats) where each tab body is an empty placeholder.

#### Scenario: Match layout renders three tabs
- **WHEN** the active screen is Match
- **THEN** the content area shows a back button, a score header shell, and a tab bar with Summary, Lineups, and Stats tabs, exactly one of which is active at a time

#### Scenario: Switching match tabs changes the visible tab body
- **WHEN** a user selects a different tab within the Match screen
- **THEN** the previously active tab's body is hidden and the newly selected tab's placeholder body is shown

### Requirement: History view empty-state layout
The system SHALL render a History screen layout consisting of a back button, a hero (league name and season), and an accordion list shell of matchdays where each row can be expanded or collapsed.

#### Scenario: History accordion rows toggle
- **WHEN** a user activates a collapsed matchday row in the History screen
- **THEN** that row expands to show its (placeholder) fixture list, and activating it again collapses it

### Requirement: Player view empty-state layout
The system SHALL render a Player screen layout consisting of a back button, a detail hero (avatar, name, meta line), and a three-column stat grid shell.

#### Scenario: Player layout renders hero and stat grid
- **WHEN** the active screen is Player
- **THEN** the content area shows a back button, a detail hero, and a three-column stat grid

### Requirement: Team view empty-state layout
The system SHALL render a Team screen layout consisting of a back button, a detail hero (badge, name, meta line), a three-column stat grid shell, and a form-indicator dots row.

#### Scenario: Team layout renders hero, stat grid, and form dots
- **WHEN** the active screen is Team
- **THEN** the content area shows a back button, a detail hero, a three-column stat grid, and a row of form-indicator dots

### Requirement: Shared shell components
The system SHALL provide reusable shell components - hero banner, card, team badge/avatar, form-indicator dots, status pill, tab bar, back button, stat cell grid, and legend item - used by two or more of the five view layouts, rather than each view reimplementing its own copies.

#### Scenario: Shared component reused across views
- **WHEN** the detail-hero component is rendered on both the Player screen and the Team screen
- **THEN** both usages render through the same shared component implementation

### Requirement: Footer disclaimer text
The system SHALL render a persistent status bar beneath the content area on every screen, with contextual status text on the left — showing the prototype disclaimer ("Prototype data is illustrative, not live sports data.") when viewing placeholder fallback data, loading text while fetching, or live-data attribution when plugin data is loaded — and a right-aligned row of utility buttons (Plugins, Activity, and Alerts).

#### Scenario: Disclaimer present on every screen
- **WHEN** any screen is active in placeholder fallback mode (no live plugin data loaded and no fetch in progress)
- **THEN** the prototype disclaimer text is visible in the status bar's left region

#### Scenario: Live attribution shown when plugin data is loaded
- **WHEN** live plugin standings or matches are loaded
- **THEN** the status bar's left region shows live-data status text rather than the prototype disclaimer

#### Scenario: Utility buttons present on every screen
- **WHEN** any screen is active
- **THEN** the Plugins, Activity, and Alerts buttons are visible in the status bar's right region

### Requirement: No legacy modal tokens ported
The system SHALL NOT include the mockup's unused `modalBackdrop`/`modalCard`/`modalClose` tokens or any modal-based presentation for Player/Team detail views, since the mockup itself uses full-view navigation, not modals, for those screens.

#### Scenario: No modal component exists for detail views
- **WHEN** a user navigates to the Player or Team screen
- **THEN** the screen replaces the content area (full-view navigation) rather than opening as a modal/overlay

### Requirement: Plugin-backed Match, History, and Team views
When a league/competition plugin supplies standings, fixtures, or results, the Standings matchday rail, Standings form column, History screen, Match screen, and Team screen SHALL render the plugin's canonical data instead of static placeholders, while falling back to their empty-state mockup layouts when no plugin data is available.

#### Scenario: Standings club opens Team detail with live stats and form
- **WHEN** standings and results are loaded for a competition and the user activates a club in the Standings table
- **THEN** the app navigates to the Team screen displaying that club's real name, rank, standings statistics, computed recent form dots, and fixtures

#### Scenario: History lists real competition matchdays and opens Match detail
- **WHEN** fixtures or results are loaded for a competition and the user opens the History screen
- **THEN** the accordion displays the competition's real matchday groups, expanding a group lists its matches with real teams and scores/kickoffs, and activating a match navigates to the Match screen for that fixture

#### Scenario: Match screen displays selected plugin fixture
- **WHEN** a fixture is selected (or the Match screen opens with competition matches loaded)
- **THEN** the score header displays that fixture's real home/away teams, status badge, score (or unplayed marker), and group/venue/kickoff metadata, and the Summary tab shows match details while Lineups/Stats note that plugin schema data is not yet available

#### Scenario: Views fall back to empty-state mockup without plugin data
- **WHEN** no plugin is loaded or the selected competition has no fetched standings/matches
- **THEN** Match, History, Team, and the Standings matchday rail render their empty-state placeholder layouts without error

### Requirement: Asynchronous competition data fetch
When a competition is selected at startup or by switching competitions, the system SHALL fetch the competition's standings, fixtures, and results off the UI thread so the window remains interactive while data loads, and SHALL discard results from any fetch superseded by a newer selection.

#### Scenario: Switching competitions keeps the UI responsive and updates on completion
- **WHEN** the user selects a competition backed by a loaded plugin
- **THEN** the UI remains responsive while the fetch executes in the background, and the views update with the fetched standings and matches once the fetch completes

#### Scenario: Rapid competition switch discards stale results
- **WHEN** a user selects competition A and then selects competition B before competition A's background fetch completes
- **THEN** competition A's late-arriving result is discarded and the views display only competition B's data

### Requirement: Interactive Standings matchday stepper
When a competition's matches are loaded, the Standings screen SHALL provide Previous/Next controls to step across matchdays and a Current control to return to the default matchday (preferring a live matchday, else the first unfinished matchday after the last fully finished one).

#### Scenario: Stepping through matchdays updates the fixture rail
- **WHEN** a competition with multiple matchdays is loaded on the Standings screen and the user activates the Previous or Next matchday stepper button
- **THEN** the matchday label and fixture rail update to display the newly selected matchday's fixtures, clamped to the first and last available matchdays

#### Scenario: Returning to the current matchday
- **WHEN** the user has stepped away from the default active matchday and activates the Current control
- **THEN** the fixture rail returns to the default active matchday (preferring a live matchday, else the first unfinished matchday after the last fully finished matchday, or the last matchday if the season is finished)

#### Scenario: Switching competitions resets the matchday selection
- **WHEN** the user selects a different competition after stepping to a non-default matchday
- **THEN** the matchday selection resets to the newly selected competition's default matchday

### Requirement: Loading states during asynchronous competition fetch
While `RootView` is actively fetching competition data (`is_loading` is true) and no data for the selected competition has arrived yet, the Standings, History, Match, and Team screens SHALL render a loading state instead of static placeholder mockup data.

#### Scenario: Views show loading state while fetch is in flight
- **WHEN** a competition fetch is in progress and no competition data has settled yet
- **THEN** Standings, History, Match, and Team render loading indicators/skeletons rather than static mockup rows

### Requirement: Manual competition refresh
When a competition is selected, the system SHALL provide a Refresh control in the league/competition selector bar and a keyboard shortcut (`Cmd+R` on macOS, `Ctrl+R` elsewhere) to re-fetch the active competition's standings, fixtures, and results on demand, disabled while a fetch is already in flight.

#### Scenario: User triggers manual refresh
- **WHEN** a competition is selected and no fetch is in progress and the user activates the Refresh button or shortcut
- **THEN** a new background fetch starts for the selected competition and updates the views when it completes

#### Scenario: Refresh is disabled while loading
- **WHEN** a competition fetch is already in progress
- **THEN** the Refresh button is disabled and activating refresh does not start a duplicate fetch

### Requirement: Inline competition fetch error banner with retry
When a background competition fetch fails (in whole or in part), the system SHALL surface the error message in an inline banner on the active content screen with a Retry action that triggers a fresh fetch, rather than failing silently.

#### Scenario: Failed fetch shows error banner and Retry recovers
- **WHEN** fetching the selected competition's data returns an error
- **THEN** the content area displays the error message with a Retry button, and activating Retry starts a new fetch and clears the banner on success

### Requirement: Derived Team Detail statistics and expandable schedule
When live competition standings and matches are loaded, the Team screen SHALL display derived season statistics for the selected club (points per game, clean sheets, home/away records, streaks, maximum possible points, and clickable biggest win/defeat highlights) and SHALL provide a toggle to expand from the recent fixture window to all of the club's fixtures in the competition.

#### Scenario: Team screen renders derived season statistics from canonical matches
- **WHEN** a competition with standings and finished matches is loaded and the user views a club on the Team screen
- **THEN** the Team screen displays derived PPG, clean sheets, home/away splits, unbeaten streak, max possible points, and clickable biggest win/defeat highlights computed from the loaded matches

#### Scenario: Expanding and collapsing a club's fixture list
- **WHEN** a club has more than five fixtures in the competition and the user activates the Show all toggle on the Team screen
- **THEN** all of that club's competition fixtures are shown (each opening Match detail when activated), and switching teams or competitions resets the toggle to the recent window

### Requirement: Plugin-backed League Stats view
When a competition's standings and completed matches are loaded, the Stats screen SHALL render season-wide derived statistics computed from canonical competition data — including season totals/averages, a last-5 form table, attack/defense/clean-sheet leaderboards (navigating to Team detail on activation), and biggest win / highest-scoring match highlights (navigating to Match detail on activation) — and SHALL show a clean empty state when no completed matches are loaded.

#### Scenario: League Stats view renders derived leaderboards and highlights
- **WHEN** standings and finished matches are loaded for a competition and the user opens the Stats screen
- **THEN** the screen displays season totals, the last-5 form table, attack/defense/clean-sheet leaderboards, and biggest win / highest-scoring match highlights with click-through to Team and Match detail

#### Scenario: League Stats view shows clean empty state without completed matches
- **WHEN** no plugin data or no completed matches are loaded and the user opens the Stats screen
- **THEN** the Stats screen displays an empty-state message without static mockup rows

### Requirement: Standings Top Scorers live unsupported state
When live plugin competition data is loaded on the Standings screen, the Top Scorers panel SHALL indicate that the data plugin does not provide top scorers yet rather than rendering static placeholder player rows.

#### Scenario: Live Standings replaces Top Scorers placeholders
- **WHEN** live plugin standings or matches are loaded on the Standings screen
- **THEN** the Top Scorers panel displays a message noting that the data plugin does not provide top scorers yet instead of static mockup players

### Requirement: Interactive club tables
The Standings table and the Stats last-five form table SHALL be data tables with column headers, sortable and resizable
columns, double-click auto-fit and keyboard row selection. They SHALL default to rank order and SHALL show their rows on
first display without a window resize.

#### Scenario: Rows are visible on launch
- **WHEN** the app opens on the Standings screen
- **THEN** the table's rows are painted without any further input

#### Scenario: Sorting persists across a data refresh
- **WHEN** a user sorts a column and the competition data is reloaded
- **THEN** the new rows are shown in the chosen order with any resized column widths kept

#### Scenario: Opening a club from a table
- **WHEN** a user clicks a club's row, or selects it with the arrow keys and presses Enter
- **THEN** the Team screen shows that club

#### Scenario: Placeholder rows are not navigable
- **WHEN** no standings are loaded and a user clicks a placeholder row
- **THEN** the Standings screen stays open
