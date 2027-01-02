# activity-and-alerts Specification

## Purpose

TBD - created by archiving change add-activity-and-alerts-status-bar. Update Purpose after archive.

## Requirements

### Requirement: Activity Log
The system SHALL maintain an in-memory, session-only log of activity entries, each with a
label, a status (`InProgress`, `Complete`, or `Failed` with a message), and a timestamp,
capped at a fixed size with oldest entries evicted first.

#### Scenario: Recording a completed activity
- **WHEN** an operation (e.g. a plugin load) completes successfully
- **THEN** an activity entry with status `Complete` is appended to the log

#### Scenario: Recording a failed activity
- **WHEN** an operation fails
- **THEN** an activity entry with status `Failed` and the failure's message is appended to the
  log

#### Scenario: Log eviction at capacity
- **WHEN** the log is at its capacity and a new entry is recorded
- **THEN** the oldest entry is evicted so the log does not exceed capacity

### Requirement: Status Bar Activity Button
The status bar SHALL show an activity button reflecting the count of currently in-progress
entries, opening an anchored popover listing the activity log (most recent first) when clicked.

#### Scenario: No in-progress activity
- **WHEN** no activity entry has status `InProgress`
- **THEN** the activity button renders in its idle state

#### Scenario: Opening the activity panel
- **WHEN** a user clicks the activity button
- **THEN** a popover anchored to the button opens, listing activity log entries newest first

### Requirement: Status Bar Alerts Button
The status bar SHALL show an alerts button with an unread indicator, opening an anchored popover
listing only `Failed` activity entries (the alert history) when clicked.

#### Scenario: Unread alert indicator
- **WHEN** a `Failed` activity entry has been recorded since the alerts panel was last opened
- **THEN** the alerts button shows an unread indicator

#### Scenario: Opening the alerts panel clears the unread indicator
- **WHEN** a user opens the alerts panel
- **THEN** the unread indicator is cleared, even if no entries have been read individually

#### Scenario: Alerts panel shows only failures
- **WHEN** the activity log contains both `Complete` and `Failed` entries
- **THEN** the alerts panel lists only the `Failed` entries

### Requirement: In-progress activity lifecycle
The system SHALL allow asynchronous operations to record an `InProgress` activity entry and later transition that entry in place to `Complete` or `Failed` so the status bar activity indicator spins while the operation runs and settles when it finishes.

#### Scenario: Background fetch drives the status bar spinner
- **WHEN** a background competition data fetch starts
- **THEN** an `InProgress` entry is added to the activity log, incrementing the in-progress count shown by the status bar activity button

#### Scenario: Background fetch settles its activity entry on completion
- **WHEN** the background competition data fetch finishes
- **THEN** the corresponding activity entry transitions in place to `Complete` (or `Failed` with a message), decrementing the in-progress count

### Requirement: Clear alert history
The system SHALL allow the user to clear recorded `Failed` entries from the Alerts panel without removing in-progress or completed activity entries.

#### Scenario: Clearing alerts empties the Alerts panel
- **WHEN** one or more `Failed` entries exist in the activity log and the user activates Clear in the Alerts panel
- **THEN** all `Failed` entries are removed, the unread alert indicator is cleared, and non-failed activity entries remain intact
