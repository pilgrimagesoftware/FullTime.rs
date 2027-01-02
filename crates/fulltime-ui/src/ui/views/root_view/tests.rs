use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use super::RootView;
use crate::data::preferences::test_dir::TestDir;
use crate::data::preferences::{PreferencesStore, UserPreferences};
use crate::data::theme::{FullTimeTheme, ThemeKey};
use crate::ui::actions::{REFRESH_KEY, bind_refresh_key};
use crate::ui::activity::{self, ActivitySnapshot, Status};
use crate::ui::app_state::AppScreen;
use crate::ui::plugin_manager::{
    CompetitionSummary, FixtureSnapshot, FixtureStatusSnapshot, LeagueSummary, PluginManager,
    PluginManagerHandle, PluginSummary, ScoreSnapshot, StandingsRowSnapshot, StandingsSnapshot,
};
use crate::ui::views::competition_data::CompetitionData;
use crate::util::init::saved_theme;

/// Serves competitions `a`, `b`, `broken` (which has no standings) and `flaky`
/// (which only succeeds once), each
/// with three matchdays of which the second is current, and logs which
/// competitions had standings fetched. Plugin `other` starts disabled.
struct FakeManager {
    fetched:  Arc<Mutex<Vec<String>>>,
    disabled: HashSet<String>,
}

impl PluginManager for FakeManager {
    fn list(&self) -> Vec<PluginSummary> {
        Vec::new()
    }

    fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<(), String> {
        if enabled {
            self.disabled.remove(id);
        }
        else {
            self.disabled.insert(id.into());
        }
        Ok(())
    }

    fn available_leagues(&self) -> Vec<LeagueSummary> {
        ["fake", "other"].into_iter()
                         .filter(|id| !self.disabled.contains(*id))
                         .map(|id| LeagueSummary { plugin_id:    id.into(),
                                                   display_name: id.into(), })
                         .collect()
    }

    fn competitions(&mut self, _plugin_id: &str) -> Vec<CompetitionSummary> {
        ["a", "b", "broken", "flaky"].into_iter()
                                     .map(|id| CompetitionSummary { id:   id.into(),
                                                                    name: id.into(), })
                                     .collect()
    }

    fn fetch_standings(&mut self, _plugin_id: &str, competition_id: &str)
                       -> Result<StandingsSnapshot, String> {
        if let Ok(mut fetched) = self.fetched.lock() {
            fetched.push(competition_id.into());
        }
        if competition_id == "broken" || self.is_down(competition_id) {
            return Err("boom".into());
        }
        Ok(StandingsSnapshot { competition_name: competition_id.into(),
                               rows:             Vec::new(), })
    }

    fn fetch_fixtures(&mut self, _plugin_id: &str, competition_id: &str)
                      -> Result<Vec<FixtureSnapshot>, String> {
        use FixtureStatusSnapshot::{Finished, Scheduled};
        if self.is_down(competition_id) {
            return Err("boom".into());
        }
        Ok((1..).zip([Finished, Scheduled, Scheduled])
                .map(|(day, status)| fixture(day, status))
                .collect())
    }

    fn fetch_results(&mut self, _plugin_id: &str, _competition_id: &str)
                     -> Result<Vec<FixtureSnapshot>, String> {
        Ok(Vec::new())
    }
}

impl FakeManager {
    fn is_down(&self, competition_id: &str) -> bool {
        competition_id == "flaky"
        && self.fetched
               .lock()
               .is_ok_and(|fetched| fetched.iter().filter(|id| *id == "flaky").count() > 1)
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
pub(super) fn setup(cx: &mut TestAppContext)
                    -> (Entity<RootView>, &mut VisualTestContext, Arc<Mutex<Vec<String>>>) {
    let fetched = Arc::new(Mutex::new(Vec::new()));
    let manager = FakeManager { fetched:  Arc::clone(&fetched),
                                disabled: HashSet::from(["other".into()]), };
    cx.update(|cx| {
          gpui_kit::component::init(cx);
          cx.set_global(FullTimeTheme::default_theme());
          cx.set_global(PluginManagerHandle::new(manager));
          activity::install(cx);
          bind_refresh_key(cx);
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
            view.apply_fetch(stale, CompetitionData::default(), None, cx);
            assert!(view.is_loading());
        });

    assert_eq!(snapshot(cx).in_progress_count, 1);
}

fn last_error(view: &Entity<RootView>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |view, _| {
            view.last_fetch_error.as_ref().map(ToString::to_string)
        })
}

#[gpui_kit::test]
fn partial_failure_keeps_data_and_records_the_error_until_retry(cx: &mut TestAppContext) {
    let (view, cx, fetched) = setup(cx);
    view.update(cx, |view, cx| view.select_competition("broken".into(), cx));
    cx.run_until_parked();

    assert_eq!(last_error(&view, cx).as_deref(), Some("boom"));
    assert_eq!(snapshot(cx).entries[0].status,
               Status::Failed("boom".into()));
    assert_eq!(view.read_with(cx, |view, _| view.competition_data.matches.len()),
               3);

    view.update(cx, |view, cx| view.refresh_competition(cx));
    assert_eq!(last_error(&view, cx), None);
    cx.run_until_parked();
    assert_eq!(fetched.lock().map(|fetched| fetched.len()).ok(), Some(3));
}

#[gpui_kit::test]
fn refresh_shortcut_fetches_once_and_is_ignored_while_loading(cx: &mut TestAppContext) {
    let (view, cx, fetched) = setup(cx);
    cx.run_until_parked();
    let generation = view.read_with(cx, |view, _| view.fetch_generation);

    cx.simulate_keystrokes(REFRESH_KEY);
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |view, _| view.fetch_generation),
               generation + 1);
    assert_eq!(fetched.lock().map(|fetched| fetched.len()).ok(), Some(2));

    view.update(cx, |view, cx| {
            view.refresh_competition(cx);
            view.refresh_competition(cx);
            assert_eq!(view.fetch_generation, generation + 2);
        });
}

#[gpui_kit::test]
fn failed_refresh_keeps_the_data_and_selections(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    view.update(cx, |view, cx| view.select_competition("flaky".into(), cx));
    cx.run_until_parked();
    let state = |view: &RootView| {
        (view.competition_data.name().to_owned(),
         view.competition_data.matches.len(),
         view.selected_team_id.clone(),
         view.selected_fixture_id.clone(),
         view.selected_matchday_index,
         view.history_open_rows.clone())
    };
    let before = view.update(cx, |view, cx| {
                         view.open_team("h".into(), cx);
                         view.open_match("m1".into(), cx);
                         view.step_matchday(1, cx);
                         view.set_history_rows(&[0], cx);
                         state(view)
                     });

    view.update(cx, |view, cx| {
            view.refresh_competition(cx);
            assert!(view.is_loading());
            assert_eq!(state(view), before);
        });
    cx.run_until_parked();

    assert_eq!(view.read_with(cx, |view, _| state(view)), before);
    assert_eq!(last_error(&view, cx).as_deref(), Some("boom"));
}

#[gpui_kit::test]
fn toggling_plugins_updates_the_selection_without_a_restart(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    cx.run_until_parked();
    let toggle = |id: &str, enabled, cx: &mut VisualTestContext| {
        view.update_in(cx, |view, window, cx| {
                view.set_plugin_enabled(id, enabled, window, cx);
                (view.selected_plugin_id.clone(),
                 view.is_loading(),
                 view.league_selector_fallback.is_some())
            })
    };

    // Another league appearing leaves the current one alone.
    assert_eq!(toggle("other", true, cx),
               (Some("fake".into()), false, false));
    // Losing the selected league moves to the remaining one.
    assert_eq!(toggle("fake", false, cx),
               (Some("other".into()), true, false));
    assert_eq!(toggle("other", false, cx), (None, false, true));
    cx.run_until_parked();
    assert_eq!(shown(&view, cx), "");
    assert_eq!(toggle("fake", true, cx), (Some("fake".into()), true, false));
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

#[gpui_kit::test]
fn all_fixtures_toggle_resets_on_team_and_competition_switch(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    cx.run_until_parked();
    let toggled = |view: &mut RootView, cx: &mut gpui_kit::Context<RootView>| {
        view.toggle_team_all_fixtures(cx);
        view.team_show_all_fixtures
    };

    view.update(cx, |view, cx| {
            assert!(toggled(view, cx));
            assert!(!toggled(view, cx));
            assert!(toggled(view, cx));
            view.open_team("h".into(), cx);
            assert!(!view.team_show_all_fixtures);

            assert!(toggled(view, cx));
            view.select_competition("b".into(), cx);
            assert!(!view.team_show_all_fixtures);
        });
}

#[gpui_kit::test]
fn team_screen_renders_derived_stats_and_the_full_schedule(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    cx.run_until_parked();
    let matches =
        (1..=6).map(|day| FixtureSnapshot { score: Some(ScoreSnapshot { home: 2, away: 0 }),
                                            ..fixture(day, FixtureStatusSnapshot::Finished) })
               .collect();
    let row = StandingsRowSnapshot { team_id:         "h".into(),
                                     team_name:       "Home".into(),
                                     team_short_name: "H".into(),
                                     rank:            1,
                                     played:          6,
                                     won:             6,
                                     drawn:           0,
                                     lost:            0,
                                     goals_for:       12,
                                     goals_against:   0,
                                     points:          18, };
    let standings = StandingsSnapshot { competition_name: "a".into(),
                                        rows:             vec![row], };

    view.update(cx, |view, cx| {
            let data = CompetitionData { standings: Some(standings),
                                         matches };
            view.apply_fetch(view.fetch_generation, data, None, cx);
            view.open_team("h".into(), cx);
        });
    cx.run_until_parked();
    view.update(cx, |view, cx| view.toggle_team_all_fixtures(cx));
    cx.run_until_parked();

    assert!(view.read_with(cx, |view, _| view.team_show_all_fixtures));
}

/// [`setup`] with a preferences store on `dir`, saved as `saved` beforehand.
fn setup_saved<'a>(cx: &'a mut TestAppContext, dir: &TestDir, saved: UserPreferences)
                   -> (Entity<RootView>, &'a mut VisualTestContext) {
    cx.update(|cx| {
          let mut store = PreferencesStore::load_from_file(dir.file());
          store.update(|preferences| *preferences = saved);
          cx.set_global(store);
      });
    let (view, cx, _) = setup(cx);
    (view, cx)
}

fn preferences(theme: ThemeKey, plugin: &str, competition: &str) -> UserPreferences {
    UserPreferences { theme,
                      selected_plugin_id: Some(plugin.into()),
                      selected_competition_id: Some(competition.into()) }
}

/// What a relaunch would read back.
fn on_disk(dir: &TestDir) -> UserPreferences {
    PreferencesStore::load_from_file(dir.file()).preferences()
                                                .clone()
}

fn selection(view: &Entity<RootView>, cx: &mut VisualTestContext)
             -> (Option<String>, Option<String>) {
    view.read_with(cx, |view, _| {
            (view.selected_plugin_id.clone(), view.selected_competition_id.clone())
        })
}

#[gpui_kit::test]
fn startup_restores_the_saved_theme_and_selection(cx: &mut TestAppContext) {
    let dir = TestDir::new();
    let (view, cx) = setup_saved(cx, &dir, preferences(ThemeKey::PitchNight, "fake", "b"));
    cx.run_until_parked();

    assert_eq!(cx.update(|_, cx| saved_theme(cx).key), ThemeKey::PitchNight);
    assert_eq!(selection(&view, cx),
               (Some("fake".into()), Some("b".into())));
    assert_eq!(shown(&view, cx), "b");
}

#[gpui_kit::test]
fn unavailable_saved_plugin_ignores_its_competition(cx: &mut TestAppContext) {
    let dir = TestDir::new();
    // `other` starts disabled; `b` also exists under `fake` but belongs to it.
    let (view, cx) = setup_saved(cx, &dir, preferences(ThemeKey::Pitch, "other", "b"));

    assert_eq!(selection(&view, cx),
               (Some("fake".into()), Some("a".into())));
}

#[gpui_kit::test]
fn unavailable_saved_competition_falls_back_to_the_first(cx: &mut TestAppContext) {
    let dir = TestDir::new();
    let (view, cx) = setup_saved(cx, &dir, preferences(ThemeKey::Pitch, "fake", "gone"));

    assert_eq!(selection(&view, cx),
               (Some("fake".into()), Some("a".into())));
}

#[gpui_kit::test]
fn theme_and_selection_changes_are_saved(cx: &mut TestAppContext) {
    let dir = TestDir::new();
    let (view, cx) = setup_saved(cx, &dir, UserPreferences::default());
    assert_eq!(on_disk(&dir), preferences(ThemeKey::Pitch, "fake", "a"));

    view.update(cx, |view, cx| {
            view.toggle_theme(cx);
            view.select_competition("b".into(), cx);
        });
    assert_eq!(on_disk(&dir),
               preferences(ThemeKey::PitchNight, "fake", "b"));

    view.update_in(cx, |view, window, cx| {
            view.set_plugin_enabled("other", true, window, cx);
            view.select_league("other".into(), window, cx);
        });
    assert_eq!(on_disk(&dir),
               preferences(ThemeKey::PitchNight, "other", "a"));

    view.update_in(cx, |view, window, cx| {
            view.set_plugin_enabled("other", false, window, cx);
            view.set_plugin_enabled("fake", false, window, cx);
        });
    assert_eq!(on_disk(&dir),
               UserPreferences { theme: ThemeKey::PitchNight,
                                 ..UserPreferences::default() });
}

#[gpui_kit::test]
fn stats_replaces_player_in_the_nav_and_renders(cx: &mut TestAppContext) {
    assert!(AppScreen::PRIMARY_NAV.contains(&AppScreen::Stats));
    assert!(!AppScreen::PRIMARY_NAV.contains(&AppScreen::Player));

    let (view, cx, _) = setup(cx);
    // Loading, then the empty state: no fetched match has a score.
    view.update(cx, |view, cx| view.set_screen(AppScreen::Stats, cx));
    cx.run_until_parked();

    let finished = FixtureSnapshot { score: Some(ScoreSnapshot { home: 2, away: 0 }),
                                     ..fixture(1, FixtureStatusSnapshot::Finished) };
    view.update(cx, |view, cx| {
            let data = CompetitionData { standings: None,
                                         matches:   vec![finished], };
            view.apply_fetch(view.fetch_generation, data, None, cx);
        });
    cx.run_until_parked();

    assert!(view.read_with(cx, |view, _| view.active_screen == AppScreen::Stats));
}
