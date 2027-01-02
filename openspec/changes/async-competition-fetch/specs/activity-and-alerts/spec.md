# Spec Delta

## ADDED Requirements

### Requirement: In-progress activity lifecycle
The system SHALL allow asynchronous operations to record an `InProgress` activity entry and later transition that entry in place to `Complete` or `Failed` so the status bar activity indicator spins while the operation runs and settles when it finishes.

#### Scenario: Background fetch drives the status bar spinner
- **WHEN** a background competition data fetch starts
- **THEN** an `InProgress` entry is added to the activity log, incrementing the in-progress count shown by the status bar activity button

#### Scenario: Background fetch settles its activity entry on completion
- **WHEN** the background competition data fetch finishes
- **THEN** the corresponding activity entry transitions in place to `Complete` (or `Failed` with a message), decrementing the in-progress count
