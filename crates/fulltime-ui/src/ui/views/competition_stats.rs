//! Pure team and league statistics derived from a competition's fetched
//! matches. No GPUI types beyond the form-dot enum, so it tests without a
//! window. Only finished fixtures with a score count as played.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::ui::plugin_manager::{FixtureSnapshot, FixtureStatusSnapshot, ScoreSnapshot};
use crate::ui::views::competition_data::{CompetitionData, all_team_fixtures, team_recent_form};
use crate::ui::views::components::form_dots::FormResult;

#[cfg(test)]
mod tests;

/// Matches counted by the form table.
const FORM_MATCHES: usize = 5;
/// Entries in each league leader list.
const LEADERS: usize = 5;

/// Results over a subset of a club's matches, such as its home games.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplitRecord {
    pub played:        u16,
    pub won:           u16,
    pub drawn:         u16,
    pub lost:          u16,
    pub goals_for:     u16,
    pub goals_against: u16,
    pub points:        u16,
}

impl SplitRecord {
    fn add(&mut self, own: u16, other: u16) {
        self.played = self.played.saturating_add(1);
        self.goals_for = self.goals_for.saturating_add(own);
        self.goals_against = self.goals_against.saturating_add(other);
        let (tally, points) = match own.cmp(&other) {
            std::cmp::Ordering::Greater => (&mut self.won, 3),
            std::cmp::Ordering::Equal => (&mut self.drawn, 1),
            std::cmp::Ordering::Less => (&mut self.lost, 0),
        };
        *tally = tally.saturating_add(1);
        self.points = self.points.saturating_add(points);
    }
}

/// A match worth calling out, with what a row needs to show and open it.
#[derive(Debug, Clone, PartialEq)]
pub struct MatchHighlight {
    pub fixture_id:  String,
    /// `"Home – Away"`.
    pub label:       String,
    /// Home goals first, such as `"4 - 1"`.
    pub score_line:  String,
    pub margin:      u16,
    pub total_goals: u16,
}

impl MatchHighlight {
    fn new(fixture: &FixtureSnapshot, score: ScoreSnapshot) -> Self {
        Self { fixture_id:  fixture.id.clone(),
               label:       format!("{} – {}", fixture.home_name, fixture.away_name),
               score_line:  format!("{} - {}", score.home, score.away),
               margin:      score.home.abs_diff(score.away),
               total_goals: score.home.saturating_add(score.away), }
    }
}

/// One club's derived season statistics.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TeamStats {
    /// `0.0` before the first match.
    pub points_per_game:         f64,
    pub clean_sheets:            u16,
    pub failed_to_score:         u16,
    pub home:                    SplitRecord,
    pub away:                    SplitRecord,
    pub current_unbeaten_streak: u16,
    pub longest_win_streak:      u16,
    pub longest_unbeaten_streak: u16,
    /// Largest margin, then most goals, then earliest.
    pub biggest_win:             Option<MatchHighlight>,
    /// Ranked like `biggest_win`.
    pub biggest_loss:            Option<MatchHighlight>,
    /// Scheduled, live and postponed fixtures.
    pub remaining_matches:       u16,
    /// Standings points (which include deductions), or else the points from
    /// the matches, plus three per remaining match.
    pub max_possible_points:     u16,
}

/// A club's results over its last five matches.
#[derive(Debug, Clone, PartialEq)]
pub struct FormTableRow {
    pub team_id:         String,
    pub team_name:       String,
    pub team_short_name: String,
    /// Oldest first.
    pub form:            Vec<FormResult>,
    pub points:          u16,
    pub goals_for:       u16,
    pub goals_against:   u16,
}

/// A club's value in a leader list.
#[derive(Debug, Clone, PartialEq)]
pub struct TeamMetric {
    pub team_id:         String,
    pub team_name:       String,
    pub team_short_name: String,
    pub value:           u16,
}

/// Competition-wide derived statistics.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeagueStats {
    pub completed_matches:   usize,
    pub total_goals:         u32,
    pub goals_per_match:     f64,
    pub form_table:          Vec<FormTableRow>,
    pub top_attack:          Vec<TeamMetric>,
    pub best_defense:        Vec<TeamMetric>,
    pub clean_sheet_leaders: Vec<TeamMetric>,
    pub biggest_wins:        Vec<MatchHighlight>,
    pub highest_scoring:     Vec<MatchHighlight>,
}

fn finished_score(fixture: &FixtureSnapshot) -> Option<ScoreSnapshot> {
    fixture.score
           .filter(|_| fixture.status == FixtureStatusSnapshot::Finished)
}

/// `(own, other)` goals from `team_id`'s side.
fn sides(fixture: &FixtureSnapshot, score: ScoreSnapshot, team_id: &str) -> (u16, u16) {
    if fixture.home_team_id == team_id {
        (score.home, score.away)
    }
    else {
        (score.away, score.home)
    }
}

fn keep_biggest(best: &mut Option<MatchHighlight>, candidate: MatchHighlight) {
    let rank = |h: &MatchHighlight| (h.margin, h.total_goals);
    if best.as_ref().is_none_or(|b| rank(&candidate) > rank(b)) {
        *best = Some(candidate);
    }
}

/// Lengths of the runs still going.
#[derive(Default)]
struct Runs {
    wins:     u16,
    unbeaten: u16,
}

/// Folds one finished match into `stats`.
fn record_result(stats: &mut TeamStats, runs: &mut Runs, fixture: &FixtureSnapshot,
                 score: ScoreSnapshot, team_id: &str) {
    let (own, other) = sides(fixture, score, team_id);
    let split = if fixture.home_team_id == team_id {
        &mut stats.home
    }
    else {
        &mut stats.away
    };
    split.add(own, other);

    stats.clean_sheets = stats.clean_sheets.saturating_add(u16::from(other == 0));
    stats.failed_to_score = stats.failed_to_score.saturating_add(u16::from(own == 0));
    runs.wins = if own > other {
        runs.wins.saturating_add(1)
    }
    else {
        0
    };
    runs.unbeaten = if own >= other {
        runs.unbeaten.saturating_add(1)
    }
    else {
        0
    };
    stats.longest_win_streak = stats.longest_win_streak.max(runs.wins);
    stats.longest_unbeaten_streak = stats.longest_unbeaten_streak.max(runs.unbeaten);

    if own > other {
        keep_biggest(&mut stats.biggest_win, MatchHighlight::new(fixture, score));
    }
    else if own < other {
        keep_biggest(&mut stats.biggest_loss, MatchHighlight::new(fixture, score));
    }
}

/// `team_id`'s statistics. `data.matches` must be in kickoff order.
pub fn compute_team_stats(data: &CompetitionData, team_id: &str) -> TeamStats {
    use FixtureStatusSnapshot::{Live, Postponed, Scheduled};

    let mut stats = TeamStats::default();
    let mut runs = Runs::default();

    for fixture in all_team_fixtures(&data.matches, team_id) {
        if matches!(fixture.status, Scheduled | Live | Postponed) {
            stats.remaining_matches = stats.remaining_matches.saturating_add(1);
        }
        let Some(score) = finished_score(fixture)
        else {
            continue;
        };
        record_result(&mut stats, &mut runs, fixture, score, team_id);
    }

    stats.current_unbeaten_streak = runs.unbeaten;
    let points = stats.home.points.saturating_add(stats.away.points);
    let played = stats.home.played.saturating_add(stats.away.played);
    if played > 0 {
        stats.points_per_game = f64::from(points) / f64::from(played);
    }
    let current = data.standings
                      .as_ref()
                      .and_then(|s| s.rows.iter().find(|r| r.team_id == team_id))
                      .map_or(points, |row| row.points);
    stats.max_possible_points = current.saturating_add(stats.remaining_matches.saturating_mul(3));
    stats
}

/// `(name, short name)` of every club in the standings or matches, by id.
fn clubs(data: &CompetitionData) -> BTreeMap<&str, (&str, &str)> {
    let mut clubs = BTreeMap::new();
    for row in data.standings.iter().flat_map(|s| &s.rows) {
        clubs.insert(row.team_id.as_str(),
                     (row.team_name.as_str(), row.team_short_name.as_str()));
    }
    for f in &data.matches {
        clubs.entry(f.home_team_id.as_str())
             .or_insert((&f.home_name, &f.home_short_name));
        clubs.entry(f.away_team_id.as_str())
             .or_insert((&f.away_name, &f.away_short_name));
    }
    clubs
}

fn form_row(data: &CompetitionData, team_id: &str, (name, short): (&str, &str)) -> FormTableRow {
    let mut record = SplitRecord::default();
    data.matches
        .iter()
        .rev()
        .filter(|f| f.home_team_id == team_id || f.away_team_id == team_id)
        .filter_map(|f| finished_score(f).map(|score| sides(f, score, team_id)))
        .take(FORM_MATCHES)
        .for_each(|(own, other)| record.add(own, other));

    FormTableRow { team_id:         team_id.to_owned(),
                   team_name:       name.to_owned(),
                   team_short_name: short.to_owned(),
                   form:            team_recent_form(&data.matches, team_id),
                   points:          record.points,
                   goals_for:       record.goals_for,
                   goals_against:   record.goals_against, }
}

/// The five clubs ranking first by `key`, ties broken by name. `value` is
/// `None` for clubs that don't qualify.
fn leaders<K: Ord>(table: &[(FormTableRow, TeamStats)],
                   value: impl Fn(&TeamStats) -> Option<u16>, key: impl Fn(u16) -> K)
                   -> Vec<TeamMetric> {
    let mut metrics: Vec<TeamMetric> =
        table.iter()
             .filter_map(|(club, stats)| {
                 value(stats).map(|value| TeamMetric { team_id: club.team_id.clone(),
                                                       team_name: club.team_name.clone(),
                                                       team_short_name: club.team_short_name
                                                                            .clone(),
                                                       value })
             })
             .collect();
    metrics.sort_by(|a, b| {
               key(a.value).cmp(&key(b.value))
                           .then_with(|| a.team_name.cmp(&b.team_name))
           });
    metrics.truncate(LEADERS);
    metrics
}

fn top_matches<K: Ord>(highlights: impl Iterator<Item = MatchHighlight>,
                       key: impl Fn(&MatchHighlight) -> K)
                       -> Vec<MatchHighlight> {
    let mut top: Vec<MatchHighlight> = highlights.collect();
    // Stable, so equal matches stay in kickoff order.
    top.sort_by_key(key);
    top.truncate(LEADERS);
    top
}

/// League-wide statistics. `data.matches` must be in kickoff order.
pub fn compute_league_stats(data: &CompetitionData) -> LeagueStats {
    let highlights: Vec<MatchHighlight> =
        data.matches
            .iter()
            .filter_map(|f| finished_score(f).map(|score| MatchHighlight::new(f, score)))
            .collect();
    let total_goals = highlights.iter()
                                .map(|h| u32::from(h.total_goals))
                                .fold(0, u32::saturating_add);
    let table: Vec<(FormTableRow, TeamStats)> =
        clubs(data).into_iter()
                   .map(|(id, names)| (form_row(data, id, names), compute_team_stats(data, id)))
                   .collect();

    let goals = |stats: &TeamStats, pick: fn(&SplitRecord) -> u16| {
        (stats.home.played > 0 || stats.away.played > 0)
            .then(|| pick(&stats.home).saturating_add(pick(&stats.away)))
    };
    let mut form_table: Vec<FormTableRow> = table.iter().map(|(row, _)| row.clone()).collect();
    form_table.sort_by(|a, b| {
                  let key = |r: &FormTableRow| {
                      (Reverse(r.points),
                       Reverse(i32::from(r.goals_for) - i32::from(r.goals_against)),
                       Reverse(r.goals_for))
                  };
                  key(a).cmp(&key(b))
                        .then_with(|| a.team_name.cmp(&b.team_name))
              });

    LeagueStats { completed_matches: highlights.len(),
                  total_goals,
                  goals_per_match: if highlights.is_empty() {
                      0.0
                  }
                  else {
                      f64::from(total_goals) / highlights.len() as f64
                  },
                  form_table,
                  top_attack: leaders(&table, |s| goals(s, |r| r.goals_for), Reverse),
                  best_defense: leaders(&table, |s| goals(s, |r| r.goals_against), |v| v),
                  clean_sheet_leaders: leaders(&table,
                                               |s| Some(s.clean_sheets).filter(|&n| n > 0),
                                               Reverse),
                  biggest_wins: top_matches(highlights.iter().filter(|h| h.margin > 0).cloned(),
                                            |h| (Reverse(h.margin), Reverse(h.total_goals))),
                  highest_scoring: top_matches(highlights.iter().cloned(), |h| {
                      (Reverse(h.total_goals), Reverse(h.margin))
                  }) }
}
