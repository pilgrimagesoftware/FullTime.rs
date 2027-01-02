# user-preferences Specification

## Purpose

TBD - created by archiving change persist-user-preferences. Update Purpose after archive.

## Requirements

### Requirement: Persist and restore user preferences
The system SHALL persist the user's selected theme, league/plugin, and competition to a JSON preferences file in the platform app-data directory, and SHALL restore them on the next launch.

#### Scenario: Saved theme and selection restore on launch
- **WHEN** the user switches theme or selects a league and competition, and later relaunches the app while that league and competition are still available
- **THEN** the app opens directly in the saved theme with the saved league and competition selected

#### Scenario: Unavailable saved league or competition falls back cleanly
- **WHEN** the preferences file references a league or competition that is no longer loaded or available at startup
- **THEN** the app falls back to the first available league and its default competition without error

#### Scenario: Missing or corrupt preferences file uses defaults
- **WHEN** the preferences file does not exist or contains invalid JSON at startup
- **THEN** the app starts with default preferences (`Pitch` theme and default league/competition) without crashing
