## ADDED Requirements

### Requirement: Standard controls render via gpui-kit
`fulltime-ui` SHALL render expandable matchday rows, error banners, the theme toggle, loading placeholders, the season
list, Stats cards and empty states with `gpui-kit` components in the active FullTime palette.

#### Scenario: Matchdays expand independently
- **WHEN** a user expands two matchdays and collapses one
- **THEN** only the other stays expanded

#### Scenario: Standings link does not toggle its matchday
- **WHEN** a user clicks the standings link in a matchday header
- **THEN** the Standings screen opens and the matchday stays as it was

#### Scenario: Retrying from the error alert
- **WHEN** a fetch fails and the user clicks Retry
- **THEN** the competition is fetched again

#### Scenario: Choosing a competition from the keyboard
- **WHEN** a user types in the picker search, presses Down and then Enter
- **THEN** the highlighted competition is selected and the picker closes

#### Scenario: Nothing matches
- **WHEN** search and filter match no competition, or Stats has no completed match
- **THEN** an empty state is shown
