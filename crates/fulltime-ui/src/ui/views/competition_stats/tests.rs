use FixtureStatusSnapshot::{Cancelled, Finished, Live, Postponed, Scheduled};
use pretty_assertions::assert_eq;

use super::*;
use crate::ui::plugin_manager::{StandingsRowSnapshot, StandingsSnapshot};

/// A fixture on day `day`; team ids double as names.
fn fixture(day: u8, home: &str, away: &str, status: FixtureStatusSnapshot,
           score: Option<(u16, u16)>)
           -> FixtureSnapshot {
    FixtureSnapshot { id: format!("m{day}"),
                      group: None,
                      kickoff: format!("2026-08-{day:02}T15:30:00Z"),
                      home_team_id: home.into(),
                      home_name: home.into(),
                      home_short_name: home.into(),
                      away_team_id: away.into(),
                      away_name: away.into(),
                      away_short_name: away.into(),
                      venue: None,
                      status,
                      score: score.map(|(home, away)| ScoreSnapshot { home, away }) }
}

fn played(day: u8, home: &str, away: &str, score: (u16, u16)) -> FixtureSnapshot {
    fixture(day, home, away, Finished, Some(score))
}

fn data(matches: Vec<FixtureSnapshot>) -> CompetitionData {
    CompetitionData { standings: None,
                      matches }
}

/// `a`: W 3-0, D 1-1, L 0-2, W 5-1, W 4-0, D 0-0.
fn season() -> CompetitionData {
    data(vec![played(1, "a", "b", (3, 0)),
              played(2, "c", "a", (1, 1)),
              played(3, "a", "c", (0, 2)),
              played(4, "b", "a", (1, 5)),
              played(5, "a", "b", (4, 0)),
              played(6, "c", "a", (0, 0))])
}

fn id(highlight: &Option<MatchHighlight>) -> Option<&str> {
    highlight.as_ref().map(|h| h.fixture_id.as_str())
}

#[test]
fn empty_data_yields_empty_stats() {
    assert_eq!(compute_team_stats(&data(Vec::new()), "a"),
               TeamStats::default());
    assert_eq!(compute_league_stats(&data(Vec::new())),
               LeagueStats::default());
}

#[test]
fn home_and_away_splits_points_per_game_and_blanks() {
    let stats = compute_team_stats(&season(), "a");

    assert_eq!(stats.home,
               SplitRecord { played:        3,
                             won:           2,
                             drawn:         0,
                             lost:          1,
                             goals_for:     7,
                             goals_against: 2,
                             points:        6, });
    assert_eq!(stats.away,
               SplitRecord { played:        3,
                             won:           1,
                             drawn:         2,
                             lost:          0,
                             goals_for:     6,
                             goals_against: 2,
                             points:        5, });
    assert!((stats.points_per_game - 11.0 / 6.0).abs() < 1e-9);
    assert_eq!((stats.clean_sheets, stats.failed_to_score), (3, 2));
}

#[test]
fn streaks_track_current_and_longest_runs() {
    let stats = compute_team_stats(&season(), "a");

    assert_eq!((stats.current_unbeaten_streak,
                stats.longest_win_streak,
                stats.longest_unbeaten_streak),
               (3, 2, 3));
    assert_eq!(compute_team_stats(&season(), "b").current_unbeaten_streak,
               0);
}

#[test]
fn biggest_results_rank_by_margin_then_goals_then_date() {
    // 5-1 and 4-0 share a margin of four; 5-1 has more goals.
    let stats = compute_team_stats(&season(), "a");
    assert_eq!(id(&stats.biggest_win), Some("m4"));
    assert_eq!(id(&stats.biggest_loss), Some("m3"));

    let tied = data(vec![played(1, "a", "b", (0, 1)), played(2, "a", "b", (0, 1))]);
    let stats = compute_team_stats(&tied, "a");
    assert_eq!(id(&stats.biggest_loss), Some("m1"));
    assert_eq!(stats.biggest_win, None);
}

#[test]
fn remaining_matches_and_max_points_follow_the_standings() {
    let mut data = data(vec![played(1, "a", "b", (1, 0)),
                             fixture(2, "a", "b", Live, Some((0, 0))),
                             fixture(3, "a", "b", Scheduled, None),
                             fixture(4, "a", "b", Postponed, None),
                             fixture(5, "a", "b", Cancelled, None)]);
    let stats = compute_team_stats(&data, "a");
    assert_eq!((stats.remaining_matches, stats.max_possible_points),
               (3, 12));

    // A points deduction shows only in the standings.
    let row = StandingsRowSnapshot { team_id:         "a".into(),
                                     team_name:       "a".into(),
                                     team_short_name: "a".into(),
                                     rank:            1,
                                     played:          1,
                                     won:             1,
                                     drawn:           0,
                                     lost:            0,
                                     goals_for:       1,
                                     goals_against:   0,
                                     points:          1, };
    data.standings = Some(StandingsSnapshot { competition_name: "x".into(),
                                              rows:             vec![row], });
    assert_eq!(compute_team_stats(&data, "a").max_possible_points, 10);
}

#[test]
fn a_club_without_matches_is_listed_but_not_a_defense_leader() {
    let data = data(vec![played(1, "a", "b", (1, 0)),
                         fixture(2, "c", "a", Scheduled, None)]);
    let stats = compute_team_stats(&data, "c");
    assert!(stats.points_per_game.abs() < f64::EPSILON);

    let league = compute_league_stats(&data);
    assert_eq!(league.form_table.len(), 3);
    assert_eq!(values(&league.best_defense), [("a", 0), ("b", 1)]);
}

#[test]
fn form_table_counts_the_last_five_and_breaks_ties_by_goals_then_name() {
    let league = compute_league_stats(&season());
    let rows: Vec<_> = league.form_table
                             .iter()
                             .map(|r| (r.team_id.as_str(), r.points, r.form.len()))
                             .collect();
    // `a` drops its opening win from the window.
    assert_eq!(rows, [("a", 8, 5), ("c", 5, 3), ("b", 0, 3)]);

    let level = data(vec![played(1, "d", "x", (1, 0)),
                          played(2, "c", "y", (1, 0)),
                          played(3, "b", "z", (2, 0))]);
    let order: Vec<_> = compute_league_stats(&level).form_table
                                                    .into_iter()
                                                    .take(3)
                                                    .map(|r| r.team_id)
                                                    .collect();
    assert_eq!(order, ["b", "c", "d"]);
}

fn values(metrics: &[TeamMetric]) -> Vec<(&str, u16)> {
    metrics.iter()
           .map(|m| (m.team_id.as_str(), m.value))
           .collect()
}

#[test]
fn leader_lists_rank_attack_defense_and_clean_sheets() {
    let league = compute_league_stats(&season());

    assert_eq!(values(&league.top_attack), [("a", 13), ("c", 3), ("b", 1)]);
    assert_eq!(values(&league.best_defense),
               [("c", 1), ("a", 4), ("b", 12)]);
    assert_eq!(values(&league.clean_sheet_leaders), [("a", 3), ("c", 2)]);
}

#[test]
fn league_totals_and_match_lists_are_capped_and_ordered() {
    let league = compute_league_stats(&season());
    let ids = |list: &[MatchHighlight]| {
        list.iter()
            .map(|h| h.fixture_id.clone())
            .collect::<Vec<_>>()
    };

    assert_eq!((league.completed_matches, league.total_goals), (6, 17));
    assert!((league.goals_per_match - 17.0 / 6.0).abs() < 1e-9);
    assert_eq!(ids(&league.biggest_wins), ["m4", "m5", "m1", "m3"]);
    assert_eq!(ids(&league.highest_scoring), ["m4", "m5", "m1", "m3", "m2"]);
    assert_eq!(league.highest_scoring[0].label, "b – a");
    assert_eq!(league.highest_scoring[0].score_line, "1 - 5");
}

#[test]
fn clubs_without_a_clean_sheet_are_not_listed() {
    let league = compute_league_stats(&data(vec![played(1, "a", "b", (1, 1))]));

    assert!(league.clean_sheet_leaders.is_empty());
}
