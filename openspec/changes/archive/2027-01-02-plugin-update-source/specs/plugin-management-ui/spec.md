## ADDED Requirements

### Requirement: Update Availability Indicator
The plugin management screen SHALL show when an update is available for a plugin that
declares an update source.

#### Scenario: Update is available for a plugin
- **WHEN** the registry has detected that a newer version exists for an installed plugin
- **THEN** the plugin management screen displays an update-available indicator next to
  that plugin
