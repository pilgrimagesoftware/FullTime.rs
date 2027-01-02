# Spec Delta

## ADDED Requirements

### Requirement: Clear alert history
The system SHALL allow the user to clear recorded `Failed` entries from the Alerts panel without removing in-progress or completed activity entries.

#### Scenario: Clearing alerts empties the Alerts panel
- **WHEN** one or more `Failed` entries exist in the activity log and the user activates Clear in the Alerts panel
- **THEN** all `Failed` entries are removed, the unread alert indicator is cleared, and non-failed activity entries remain intact
