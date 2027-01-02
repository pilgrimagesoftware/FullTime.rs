# Spec Delta

## ADDED Requirements

### Requirement: Derived Team Detail statistics and expandable schedule
When live competition standings and matches are loaded, the Team screen SHALL display derived season statistics for the selected club (points per game, clean sheets, home/away records, streaks, maximum possible points, and clickable biggest win/defeat highlights) and SHALL provide a toggle to expand from the recent fixture window to all of the club's fixtures in the competition.

#### Scenario: Team screen renders derived season statistics from canonical matches
- **WHEN** a competition with standings and finished matches is loaded and the user views a club on the Team screen
- **THEN** the Team screen displays derived PPG, clean sheets, home/away splits, unbeaten streak, max possible points, and clickable biggest win/defeat highlights computed from the loaded matches

#### Scenario: Expanding and collapsing a club's fixture list
- **WHEN** a club has more than five fixtures in the competition and the user activates the Show all toggle on the Team screen
- **THEN** all of that club's competition fixtures are shown (each opening Match detail when activated), and switching teams or competitions resets the toggle to the recent window
