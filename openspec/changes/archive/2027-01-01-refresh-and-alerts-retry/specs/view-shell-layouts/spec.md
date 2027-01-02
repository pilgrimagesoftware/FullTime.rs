# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
