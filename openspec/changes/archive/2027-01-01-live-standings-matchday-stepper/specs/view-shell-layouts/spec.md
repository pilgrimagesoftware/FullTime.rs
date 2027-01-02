# Spec Delta

## ADDED Requirements

### Requirement: Interactive Standings matchday stepper
When a competition's matches are loaded, the Standings screen SHALL provide interactive Previous and Next controls to step across the competition's matchdays in the fixture rail, displaying the selected matchday's label and fixtures, and SHALL provide a control to jump back to the default active matchday whenever another matchday is selected.

#### Scenario: Stepping through matchdays updates the fixture rail
- **WHEN** a competition with multiple matchdays is loaded on the Standings screen and the user activates the Previous or Next matchday stepper button
- **THEN** the matchday label and fixture rail update to display the newly selected matchday's fixtures, clamped to the first and last available matchdays

#### Scenario: Returning to the current matchday
- **WHEN** the user has stepped away from the default active matchday and activates the Current control
- **THEN** the fixture rail returns to the default active matchday (first matchday with a live or scheduled match, or the last matchday if the season is finished)

#### Scenario: Switching competitions resets the matchday selection
- **WHEN** the user selects a different competition after stepping to a non-default matchday
- **THEN** the matchday selection resets to the newly selected competition's default matchday

### Requirement: Loading states during asynchronous competition fetch
While `RootView` is actively fetching competition data (`is_loading` is true) and no data for the selected competition has arrived yet, the Standings, History, Match, and Team screens SHALL render a loading state instead of static placeholder mockup data.

#### Scenario: Views show loading state while fetch is in flight
- **WHEN** a competition fetch is in progress and no competition data has settled yet
- **THEN** Standings, History, Match, and Team render loading indicators/skeletons rather than static mockup rows

## MODIFIED Requirements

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
