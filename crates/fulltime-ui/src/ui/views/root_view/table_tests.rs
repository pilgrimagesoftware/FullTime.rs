//! GPUI tests of the Standings and Form `DataTable`s.

use gpui_kit::component::table::{ColumnSort, TableDelegate as _};
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext};

use super::RootView;
use crate::data::theme::FullTimeTheme;
use crate::ui::app_state::AppScreen;
use crate::ui::plugin_manager::{
    FixtureSnapshot, FixtureStatusSnapshot, ScoreSnapshot, StandingsRowSnapshot, StandingsSnapshot,
};
use crate::ui::views::club_table::ClubTableState;
use crate::ui::views::competition_data::CompetitionData;

fn setup(cx: &mut TestAppContext) -> (Entity<RootView>, &mut VisualTestContext) {
    cx.update(|cx| {
          gpui_kit::component::init(cx);
          cx.set_global(FullTimeTheme::default_theme());
      });
    let (view, cx) = cx.add_window_view(RootView::new);
    cx.run_until_parked();
    (view, cx)
}

fn standing(rank: u16, id: &str, name: &str, points: u16) -> StandingsRowSnapshot {
    StandingsRowSnapshot { team_id: id.into(),
                           team_name: name.into(),
                           team_short_name: id.into(),
                           rank,
                           played: 1,
                           won: 0,
                           drawn: 0,
                           lost: 0,
                           goals_for: 0,
                           goals_against: 0,
                           points }
}

/// Two clubs, ranked Zulu then Alpha, and one finished match between them.
fn data() -> CompetitionData {
    let finished = FixtureSnapshot { id:              "m1".into(),
                                     group:           None,
                                     kickoff:         "2026-08-01T15:30:00Z".into(),
                                     home_team_id:    "z".into(),
                                     home_name:       "Zulu".into(),
                                     home_short_name: "Z".into(),
                                     away_team_id:    "a".into(),
                                     away_name:       "Alpha".into(),
                                     away_short_name: "A".into(),
                                     venue:           None,
                                     status:          FixtureStatusSnapshot::Finished,
                                     score:           Some(ScoreSnapshot { home: 2, away: 0 }), };
    let rows = vec![standing(1, "z", "Zulu", 3), standing(2, "a", "Alpha", 0)];

    CompetitionData { standings: Some(StandingsSnapshot { competition_name: "Test".into(),
                                                          rows }),
                      matches:   vec![finished], }
}

fn load(view: &Entity<RootView>, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| {
            view.apply_fetch(view.fetch_generation, data(), None, cx);
        });
    cx.run_until_parked();
}

fn standings(view: &Entity<RootView>, cx: &mut VisualTestContext) -> Entity<ClubTableState> {
    view.read_with(cx, |view, _| view.standings_table.clone())
}

fn clubs(table: &Entity<ClubTableState>, cx: &mut VisualTestContext) -> Vec<String> {
    table.read_with(cx, |table, _| {
             table.delegate()
                  .rows()
                  .iter()
                  .map(|row| row.club.clone())
                  .collect()
         })
}

fn sort(table: &Entity<ClubTableState>, key: &str, sort: ColumnSort, cx: &mut VisualTestContext) {
    table.update_in(cx, |table, window, cx| {
             let col_ix =
                 (0..table.delegate().columns_count(cx)).find(|ix| {
                                                            table.delegate().column(*ix, cx).key
                                                            == key
                                                        });
             assert!(col_ix.is_some(), "no column {key}");
             if let Some(col_ix) = col_ix {
                 table.delegate_mut().perform_sort(col_ix, sort, window, cx);
             }
         });
}

fn screen(view: &Entity<RootView>, cx: &mut VisualTestContext) -> (AppScreen, Option<String>) {
    view.read_with(cx, |view, _| {
            (view.active_screen, view.selected_team_id.clone())
        })
}

fn click(selector: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(selector);
    assert!(bounds.is_some(), "{selector} is not painted");
    if let Some(bounds) = bounds {
        cx.simulate_click(bounds.center(), Modifiers::default());
        cx.run_until_parked();
    }
}

#[gpui_kit::test]
fn rows_paint_on_first_open_without_a_resize(cx: &mut TestAppContext) {
    let (_view, cx) = setup(cx);

    for selector in ["standings-club-0", "standings-club-4"] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
}

#[gpui_kit::test]
fn new_data_repaints_the_rows(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    load(&view, cx);

    assert!(cx.debug_bounds("standings-club-1").is_some());
    assert!(cx.debug_bounds("standings-club-2").is_none());
}

#[gpui_kit::test]
fn tables_define_their_columns(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let form = view.read_with(cx, |view, _| view.form_table.clone());
    let keys = |table: &Entity<ClubTableState>, cx: &mut VisualTestContext| {
        table.read_with(cx, |table, cx| {
                 (0..table.delegate().columns_count(cx)).map(|ix| {
                                                            table.delegate()
                                                                 .column(ix, cx)
                                                                 .key
                                                                 .to_string()
                                                        })
                                                        .collect::<Vec<_>>()
             })
    };

    assert_eq!(keys(&standings(&view, cx), cx),
               ["position",
                "club",
                "played",
                "won",
                "drawn",
                "lost",
                "goals_for",
                "goals_against",
                "goal_difference",
                "points",
                "form"]);
    assert_eq!(keys(&form, cx),
               ["position", "club", "form", "goal_difference", "points"]);
}

#[gpui_kit::test]
fn columns_sort_by_text_and_number_and_survive_new_data(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    load(&view, cx);
    let table = standings(&view, cx);
    assert_eq!(clubs(&table, cx), ["Zulu", "Alpha"]);

    sort(&table, "points", ColumnSort::Ascending, cx);
    assert_eq!(clubs(&table, cx), ["Alpha", "Zulu"]);
    sort(&table, "points", ColumnSort::Default, cx);
    assert_eq!(clubs(&table, cx), ["Zulu", "Alpha"]);
    sort(&table, "club", ColumnSort::Ascending, cx);
    load(&view, cx);
    assert_eq!(clubs(&table, cx), ["Alpha", "Zulu"]);
}

#[gpui_kit::test]
fn clicking_a_club_opens_its_team_and_keeps_refresh_focus(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    load(&view, cx);

    click("standings-club-1", cx);

    assert_eq!(screen(&view, cx), (AppScreen::Team, Some("a".into())));
    let focused = view.update_in(cx, |view, window, _| view.focus_handle.is_focused(window));
    assert!(focused);
}

#[gpui_kit::test]
fn placeholder_rows_do_not_navigate(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);

    click("standings-club-0", cx);

    assert_eq!(screen(&view, cx), (AppScreen::Standings, None));
}

#[gpui_kit::test]
fn arrow_keys_select_and_enter_opens_the_team(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    load(&view, cx);
    let table = standings(&view, cx);
    cx.update(|window, cx| {
          use gpui_kit::Focusable as _;
          window.focus(&table.focus_handle(cx), cx);
      });

    cx.simulate_keystrokes("down down");
    assert_eq!(screen(&view, cx), (AppScreen::Standings, None));
    cx.simulate_keystrokes("enter");

    assert_eq!(screen(&view, cx), (AppScreen::Team, Some("a".into())));
}

#[gpui_kit::test]
fn form_table_paints_and_opens_the_team(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    load(&view, cx);
    view.update(cx, |view, cx| view.set_screen(AppScreen::Stats, cx));
    cx.run_until_parked();

    click("form-club-0", cx);

    assert_eq!(screen(&view, cx), (AppScreen::Team, Some("z".into())));
}

#[gpui_kit::test]
fn auto_fitted_widths_survive_new_data(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    load(&view, cx);
    let table = standings(&view, cx);
    let fitted = table.update_in(cx, |table, window, cx| {
                          assert!(table.fit_col(1, window, cx));
                          table.col_width(1)
                      });
    cx.run_until_parked();

    load(&view, cx);

    assert_eq!(table.read_with(cx, |table, _| table.col_width(1)), fitted);
}
