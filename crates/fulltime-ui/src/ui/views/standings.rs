//! Standings screen: hero band + two-column body (standings table, matchday
//! rail, top-scorers shell). The table and rail render the selected
//! competition's fetched data, falling back to mockup content without it. The
//! top-scorers panel is always a mockup: the plugin schema has no players. The
//! results grid is a CSS-grid-based table (structured rows/columns, not one-off
//! flexbox rows) rather than a virtualized `DataTable`, which proved
//! unreliable for this small, static row set.

use gpui_kit::component::group_box::{GroupBox, GroupBoxVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Hsla, div, px};
use rust_i18n::t;

use crate::data::theme::{ColorTokens, FullTimeTheme, ZoneColors, zone_colors};
use crate::ui::app_state::{AppScreen, MatchStatus};
use crate::ui::plugin_manager::{FixtureSnapshot, StandingsRowSnapshot};
use crate::ui::views::competition_data::{
    CompetitionData, matchday_rail_fixtures, team_recent_form,
};
use crate::ui::views::components::fixture::{render_fixture_row, render_match_status, team_avatar};
use crate::ui::views::components::form_dots::{FormResult, render_form_dots};
use crate::ui::views::components::hero::render_hero;
use crate::ui::views::components::legend::render_legend_item;
use crate::ui::views::root_view::RootView;

/// Fixtures listed in the matchday rail.
const RAIL_FIXTURE_LIMIT: usize = 4;

/// One rendered standings row, from either the mockup table or a real
/// [`StandingsRowSnapshot`].
struct DisplayRow {
    /// `None` for mockup rows, which can't be opened.
    team_id: Option<String>,
    rank:    u16,
    club:    String,
    badge:   String,
    p:       u16,
    w:       u16,
    d:       u16,
    l:       u16,
    gf:      u16,
    ga:      u16,
    pts:     u16,
    form:    Vec<FormResult>,
}

impl DisplayRow {
    fn new(row: &StandingsRowSnapshot, matches: &[FixtureSnapshot]) -> Self {
        Self { team_id: Some(row.team_id.clone()),
               rank:    row.rank,
               club:    row.team_name.clone(),
               badge:   row.team_short_name.clone(),
               p:       row.played,
               w:       row.won,
               d:       row.drawn,
               l:       row.lost,
               gf:      row.goals_for,
               ga:      row.goals_against,
               pts:     row.points,
               form:    team_recent_form(matches, &row.team_id), }
    }
}

fn placeholder_table() -> Vec<DisplayRow> {
    use FormResult::{Draw, Loss, Win};
    vec![DisplayRow { team_id: None,
                      rank:    1,
                      club:    "FC Placeholder".to_owned(),
                      badge:   "FC".to_owned(),
                      p:       12,
                      w:       9,
                      d:       2,
                      l:       1,
                      gf:      28,
                      ga:      10,
                      pts:     29,
                      form:    vec![Win, Win, Draw, Win, Win], },
         DisplayRow { team_id: None,
                      rank:    2,
                      club:    "Athletic Sample".to_owned(),
                      badge:   "At".to_owned(),
                      p:       12,
                      w:       8,
                      d:       3,
                      l:       1,
                      gf:      24,
                      ga:      12,
                      pts:     27,
                      form:    vec![Win, Draw, Win, Win, Loss], },
         DisplayRow { team_id: None,
                      rank:    3,
                      club:    "Union Mockup".to_owned(),
                      badge:   "Un".to_owned(),
                      p:       12,
                      w:       7,
                      d:       2,
                      l:       3,
                      gf:      20,
                      ga:      15,
                      pts:     23,
                      form:    vec![Loss, Win, Win, Draw, Win], },
         DisplayRow { team_id: None,
                      rank:    4,
                      club:    "SC Fixture".to_owned(),
                      badge:   "SC".to_owned(),
                      p:       12,
                      w:       5,
                      d:       4,
                      l:       3,
                      gf:      18,
                      ga:      16,
                      pts:     19,
                      form:    vec![Draw, Draw, Win, Loss, Win], },
         DisplayRow { team_id: None,
                      rank:    5,
                      club:    "VfL Dataless".to_owned(),
                      badge:   "Vf".to_owned(),
                      p:       12,
                      w:       2,
                      d:       3,
                      l:       7,
                      gf:      11,
                      ga:      24,
                      pts:     9,
                      form:    vec![Loss, Loss, Draw, Loss, Win], },]
}

const STANDINGS_HEADERS: &[&str] =
    &["#", "Club", "P", "W", "D", "L", "GF", "GA", "GD", "Pts", "Form"];

/// Renders the Standings screen (the matchday stepper/season pill are static
/// placeholders).
pub fn render_standings_screen(colors: &ColorTokens, data: &CompetitionData,
                               cx: &mut Context<RootView>)
                               -> AnyElement {
    let zones = zone_colors(cx.global::<FullTimeTheme>().key);

    let (eyebrow, season_label, rows): (String, String, Vec<DisplayRow>) = match &data.standings {
        // The competition name (e.g. "1. Fußball-Bundesliga 2026/2027") already
        // includes the season, so there's nothing distinct left to show in the
        // season-label pill for real data.
        Some(standings) => (standings.competition_name.clone(),
                            String::new(),
                            standings.rows
                                     .iter()
                                     .map(|row| DisplayRow::new(row, &data.matches))
                                     .collect()),
        None => (t!("standings.no_league").to_string(), "2025/26".to_owned(), placeholder_table()),
    };
    let club_count = rows.len();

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
                     .child(render_standings_table_panel(colors, &zones, rows, cx))
                     .child(div().flex()
                                 .flex_col()
                                 .gap(px(20.0))
                                 .w(px(300.0))
                                 .flex_none()
                                 .child(render_matchday_rail(colors, &data.matches, cx))
                                 .child(render_top_scorers(colors, cx))))
         .into_any_element()
}

fn render_standings_table_panel(colors: &ColorTokens, zones: &ZoneColors, rows: Vec<DisplayRow>,
                                cx: &mut Context<RootView>)
                                -> impl IntoElement + use<> {
    div().flex_1()
         .flex()
         .flex_col()
         .gap(px(12.0))
         .child(render_standings_grid(colors, zones, rows, cx))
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

fn render_standings_grid(colors: &ColorTokens, zones: &ZoneColors, rows: Vec<DisplayRow>,
                         cx: &mut Context<RootView>)
                         -> impl IntoElement + use<> {
    let header_cells = STANDINGS_HEADERS.iter().map(|label| {
                                                   div().px(px(8.0))
                                                        .py(px(6.0))
                                                        .bg(colors.surface_alt)
                                                        .text_size(px(11.0))
                                                        .text_color(colors.text_tertiary)
                                                        .child(*label)
                                                        .into_any_element()
                                               });

    let mut body_cells = Vec::with_capacity(rows.len() * STANDINGS_HEADERS.len());
    for (ix, row) in rows.into_iter().enumerate() {
        let zone_bg = match row.rank {
            1..=4 => Some(zones.ucl),
            5 => Some(zones.uel),
            16..=20 => Some(zones.relegation),
            _ => None,
        };
        let bg = zone_bg.unwrap_or(colors.surface);
        let gd = format!("{:+}", row.gf as i32 - row.ga as i32);

        body_cells.push(grid_cell(bg, colors.text_primary, row.rank.to_string()));
        body_cells.push(club_cell(colors, bg, ix, &row, cx));
        body_cells.push(grid_cell(bg, colors.text_primary, row.p.to_string()));
        body_cells.push(grid_cell(bg, colors.text_primary, row.w.to_string()));
        body_cells.push(grid_cell(bg, colors.text_primary, row.d.to_string()));
        body_cells.push(grid_cell(bg, colors.text_primary, row.l.to_string()));
        body_cells.push(grid_cell(bg, colors.text_primary, row.gf.to_string()));
        body_cells.push(grid_cell(bg, colors.text_primary, row.ga.to_string()));
        body_cells.push(grid_cell(bg, colors.text_primary, gd));
        body_cells.push(grid_cell(bg, colors.text_primary, row.pts.to_string()));
        body_cells.push(div().px(px(8.0))
                             .py(px(6.0))
                             .bg(bg)
                             .child(render_form_dots(&row.form))
                             .into_any_element());
    }

    div().grid()
         .grid_cols(STANDINGS_HEADERS.len() as u16)
         .rounded(px(16.0))
         .border_1()
         .border_color(colors.border)
         .overflow_hidden()
         .children(header_cells)
         .children(body_cells)
}

fn grid_cell(bg: Hsla, text_color: Hsla, value: String) -> AnyElement {
    div().px(px(8.0))
         .py(px(6.0))
         .bg(bg)
         .text_color(text_color)
         .text_size(px(13.0))
         .child(value)
         .into_any_element()
}

/// The Club column cell; real clubs open the Team screen.
fn club_cell(colors: &ColorTokens, bg: Hsla, ix: usize, row: &DisplayRow,
             cx: &mut Context<RootView>)
             -> AnyElement {
    let team_id = row.team_id.clone();

    div().id(("club", ix))
         .flex()
         .items_center()
         .gap(px(6.0))
         .px(px(8.0))
         .py(px(6.0))
         .bg(bg)
         .text_color(colors.text_primary)
         .text_size(px(13.0))
         .child(team_avatar(colors, &row.badge, 20.0))
         .child(row.club.clone())
         .when_some(team_id, |this, team_id| {
             this.cursor_pointer()
                 .on_click(cx.listener(move |this, _event, _window, cx| {
                                 this.open_team(team_id.clone(), cx);
                             }))
         })
         .into_any_element()
}

fn render_matchday_rail(colors: &ColorTokens, matches: &[FixtureSnapshot],
                        cx: &mut Context<RootView>)
                        -> impl IntoElement + use<> {
    let fixtures: Vec<AnyElement> = if matches.is_empty() {
        (1..=4).map(placeholder_fixture).collect()
    }
    else {
        matchday_rail_fixtures(matches, RAIL_FIXTURE_LIMIT).into_iter()
                                                           .map(|f| {
                                                               render_fixture_row(colors, "rail",
                                                                                  f, cx)
                                                           })
                                                           .collect()
    };
    let schedule_link = div().id("full-schedule")
                             .cursor_pointer()
                             .text_size(px(12.0))
                             .text_color(colors.accent)
                             .child(t!("standings.full_schedule").to_string())
                             .on_click(cx.listener(|this, _event, _window, cx| {
                                             this.set_screen(AppScreen::History, cx);
                                         }));

    card_group_box(cx).child(div().text_size(px(14.5))
                                  .font_weight(gpui_kit::FontWeight::BOLD)
                                  .child(t!("standings.matchday").to_string()))
                      .children(fixtures)
                      .child(schedule_link)
}

/// Bordered, rounded card container via
/// `gpui_kit::component::group_box::GroupBox`, overriding its content
/// background/radius/gap defaults to match this app's `surface`/`radius.base`
/// tokens and `px(12.0)` child gap (`GroupBox::Outline` gives a matching 1px
/// border and `px(16.0)` padding, but no background, a 6px radius, and a 16px
/// rather than 12px gap between children).
fn card_group_box(cx: &App) -> GroupBox {
    let theme = cx.global::<FullTimeTheme>();
    let mut content_style = div().bg(theme.colors.surface)
                                 .rounded(theme.radius.base)
                                 .gap(px(12.0));

    GroupBox::new().outline()
                   .content_style(content_style.style().clone())
}

fn placeholder_fixture(i: u8) -> AnyElement {
    let (status, label) = match i {
        1 => (MatchStatus::Live, t!("fixture.live").to_string()),
        2 => (MatchStatus::FullTime, t!("fixture.full_time").to_string()),
        _ => (MatchStatus::Scheduled, "20:30".to_owned()),
    };

    div().flex()
         .items_center()
         .justify_between()
         .py(px(6.0))
         .child(div().text_size(px(12.0)).child(format!("Fixture {i}")))
         .child(render_match_status(status, label))
         .into_any_element()
}

fn render_top_scorers(colors: &ColorTokens, cx: &App) -> impl IntoElement + use<> {
    card_group_box(cx).child(div().text_size(px(14.5))
                                  .font_weight(gpui_kit::FontWeight::BOLD)
                                  .child(t!("standings.top_scorers").to_string()))
                      .children((1..=5).map(|i| render_top_scorer_row(colors, i)))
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
