//! Pure selection, grouping and form derivation over a competition's fetched
//! data. No GPUI types beyond the form-dot enum, so it tests without a window.

use chrono::{DateTime, FixedOffset, Local};

use crate::ui::plugin_manager::{FixtureSnapshot, FixtureStatusSnapshot, StandingsSnapshot};
use crate::ui::views::components::form_dots::FormResult;

/// Number of results shown in a form-dot strip.
const FORM_LENGTH: usize = 5;

/// What the screens render: the selected competition's cached fetches.
#[derive(Debug, Clone, Default)]
pub struct CompetitionData {
    pub standings: Option<StandingsSnapshot>,
    /// Merged fixtures and results, see [`merge_fixtures`].
    pub matches:   Vec<FixtureSnapshot>,
}

impl CompetitionData {
    /// The standings' competition name, empty without standings.
    pub fn name(&self) -> &str {
        self.standings
            .as_ref()
            .map_or("", |standings| standings.competition_name.as_str())
    }
}

/// Fixtures sharing one matchday/group label.
#[derive(Debug)]
pub struct MatchdayGroup<'a> {
    pub label:    String,
    pub fixtures: Vec<&'a FixtureSnapshot>,
}

fn parse_kickoff(kickoff: &str) -> Option<DateTime<FixedOffset>> {
    DateTime::parse_from_rfc3339(kickoff).ok()
}

/// Kickoff in the user's local time, or the raw string if unparseable.
pub fn format_kickoff(kickoff: &str) -> String {
    parse_kickoff(kickoff).map_or_else(|| kickoff.to_owned(),
                                       |time| {
                                           time.with_timezone(&Local)
                                               .format("%Y-%m-%d %H:%M")
                                               .to_string()
                                       })
}

/// Deduplicates `fixtures` and `results` by id (`results` win), ordered by
/// kickoff then id. Plugins differ in whether fixtures include finished games.
pub fn merge_fixtures(fixtures: Vec<FixtureSnapshot>, results: Vec<FixtureSnapshot>)
                      -> Vec<FixtureSnapshot> {
    let by_id: std::collections::HashMap<String, FixtureSnapshot> =
        fixtures.into_iter()
                .chain(results)
                .map(|fixture| (fixture.id.clone(), fixture))
                .collect();
    let mut merged: Vec<FixtureSnapshot> = by_id.into_values().collect();
    merged.sort_by_cached_key(|f| (parse_kickoff(&f.kickoff), f.kickoff.clone(), f.id.clone()));
    merged
}

fn involves(fixture: &FixtureSnapshot, team_id: &str) -> bool {
    fixture.home_team_id == team_id || fixture.away_team_id == team_id
}

fn result_for(fixture: &FixtureSnapshot, team_id: &str) -> Option<FormResult> {
    if fixture.status != FixtureStatusSnapshot::Finished || !involves(fixture, team_id) {
        return None;
    }
    let score = fixture.score?;
    let (own, other) = if fixture.home_team_id == team_id {
        (score.home, score.away)
    }
    else {
        (score.away, score.home)
    };

    Some(match own.cmp(&other) {
             std::cmp::Ordering::Greater => FormResult::Win,
             std::cmp::Ordering::Equal => FormResult::Draw,
             std::cmp::Ordering::Less => FormResult::Loss,
         })
}

/// `team_id`'s last five results, oldest first. `matches` must be sorted.
pub fn team_recent_form(matches: &[FixtureSnapshot], team_id: &str) -> Vec<FormResult> {
    let mut form: Vec<FormResult> = matches.iter()
                                           .rev()
                                           .filter_map(|fixture| result_for(fixture, team_id))
                                           .take(FORM_LENGTH)
                                           .collect();
    form.reverse();
    form
}

/// All of `team_id`'s fixtures, in the order of `matches`.
pub fn all_team_fixtures<'a>(matches: &'a [FixtureSnapshot], team_id: &str)
                             -> Vec<&'a FixtureSnapshot> {
    matches.iter().filter(|f| involves(f, team_id)).collect()
}

/// Up to `limit` of `team_id`'s fixtures around "now": recent results followed
/// by what's next.
pub fn team_fixtures<'a>(matches: &'a [FixtureSnapshot], team_id: &str, limit: usize)
                         -> Vec<&'a FixtureSnapshot> {
    let own = all_team_fixtures(matches, team_id);
    let next = own.iter()
                  .position(|f| f.status != FixtureStatusSnapshot::Finished)
                  .unwrap_or(own.len());
    let end = (next.saturating_sub(limit / 2) + limit).min(own.len());

    own[end.saturating_sub(limit)..end].to_vec()
}

fn group_label(fixture: &FixtureSnapshot) -> String {
    fixture.group
           .clone()
           .unwrap_or_else(|| fixture.kickoff.chars().take(10).collect())
}

/// Groups by `group` (or kickoff date), in order of first appearance.
pub fn group_matchdays(matches: &[FixtureSnapshot]) -> Vec<MatchdayGroup<'_>> {
    let mut groups: Vec<MatchdayGroup<'_>> = Vec::new();
    for fixture in matches {
        let label = group_label(fixture);
        match groups.iter_mut().find(|group| group.label == label) {
            Some(group) => group.fixtures.push(fixture),
            None => groups.push(MatchdayGroup { label,
                                                fixtures: vec![fixture] }),
        }
    }
    groups
}

/// First live, else first scheduled, else last finished, else first.
pub fn pick_default_fixture(matches: &[FixtureSnapshot]) -> Option<&FixtureSnapshot> {
    let with = |status| move |f: &&FixtureSnapshot| f.status == status;
    matches.iter()
           .find(with(FixtureStatusSnapshot::Live))
           .or_else(|| matches.iter().find(with(FixtureStatusSnapshot::Scheduled)))
           .or_else(|| {
               matches.iter()
                      .rev()
                      .find(with(FixtureStatusSnapshot::Finished))
           })
           .or_else(|| matches.first())
}

/// Index of the matchday to show by default: a live one, else the first with
/// a scheduled match after the last fully finished one (so a rescheduled early
/// game doesn't win), else the first with a scheduled match, else the last.
pub fn default_matchday_index(groups: &[MatchdayGroup<'_>]) -> Option<usize> {
    use FixtureStatusSnapshot::{Cancelled, Finished, Live, Scheduled};

    let has = |group: &MatchdayGroup<'_>, status| group.fixtures.iter().any(|f| f.status == status);
    let is_done = |group: &MatchdayGroup<'_>| {
        group.fixtures
             .iter()
             .all(|f| matches!(f.status, Finished | Cancelled))
    };
    let after_done = groups.iter()
                           .rposition(is_done)
                           .map_or(0, |index| index + 1);
    let next_scheduled = || {
        groups.iter()
              .skip(after_done)
              .position(|group| has(group, Scheduled))
              .map(|index| index + after_done)
    };

    groups.iter()
          .position(|group| has(group, Live))
          .or_else(next_scheduled)
          .or_else(|| groups.iter().position(|group| has(group, Scheduled)))
          .or_else(|| groups.len().checked_sub(1))
}

/// `selected` clamped to the available matchdays, or the default matchday
/// without a selection.
pub fn effective_matchday_index(groups: &[MatchdayGroup<'_>], selected: Option<usize>)
                                -> Option<usize> {
    let last = groups.len().checked_sub(1)?;
    selected.map_or_else(|| default_matchday_index(groups),
                         |index| Some(index.min(last)))
}

#[cfg(test)]
mod tests {
    use FixtureStatusSnapshot::{Finished, Live, Postponed, Scheduled};
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::ui::plugin_manager::ScoreSnapshot;

    /// A fixture on day `day` between teams `a` (home) and `b`.
    fn fixture(day: u8, status: FixtureStatusSnapshot, score: Option<(u16, u16)>)
               -> FixtureSnapshot {
        FixtureSnapshot { id: format!("m{day}"),
                          group: Some(format!("{}. Spieltag", day.div_ceil(2))),
                          kickoff: format!("2026-08-{day:02}T15:30:00Z"),
                          home_team_id: "a".to_owned(),
                          home_name: "A".to_owned(),
                          home_short_name: "A".to_owned(),
                          away_team_id: "b".to_owned(),
                          away_name: "B".to_owned(),
                          away_short_name: "B".to_owned(),
                          venue: None,
                          status,
                          score: score.map(|(home, away)| ScoreSnapshot { home, away }) }
    }

    fn ids(fixtures: &[&FixtureSnapshot]) -> Vec<String> {
        fixtures.iter().map(|f| f.id.clone()).collect()
    }

    #[test]
    fn merge_deduplicates_prefers_results_and_sorts_by_kickoff() {
        let merged = merge_fixtures(vec![fixture(2, Scheduled, None), fixture(1, Live, None)],
                                    vec![fixture(1, Finished, Some((1, 0)))]);

        let summary: Vec<_> = merged.iter().map(|f| (f.id.as_str(), f.status)).collect();
        assert_eq!(summary, vec![("m1", Finished), ("m2", Scheduled)]);
    }

    #[test]
    fn form_is_the_last_five_results_oldest_first_from_the_team_side() {
        let matches: Vec<_> =
            [(1, 0), (0, 1), (2, 2), (3, 0), (0, 0), (0, 2)].into_iter()
                                                            .zip(1..)
                                                            .map(|(score, day)| {
                                                                fixture(day, Finished, Some(score))
                                                            })
                                                            .chain([fixture(7, Live, Some((9, 0)))])
                                                            .collect();

        use FormResult::{Draw, Loss, Win};
        assert_eq!(team_recent_form(&matches, "a"),
                   vec![Loss, Draw, Win, Draw, Loss]);
        assert_eq!(team_recent_form(&matches, "b"),
                   vec![Win, Draw, Loss, Draw, Win]);
        assert_eq!(team_recent_form(&matches, "c"), vec![]);
    }

    #[test]
    fn team_fixtures_window_straddles_the_next_match() {
        let matches: Vec<_> = (1..=9).map(|day| {
                                         let status = if day <= 5 { Finished } else { Scheduled };
                                         fixture(day, status, None)
                                     })
                                     .collect();

        assert_eq!(ids(&team_fixtures(&matches, "a", 5)),
                   ["m4", "m5", "m6", "m7", "m8"]);
        assert_eq!(ids(&team_fixtures(&matches[..5], "a", 5)),
                   ["m1", "m2", "m3", "m4", "m5"]);
        assert!(team_fixtures(&matches, "c", 5).is_empty());
    }

    #[test]
    fn all_team_fixtures_keeps_every_match_of_the_club_in_order() {
        let mut matches: Vec<_> = (1..=7).map(|day| fixture(day, Scheduled, None)).collect();
        matches[1].home_team_id = "c".to_owned();
        matches[1].away_team_id = "d".to_owned();

        assert_eq!(ids(&all_team_fixtures(&matches, "a")),
                   ["m1", "m3", "m4", "m5", "m6", "m7"]);
        assert!(all_team_fixtures(&matches, "x").is_empty());
    }

    #[test]
    fn matchdays_group_by_label_and_fall_back_to_the_date() {
        let mut matches = vec![fixture(1, Finished, None),
                               fixture(2, Finished, None),
                               fixture(3, Scheduled, None)];
        matches[2].group = None;

        let groups: Vec<_> = group_matchdays(&matches).into_iter()
                                                      .map(|g| (g.label, g.fixtures.len()))
                                                      .collect();

        assert_eq!(groups,
                   vec![("1. Spieltag".to_owned(), 2), ("2026-08-03".to_owned(), 1)]);
    }

    #[test]
    fn default_fixture_priority() {
        let cases = [(vec![Finished, Scheduled, Live], Some("m3")),
                     (vec![Finished, Scheduled, Scheduled], Some("m2")),
                     (vec![Finished, Finished, Postponed], Some("m2")),
                     (vec![Postponed, Postponed], Some("m1")),
                     (vec![], None)];

        for (statuses, expected) in cases {
            let matches: Vec<_> = statuses.into_iter()
                                          .zip(1..)
                                          .map(|(status, day)| fixture(day, status, None))
                                          .collect();
            assert_eq!(pick_default_fixture(&matches).map(|f| f.id.as_str()),
                       expected);
        }
    }

    #[test]
    fn default_matchday_is_the_first_unfinished_else_the_last() {
        let cases = [(vec![], None),
                     (vec![Finished, Finished, Finished, Live, Scheduled, Scheduled], Some(1)),
                     (vec![Finished, Finished, Scheduled, Scheduled], Some(1)),
                     (vec![Finished, Finished, Finished, Finished], Some(1))];

        for (statuses, expected) in cases {
            let matches: Vec<_> = statuses.into_iter()
                                          .zip(1..)
                                          .map(|(status, day)| fixture(day, status, None))
                                          .collect();
            assert_eq!(default_matchday_index(&group_matchdays(&matches)), expected);
        }
    }

    #[test]
    fn rescheduled_early_match_does_not_hijack_the_default_matchday() {
        // Two fixtures per matchday; matchday 3 still has one game to play.
        let season = |current| {
            let matches: Vec<_> = (1..=40).map(|day| {
                                              let status = match day {
                                                  5 => Scheduled,
                                                  35 => current,
                                                  36.. => Scheduled,
                                                  _ => Finished,
                                              };
                                              fixture(day, status, None)
                                          })
                                          .collect();
            default_matchday_index(&group_matchdays(&matches))
        };

        assert_eq!(season(Live), Some(17));
        assert_eq!(season(Scheduled), Some(17));
    }

    #[test]
    fn selected_matchday_is_clamped_to_the_available_ones() {
        let matches: Vec<_> = (1..=6).map(|day| fixture(day, Scheduled, None)).collect();
        let groups = group_matchdays(&matches);

        assert_eq!(effective_matchday_index(&groups, None), Some(0));
        assert_eq!(effective_matchday_index(&groups, Some(2)), Some(2));
        assert_eq!(effective_matchday_index(&groups, Some(9)), Some(2));
        assert_eq!(effective_matchday_index(&[], Some(9)), None);
    }

    #[test]
    fn unparseable_kickoff_is_shown_as_is() {
        assert_eq!(format_kickoff("TBD"), "TBD");
    }
}
