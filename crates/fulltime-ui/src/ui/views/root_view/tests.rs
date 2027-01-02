use std::sync::{Arc, Mutex};

use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use super::RootView;
use crate::data::theme::FullTimeTheme;
use crate::ui::activity::{self, ActivitySnapshot, Status};
use crate::ui::plugin_manager::{
    CompetitionSummary, FixtureSnapshot, FixtureStatusSnapshot, LeagueSummary, PluginManager,
    PluginManagerHandle, PluginSummary, StandingsSnapshot,
};
use crate::ui::views::competition_data::CompetitionData;

/// Serves competitions `a`, `b` and `broken` (which has no standings), each
/// with three matchdays of which the second is current, and logs which
/// competitions had standings fetched.
struct FakeManager {
    fetched: Arc<Mutex<Vec<String>>>,
}

impl PluginManager for FakeManager {
    fn list(&self) -> Vec<PluginSummary> {
        Vec::new()
    }

    fn set_enabled(&mut self, _id: &str, _enabled: bool) -> Result<(), String> {
        Ok(())
    }

    fn available_leagues(&self) -> Vec<LeagueSummary> {
        vec![LeagueSummary { plugin_id:    "fake".into(),
                             display_name: "Fake".into(), }]
    }

    fn competitions(&mut self, _plugin_id: &str) -> Vec<CompetitionSummary> {
        ["a", "b", "broken"].into_iter()
                            .map(|id| CompetitionSummary { id:   id.into(),
                                                           name: id.into(), })
                            .collect()
    }

    fn fetch_standings(&mut self, _plugin_id: &str, competition_id: &str)
                       -> Option<StandingsSnapshot> {
        if let Ok(mut fetched) = self.fetched.lock() {
            fetched.push(competition_id.into());
        }
        (competition_id != "broken").then(|| StandingsSnapshot { competition_name:
                                                                     competition_id.into(),
                                                                 rows:             Vec::new(), })
    }

    fn fetch_fixtures(&mut self, _plugin_id: &str, _competition_id: &str) -> Vec<FixtureSnapshot> {
        use FixtureStatusSnapshot::{Finished, Scheduled};
        (1..).zip([Finished, Scheduled, Scheduled])
             .map(|(day, status)| fixture(day, status))
             .collect()
    }

    fn fetch_results(&mut self, _plugin_id: &str, _competition_id: &str) -> Vec<FixtureSnapshot> {
        Vec::new()
    }
}

fn fixture(day: u8, status: FixtureStatusSnapshot) -> FixtureSnapshot {
    FixtureSnapshot { id: format!("m{day}"),
                      group: Some(format!("{day}. Spieltag")),
                      kickoff: format!("2026-08-{day:02}T15:30:00Z"),
                      home_team_id: "h".into(),
                      home_name: "Home".into(),
                      home_short_name: "H".into(),
                      away_team_id: "w".into(),
                      away_name: "Away".into(),
                      away_short_name: "W".into(),
                      venue: None,
                      status,
                      score: None }
}

/// A view whose startup fetch of competition `a` hasn't run yet.
fn setup(cx: &mut TestAppContext)
         -> (Entity<RootView>, &mut VisualTestContext, Arc<Mutex<Vec<String>>>) {
    let fetched = Arc::new(Mutex::new(Vec::new()));
    let manager = FakeManager { fetched: Arc::clone(&fetched), };
    cx.update(|cx| {
          gpui_kit::component::init(cx);
          cx.set_global(FullTimeTheme::default_theme());
          cx.set_global(PluginManagerHandle::new(manager));
          activity::install(cx);
      });
    let (view, cx) = cx.add_window_view(RootView::new);
    (view, cx, fetched)
}

fn snapshot(cx: &mut VisualTestContext) -> ActivitySnapshot {
    cx.update(|_, cx| activity::install(cx).read(cx).activity_snapshot())
}

fn shown(view: &Entity<RootView>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, _| view.competition_data.name().to_owned())
}

#[gpui_kit::test]
fn fetch_applies_data_and_settles_activity(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    cx.run_until_parked();

    assert_eq!(shown(&view, cx), "a");
    assert!(!view.read_with(cx, |view, _| view.is_loading()));
    let activity = snapshot(cx);
    assert_eq!(activity.in_progress_count, 0);
    assert_eq!(activity.entries[0].status, Status::Complete);
}

#[gpui_kit::test]
fn newer_selection_supersedes_the_fetch_in_flight(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    view.update(cx, |view, cx| {
            view.select_competition("b".into(), cx);
            assert!(view.is_loading());
        });
    cx.run_until_parked();

    assert_eq!(shown(&view, cx), "b");
    assert_eq!(snapshot(cx).in_progress_count, 0);
}

#[gpui_kit::test]
fn late_result_from_an_older_generation_is_discarded(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    cx.run_until_parked();
    view.update(cx, |view, cx| {
            let stale = view.fetch_generation;
            view.select_competition("b".into(), cx);
            view.apply_fetch(stale, CompetitionData::default(), cx);
            assert!(view.is_loading());
        });

    assert_eq!(snapshot(cx).in_progress_count, 1);
}

#[gpui_kit::test]
fn missing_standings_fail_the_activity(cx: &mut TestAppContext) {
    let (view, cx, fetched) = setup(cx);
    view.update(cx, |view, cx| view.select_competition("broken".into(), cx));
    cx.run_until_parked();

    assert!(matches!(snapshot(cx).entries[0].status, Status::Failed(_)));
    assert!(fetched.lock()
                   .is_ok_and(|fetched| fetched.contains(&"broken".into())));
}

fn selected(view: &Entity<RootView>, cx: &mut VisualTestContext) -> Option<usize> {
    view.read_with(cx, |view, _| view.selected_matchday_index)
}

#[gpui_kit::test]
fn matchday_stepper_moves_clamps_and_resets(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    cx.run_until_parked();

    // Default is the second matchday (index 1).
    for (delta, expected) in [(-1, 0), (-1, 0), (1, 1), (1, 2), (1, 2)] {
        view.update(cx, |view, cx| view.step_matchday(delta, cx));
        assert_eq!(selected(&view, cx), Some(expected));
    }
    view.update(cx, |view, cx| view.reset_matchday(cx));
    assert_eq!(selected(&view, cx), None);
}

#[gpui_kit::test]
fn switching_competition_clears_the_matchday_selection(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    cx.run_until_parked();
    view.update(cx, |view, cx| {
            view.step_matchday(1, cx);
            view.select_competition("b".into(), cx);
        });

    assert_eq!(selected(&view, cx), None);
}
