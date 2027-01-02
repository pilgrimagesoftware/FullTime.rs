# Spec Delta

## MODIFIED Requirements

### Requirement: Screen navigation control
The header SHALL provide a control for switching between the five primary app views (`Standings`, `Match`, `History`, `Team`, and `Stats`). Selecting a screen SHALL update the app's active-screen state and cause the content area to render that screen's view.

#### Scenario: Switching screens updates content area
- **WHEN** a user selects a different screen via the header's navigation control
- **THEN** the active-screen state changes to the selected screen and the content area re-renders to show that screen's layout
