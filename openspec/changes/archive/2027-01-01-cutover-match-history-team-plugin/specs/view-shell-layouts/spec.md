## ADDED Requirements

### Requirement: Plugin-backed Match, History, and Team views
When a league/competition plugin supplies standings, fixtures, or results, the Standings matchday rail, Standings form column, History screen, Match screen, and Team screen SHALL render the plugin's canonical data instead of static placeholders, while falling back to their empty-state mockup layouts when no plugin data is available.

#### Scenario: Standings club opens Team detail with live stats and form
- **WHEN** standings and results are loaded for a competition and the user activates a club in the Standings table
- **THEN** the app navigates to the Team screen displaying that club's real name, rank, standings statistics, computed recent form dots, and fixtures

#### Scenario: History lists real competition matchdays and opens Match detail
- **WHEN** fixtures or results are loaded for a competition and the user opens the History screen
- **THEN** the accordion displays the competition's real matchday groups, expanding a group lists its matches with real teams and scores/kickoffs, and activating a match navigates to the Match screen for that fixture

#### Scenario: Match screen displays selected plugin fixture
- **WHEN** a fixture is selected (or the Match screen opens with competition matches loaded)
- **THEN** the score header displays that fixture's real home/away teams, status badge, score (or unplayed marker), and group/venue/kickoff metadata, and the Summary tab shows match details while Lineups/Stats note that plugin schema data is not yet available

#### Scenario: Views fall back to empty-state mockup without plugin data
- **WHEN** no plugin is loaded or the selected competition has no fetched standings/matches
- **THEN** Match, History, Team, and the Standings matchday rail render their empty-state placeholder layouts without error
