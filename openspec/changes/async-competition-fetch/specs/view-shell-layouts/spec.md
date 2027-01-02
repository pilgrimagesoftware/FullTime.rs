# Spec Delta

## ADDED Requirements

### Requirement: Asynchronous competition data fetch
When a competition is selected at startup or by switching competitions, the system SHALL fetch the competition's standings, fixtures, and results off the UI thread so the window remains interactive while data loads, and SHALL discard results from any fetch superseded by a newer selection.

#### Scenario: Switching competitions keeps the UI responsive and updates on completion
- **WHEN** the user selects a competition backed by a loaded plugin
- **THEN** the UI remains responsive while the fetch executes in the background, and the views update with the fetched standings and matches once the fetch completes

#### Scenario: Rapid competition switch discards stale results
- **WHEN** a user selects competition A and then selects competition B before competition A's background fetch completes
- **THEN** competition A's late-arriving result is discarded and the views display only competition B's data
