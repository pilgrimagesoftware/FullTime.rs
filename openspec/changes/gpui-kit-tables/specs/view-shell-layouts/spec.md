## ADDED Requirements

### Requirement: Interactive club tables
The Standings table and the Stats last-five form table SHALL be data tables with column headers, sortable and resizable
columns, double-click auto-fit and keyboard row selection. They SHALL default to rank order and SHALL show their rows on
first display without a window resize.

#### Scenario: Rows are visible on launch
- **WHEN** the app opens on the Standings screen
- **THEN** the table's rows are painted without any further input

#### Scenario: Sorting persists across a data refresh
- **WHEN** a user sorts a column and the competition data is reloaded
- **THEN** the new rows are shown in the chosen order with any resized column widths kept

#### Scenario: Opening a club from a table
- **WHEN** a user clicks a club's row, or selects it with the arrow keys and presses Enter
- **THEN** the Team screen shows that club

#### Scenario: Placeholder rows are not navigable
- **WHEN** no standings are loaded and a user clicks a placeholder row
- **THEN** the Standings screen stays open
