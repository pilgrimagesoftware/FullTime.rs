# Spec Delta

## ADDED Requirements

### Requirement: Plugin-backed League Stats view
When a competition's standings and completed matches are loaded, the Stats screen SHALL render season-wide derived statistics computed from canonical competition data — including season totals/averages, a last-5 form table, attack/defense/clean-sheet leaderboards (navigating to Team detail on activation), and biggest win / highest-scoring match highlights (navigating to Match detail on activation) — and SHALL show a clean empty state when no completed matches are loaded.

#### Scenario: League Stats view renders derived leaderboards and highlights
- **WHEN** standings and finished matches are loaded for a competition and the user opens the Stats screen
- **THEN** the screen displays season totals, the last-5 form table, attack/defense/clean-sheet leaderboards, and biggest win / highest-scoring match highlights with click-through to Team and Match detail

#### Scenario: League Stats view shows clean empty state without completed matches
- **WHEN** no plugin data or no completed matches are loaded and the user opens the Stats screen
- **THEN** the Stats screen displays an empty-state message without static mockup rows

### Requirement: Standings Top Scorers live unsupported state
When live plugin competition data is loaded on the Standings screen, the Top Scorers panel SHALL indicate that the data plugin does not provide top scorers yet rather than rendering static placeholder player rows.

#### Scenario: Live Standings replaces Top Scorers placeholders
- **WHEN** live plugin standings or matches are loaded on the Standings screen
- **THEN** the Top Scorers panel displays a message noting that the data plugin does not provide top scorers yet instead of static mockup players
