//! League Stats screen: season totals, the last-five form table, club
//! leaderboards and match highlights derived from the fetched competition.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, ElementId, SharedString, Stateful, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::app_state::AppScreen;
use crate::ui::views::competition_data::CompetitionData;
use crate::ui::views::competition_stats::{
    FormTableRow, LeagueStats, MatchHighlight, TeamMetric, compute_league_stats,
};
use crate::ui::views::components::fixture::team_avatar;
use crate::ui::views::components::form_dots::render_form_dots;
use crate::ui::views::components::hero::render_hero;
use crate::ui::views::components::stat_grid::{StatCell, render_stat_grid};
use crate::ui::views::root_view::RootView;

/// Renders the League Stats screen, or an empty state until a match of the
/// competition has finished.
pub fn render_stats_screen(colors: &ColorTokens, data: &CompetitionData,
                           cx: &mut Context<RootView>)
                           -> AnyElement {
    let stats = compute_league_stats(data);
    let eyebrow = match data.name() {
        "" => t!("standings.no_league").to_string(),
        name => name.to_owned(),
    };
    let screen = div().flex()
                      .flex_col()
                      .gap(px(20.0))
                      .child(render_hero(eyebrow, AppScreen::Stats.label(), div(), cx));

    if stats.completed_matches == 0 {
        return screen.child(card(colors).child(muted(colors, t!("stats.empty").to_string())))
                     .into_any_element();
    }

    screen.child(render_stat_grid(&summary_cells(&stats), cx))
          .child(render_form_table(colors, &stats.form_table, cx))
          .child(div().flex()
                      .gap(px(12.0))
                      .child(render_leaders(colors, "top_attack", &stats.top_attack, cx))
                      .child(render_leaders(colors, "best_defense", &stats.best_defense, cx))
                      .child(render_leaders(colors,
                                            "clean_sheets",
                                            &stats.clean_sheet_leaders,
                                            cx)))
          .child(div().flex()
                      .gap(px(12.0))
                      .child(render_highlights(colors, "biggest_wins", &stats.biggest_wins, cx))
                      .child(render_highlights(colors,
                                               "highest_scoring",
                                               &stats.highest_scoring,
                                               cx)))
          .into_any_element()
}

fn summary_cells(stats: &LeagueStats) -> [StatCell; 3] {
    [(stats.completed_matches.to_string(), "completed_matches"),
     (stats.total_goals.to_string(), "total_goals"),
     (format!("{:.2}", stats.goals_per_match), "goals_per_match")].map(|(value, label)| {
        StatCell::new(value, t!(format!("stats.{label}")).to_string())
    })
}

fn card(colors: &ColorTokens) -> Div {
    div().flex()
         .flex_col()
         .flex_1()
         .min_w(px(0.0))
         .gap(px(4.0))
         .p(px(16.0))
         .rounded(px(16.0))
         .bg(colors.surface)
         .border_1()
         .border_color(colors.border)
}

/// A card headed by the `stats.{key}` string.
fn titled_card(colors: &ColorTokens, key: &str) -> Div {
    card(colors).child(div().font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(colors.text_primary)
                            .child(t!(format!("stats.{key}")).to_string()))
}

fn muted(colors: &ColorTokens, text: String) -> Div {
    div().text_size(px(12.0))
         .text_color(colors.text_tertiary)
         .child(text)
}

/// A clickable list row inside a card.
fn row(colors: &ColorTokens, id: impl Into<ElementId>) -> Stateful<Div> {
    let hover = colors.surface_alt;

    div().id(id)
         .flex()
         .items_center()
         .gap(px(8.0))
         .py(px(4.0))
         .text_size(px(13.0))
         .text_color(colors.text_primary)
         .cursor_pointer()
         .hover(move |style| style.bg(hover))
}

fn club(colors: &ColorTokens, short_name: &str, name: &str) -> Div {
    div().flex()
         .flex_1()
         .min_w(px(0.0))
         .items_center()
         .gap(px(6.0))
         .child(team_avatar(colors, short_name, 20.0))
         .child(SharedString::from(name.to_owned()))
}

fn render_form_table(colors: &ColorTokens, table: &[FormTableRow], cx: &mut Context<RootView>)
                     -> impl IntoElement + use<> {
    let rows: Vec<_> = table.iter()
                            .enumerate()
                            .map(|(ix, entry)| {
                                let team_id = entry.team_id.clone();
                                let difference =
                                    i32::from(entry.goals_for) - i32::from(entry.goals_against);

                                row(colors, ("stats-form", ix))
                     .on_click(cx.listener(move |this, _event, _window, cx| {
                                     this.open_team(team_id.clone(), cx);
                                 }))
                     .child(div().w(px(24.0)).child((ix + 1).to_string()))
                     .child(club(colors, &entry.team_short_name, &entry.team_name))
                     .child(div().w(px(64.0)).child(render_form_dots(&entry.form)))
                     .child(div().w(px(40.0)).child(format!("{difference:+}")))
                     .child(div().w(px(40.0))
                                 .font_weight(gpui_kit::FontWeight::BOLD)
                                 .child(entry.points.to_string()))
                            })
                            .collect();
    let header = div().flex()
                      .gap(px(8.0))
                      .child(div().w(px(24.0)).child(muted(colors, "#".to_owned())))
                      .child(muted(colors, t!("stats.club").to_string()).flex_1())
                      .child(muted(colors, t!("stats.form").to_string()).w(px(64.0)))
                      .child(muted(colors, t!("stats.goal_difference").to_string()).w(px(40.0)))
                      .child(muted(colors, t!("stats.points").to_string()).w(px(40.0)));

    titled_card(colors, "form_table").child(header)
                                     .children(rows)
}

fn render_leaders(colors: &ColorTokens, key: &'static str, leaders: &[TeamMetric],
                  cx: &mut Context<RootView>)
                  -> impl IntoElement + use<> {
    let rows: Vec<_> = leaders.iter()
                              .enumerate()
                              .map(|(ix, leader)| {
                                  let team_id = leader.team_id.clone();

                                  row(colors, (key, ix))
                       .on_click(cx.listener(move |this, _event, _window, cx| {
                                       this.open_team(team_id.clone(), cx);
                                   }))
                       .child(club(colors, &leader.team_short_name, &leader.team_name))
                       .child(leader.value.to_string())
                              })
                              .collect();
    let empty = rows.is_empty()
                    .then(|| muted(colors, t!("stats.none_yet").to_string()));

    titled_card(colors, key).children(rows).children(empty)
}

fn render_highlights(colors: &ColorTokens, key: &'static str, highlights: &[MatchHighlight],
                     cx: &mut Context<RootView>)
                     -> impl IntoElement + use<> {
    let rows: Vec<_> = highlights.iter()
                                 .enumerate()
                                 .map(|(ix, highlight)| {
                                     let fixture_id = highlight.fixture_id.clone();

                                     row(colors, (key, ix))
                          .on_click(cx.listener(move |this, _event, _window, cx| {
                                          this.open_match(fixture_id.clone(), cx);
                                      }))
                          .child(div().flex_1()
                                      .min_w(px(0.0))
                                      .child(highlight.label.clone()))
                          .child(div().font_weight(gpui_kit::FontWeight::BOLD)
                                      .child(highlight.score_line.clone()))
                                 })
                                 .collect();
    let empty = rows.is_empty()
                    .then(|| muted(colors, t!("stats.none_yet").to_string()));

    titled_card(colors, key).children(rows).children(empty)
}
