# season-picker-ux Specification

## Purpose

Define how users search, filter, sort, and select a competition or season from the league selector bar.

## Requirements

### Requirement: Searchable competition/season picker

The system SHALL provide a competition/season picker in the league selector bar that allows users to search available plugin competitions by visible label.

#### Scenario: Search narrows the visible list

- **WHEN** the user opens the picker and enters text matching one or more competition labels
- **THEN** the picker displays only entries whose visible labels match the search text (case-insensitively)

#### Scenario: Search has no matches

- **WHEN** the user enters text matching no available competition label
- **THEN** the picker displays an empty state indicating that no entries match

### Requirement: Filterable competition/season picker

The system SHALL provide controls that reduce the visible list to a desired subset by year metadata parsed from competition labels.

#### Scenario: Preset filter is applied

- **WHEN** the user selects a preset filter (`Current Decade` or `Last 5 Seasons`)
- **THEN** the picker displays only competitions whose parsed year metadata satisfies that preset

#### Scenario: Custom year range filter is applied

- **WHEN** the user enters a custom year range (`from` and/or `to`)
- **THEN** the picker displays only competitions whose parsed year or year range intersects the inclusive custom range

#### Scenario: Filters can be cleared

- **WHEN** the user clears the active filter
- **THEN** the picker returns to showing all competitions that match the current search text

### Requirement: Sortable competition/season picker

The system SHALL provide sorting modes for case-insensitive A–Z collation and intelligent chronological sorting (newest-first and oldest-first).

#### Scenario: A-Z sort is selected

- **WHEN** the user selects A–Z sorting
- **THEN** the picker orders visible competitions by case-insensitive label order

#### Scenario: Year-aware sort is selected

- **WHEN** the user selects year-aware descending or ascending sorting
- **THEN** the picker orders visible competitions using years or year ranges parsed from the visible label

#### Scenario: Label has no year

- **WHEN** a competition label does not contain a parseable year
- **THEN** the picker keeps that competition selectable and falls back to case-insensitive label order for its relative position

### Requirement: Disclosable advanced controls

The system SHALL keep search, filter, and sort controls in a disclosable popover surface that is compact in the closed selector bar and discoverable when opened.

#### Scenario: Selector bar remains compact

- **WHEN** the picker is closed
- **THEN** the league selector bar shows a compact trigger displaying the selected competition and a chevron affordance without overflowing at 960px width

#### Scenario: Advanced controls are discoverable

- **WHEN** the user opens the picker popover
- **THEN** the popover shows a visible "Options" disclosure control for expanding sort and filter controls without hidden gestures

### Requirement: Competition selection compatibility

The system SHALL preserve existing competition selection behavior across Standings, Matches, Teams, Stats, and History screens.

#### Scenario: User selects a filtered competition

- **WHEN** the user selects a competition from a searched, filtered, or sorted list
- **THEN** `RootView::select_competition` triggers with that competition ID, the popover closes, and existing views refresh normally

#### Scenario: Current selection is excluded by filter

- **WHEN** an active filter or search excludes the currently selected competition
- **THEN** the app keeps the currently selected competition until the user explicitly selects another one
