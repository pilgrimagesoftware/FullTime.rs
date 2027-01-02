## ADDED Requirements

### Requirement: Plugin Version Tracking
The registry SHALL track the installed version of each plugin and detect when a newer
version is available for plugins that declare an update source.

#### Scenario: Plugin update is available
- **WHEN** a plugin declares an update source and a newer version exists there than the
  installed version
- **THEN** the registry surfaces that an update is available for that plugin
