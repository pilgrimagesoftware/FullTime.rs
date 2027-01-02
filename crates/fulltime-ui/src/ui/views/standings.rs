//! Standings screen: hero band + two-column body (standings table, matchday
//! rail, top-scorers shell). The table and rail render the selected
//! competition's fetched data, falling back to mockup content without it. The
//! plugin schema has no players, so with live data the top-scorers panel says
//! so.

use gpui_kit::component::group_box::{GroupBox, GroupBoxVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, div, px};
use rust_i18n::t;

use crate::data::theme::{ColorTokens, FullTimeTheme, ZoneColors, zone_colors};
use crate::ui::app_state::AppScreen;
use crate::ui::views::club_table::{ClubRow, ClubTableState, render_club_table};
use crate::ui::views::competition_data::CompetitionData;
use crate::ui::views::components::form_dots::FormResult;
use crate::ui::views::components::hero::render_hero;
use crate::ui::views::components::legend::render_legend_item;
use crate::ui::views::components::matchday_rail::render_matchday_rail;
use crate::ui::views::root_view::RootView;

/// The standings rows: the competition's, or the mockup table without data.
pub fn standings_rows(data: &CompetitionData) -> Vec<ClubRow> {
    match &data.standings {
        Some(standings) => standings.rows
                                    .iter()
                                    .map(|row| ClubRow::standing(row, &data.matches))
                                    .collect(),
        None => placeholder_table(),
    }
}

fn placeholder_table() -> Vec<ClubRow> {
    use FormResult::{Draw, Loss, Win};
    vec![ClubRow { team_id:       None,
                   position:      1,
                   club:          "FC Placeholder".to_owned(),
                   badge:         "FC".to_owned(),
                   played:        12,
                   won:           9,
                   drawn:         2,
                   lost:          1,
                   goals_for:     28,
                   goals_against: 10,
                   points:        29,
                   form:          vec![Win, Win, Draw, Win, Win], },
         ClubRow { team_id:       None,
                   position:      2,
                   club:          "Athletic Sample".to_owned(),
                   badge:         "At".to_owned(),
                   played:        12,
                   won:           8,
                   drawn:         3,
                   lost:          1,
                   goals_for:     24,
                   goals_against: 12,
                   points:        27,
                   form:          vec![Win, Draw, Win, Win, Loss], },
         ClubRow { team_id:       None,
                   position:      3,
                   club:          "Union Mockup".to_owned(),
                   badge:         "Un".to_owned(),
                   played:        12,
                   won:           7,
                   drawn:         2,
                   lost:          3,
                   goals_for:     20,
                   goals_against: 15,
                   points:        23,
                   form:          vec![Loss, Win, Win, Draw, Win], },
         ClubRow { team_id:       None,
                   position:      4,
                   club:          "SC Fixture".to_owned(),
                   badge:         "SC".to_owned(),
                   played:        12,
                   won:           5,
                   drawn:         4,
                   lost:          3,
                   goals_for:     18,
                   goals_against: 16,
                   points:        19,
                   form:          vec![Draw, Draw, Win, Loss, Win], },
         ClubRow { team_id:       None,
                   position:      5,
                   club:          "VfL Dataless".to_owned(),
                   badge:         "Vf".to_owned(),
                   played:        12,
                   won:           2,
                   drawn:         3,
                   lost:          7,
                   goals_for:     11,
                   goals_against: 24,
                   points:        9,
                   form:          vec![Loss, Loss, Draw, Loss, Win], },]
}

/// Renders the Standings screen. `matchday` is the stepper's selection.
pub fn render_standings_screen(colors: &ColorTokens, data: &CompetitionData,
                               matchday: Option<usize>, table: &Entity<ClubTableState>,
                               cx: &mut Context<RootView>)
                               -> AnyElement {
    let zones = zone_colors(cx.global::<FullTimeTheme>().key);

    let (eyebrow, season_label) = match &data.standings {
        // The competition name (e.g. "1. Fußball-Bundesliga 2026/2027") already
        // includes the season, so there's nothing distinct left to show in the
        // season-label pill for real data.
        Some(standings) => (standings.competition_name.clone(), String::new()),
        None => (t!("standings.no_league").to_string(), "2025/26".to_owned()),
    };
    let club_count = table.read(cx).delegate().rows().len();
    let has_live_data = data.standings.is_some() || !data.matches.is_empty();

    div().flex()
         .flex_col()
         .gap(px(20.0))
         .child(render_hero(eyebrow,
                            AppScreen::Standings.label(),
                            div().flex()
                                 .items_center()
                                 .gap(px(12.0))
                                 .child(div().text_size(px(12.0))
                                             .text_color(colors.text_tertiary)
                                             .child(season_label))
                                 .child(div().px(px(10.0))
                                             .py(px(4.0))
                                             .rounded_full()
                                             .bg(colors.surface)
                                             .border_1()
                                             .border_color(colors.border)
                                             .text_size(px(12.0))
                                             .child(t!("standings.clubs", count = club_count)
                                                        .to_string())),
                            cx))
         .child(div().flex()
                     .gap(px(20.0))
                     .child(render_standings_table_panel(&zones, table, cx))
                     .child(div().flex()
                                 .flex_col()
                                 .gap(px(20.0))
                                 .w(px(300.0))
                                 .flex_none()
                                 .child(render_matchday_rail(colors, &data.matches, matchday, cx))
                                 .child(render_top_scorers(colors, has_live_data, cx))))
         .into_any_element()
}

fn render_standings_table_panel(zones: &ZoneColors, table: &Entity<ClubTableState>,
                                cx: &mut Context<RootView>)
                                -> impl IntoElement + use<> {
    div().flex_1()
         .min_w(px(0.0))
         .flex()
         .flex_col()
         .gap(px(12.0))
         .child(render_club_table(table, cx))
         .child(div().flex()
                     .gap(px(16.0))
                     .child(render_legend_item(zones.ucl,
                                               t!("standings.champions_league").to_string(),
                                               cx))
                     .child(render_legend_item(zones.uel,
                                               t!("standings.europa_league").to_string(),
                                               cx))
                     .child(render_legend_item(zones.relegation,
                                               t!("standings.relegation").to_string(),
                                               cx)))
}

/// Bordered, rounded card container via
/// `gpui_kit::component::group_box::GroupBox`, overriding its content
/// background/radius/gap defaults to match this app's `surface`/`radius.base`
/// tokens and `px(12.0)` child gap (`GroupBox::Outline` gives a matching 1px
/// border and `px(16.0)` padding, but no background, a 6px radius, and a 16px
/// rather than 12px gap between children).
pub fn card_group_box(cx: &App) -> GroupBox {
    let theme = cx.global::<FullTimeTheme>();
    let mut content_style = div().bg(theme.colors.surface)
                                 .rounded(theme.radius.base)
                                 .gap(px(12.0));

    GroupBox::new().outline()
                   .content_style(content_style.style().clone())
}

fn render_top_scorers(colors: &ColorTokens, has_live_data: bool, cx: &App)
                      -> impl IntoElement + use<> {
    let card = card_group_box(cx).child(div().text_size(px(14.5))
                                             .font_weight(gpui_kit::FontWeight::BOLD)
                                             .child(t!("standings.top_scorers").to_string()));

    if has_live_data {
        card.child(div().text_size(px(12.0))
                        .text_color(colors.text_secondary)
                        .child(t!("standings.top_scorers_unsupported").to_string()))
    }
    else {
        card.children((1..=5).map(|i| render_top_scorer_row(colors, i)))
    }
}

fn render_top_scorer_row(colors: &ColorTokens, i: u8) -> impl IntoElement {
    div().flex()
         .items_center()
         .justify_between()
         .py(px(4.0))
         .text_size(px(12.0))
         .text_color(colors.text_secondary)
         .child(format!("{i}. Player {i}"))
         .child(t!("standings.goals", count = 20 - i).to_string())
}
