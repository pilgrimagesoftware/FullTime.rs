//! Team screen: back button + detail hero + 3-column stat grid + form dots +
//! derived season statistics and fixtures for the selected club, or a mockup
//! without standings.

use gpui_kit::component::IconName;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::app_state::AppScreen;
use crate::ui::plugin_manager::StandingsRowSnapshot;
use crate::ui::views::competition_data::{
    CompetitionData, all_team_fixtures, team_fixtures, team_recent_form,
};
use crate::ui::views::competition_stats::{MatchHighlight, TeamStats, compute_team_stats};
use crate::ui::views::components::fixture::{render_fixture_row, team_avatar};
use crate::ui::views::components::form_dots::{FormResult, render_form_dots};
use crate::ui::views::components::stat_grid::{StatCell, render_stat_grid};
use crate::ui::views::root_view::RootView;

/// Fixtures listed under the form dots.
const TEAM_FIXTURE_LIMIT: usize = 5;

/// What the screen shows above the fixture list.
struct TeamDetail {
    name:       String,
    short_name: String,
    meta:       String,
    /// Played, wins, points, goals for, goals against, goal difference.
    stats:      [String; 6],
    form:       Vec<FormResult>,
}

impl TeamDetail {
    fn placeholder() -> Self {
        use FormResult::{Draw, Loss, Win};
        Self { name:       "Sample FC".to_owned(),
               short_name: "SA".to_owned(),
               meta:       "Bundesliga · 3rd place".to_owned(),
               stats:      ["12", "7", "23", "28", "15", "+13"].map(str::to_owned),
               form:       vec![Win, Win, Draw, Win, Loss], }
    }

    fn from_row(data: &CompetitionData, row: &StandingsRowSnapshot) -> Self {
        let difference = i32::from(row.goals_for) - i32::from(row.goals_against);
        Self { name:       row.team_name.clone(),
               short_name: row.team_short_name.clone(),
               meta:       t!("team_detail.meta",
                              competition = data.name(),
                              rank = row.rank).to_string(),
               stats:      [row.played.to_string(),
                            row.won.to_string(),
                            row.points.to_string(),
                            row.goals_for.to_string(),
                            row.goals_against.to_string(),
                            format!("{difference:+}")],
               form:       team_recent_form(&data.matches, &row.team_id), }
    }
}

pub fn render_team_screen(colors: &ColorTokens, data: &CompetitionData,
                          selected_id: Option<&str>, show_all: bool, cx: &mut Context<RootView>)
                          -> AnyElement {
    let row = data.standings.as_ref().and_then(|standings| {
                                         standings.rows
                                                  .iter()
                                                  .find(|r| Some(r.team_id.as_str()) == selected_id)
                                                  .or_else(|| standings.rows.first())
                                     });
    let detail = row.map_or_else(TeamDetail::placeholder, |row| {
                        TeamDetail::from_row(data, row)
                    });
    let stats = row.map(|row| compute_team_stats(data, &row.team_id));
    let fixtures = row.map(|row| render_fixtures(colors, data, &row.team_id, show_all, cx));

    let labels = ["played",
                  "wins",
                  "points",
                  "goals_for",
                  "goals_against",
                  "goal_difference"];
    let cells: Vec<StatCell> = detail.stats
                                     .iter()
                                     .zip(labels)
                                     .map(|(value, label)| {
                                         StatCell::new(value.clone(),
                                t!(format!("team_detail.{label}")).to_string())
                                     })
                                     .collect();

    div().flex()
         .flex_col()
         .gap(px(20.0))
         .child(Button::new("team-back").ghost()
                                        .compact()
                                        .small()
                                        .icon(IconName::ArrowLeft)
                                        .label(AppScreen::Standings.label())
                                        .text_size(px(13.0))
                                        .gap(px(4.0))
                                        .on_click(cx.listener(|this, _event, _window, cx| {
                                                        this.set_screen(AppScreen::Standings, cx);
                                                    })))
         .child(render_detail_hero(colors, &detail))
         .child(render_stat_grid(&cells, cx))
         .child(render_form_dots(&detail.form))
         .when_some(stats, |this, stats| {
             this.child(render_stat_grid(&derived_cells(&stats), cx))
                 .children(render_notable_results(colors, &stats, cx))
         })
         .children(fixtures.flatten())
         .into_any_element()
}

fn render_detail_hero(colors: &ColorTokens, detail: &TeamDetail) -> impl IntoElement {
    div().flex()
         .items_center()
         .gap(px(16.0))
         .p(px(20.0))
         .rounded(px(16.0))
         .bg(colors.surface_alt)
         .child(team_avatar(colors, &detail.short_name, 56.0))
         .child(div().flex()
                     .flex_col()
                     .gap(px(4.0))
                     .child(div().text_size(px(20.0))
                                 .font_weight(gpui_kit::FontWeight::BOLD)
                                 .child(detail.name.clone()))
                     .child(div().text_size(px(12.0))
                                 .text_color(colors.text_tertiary)
                                 .child(detail.meta.clone())))
}

fn derived_cells(stats: &TeamStats) -> [StatCell; 6] {
    let record = |split: &crate::ui::views::competition_stats::SplitRecord| {
        format!("{}-{}-{} ({}:{})",
                split.won, split.drawn, split.lost, split.goals_for, split.goals_against)
    };
    [(format!("{:.2}", stats.points_per_game), "ppg"),
     (stats.clean_sheets.to_string(), "clean_sheets"),
     (record(&stats.home), "home_record"),
     (record(&stats.away), "away_record"),
     (stats.longest_unbeaten_streak.to_string(), "unbeaten_streak"),
     (stats.max_possible_points.to_string(), "max_points")].map(|(value, label)| {
        StatCell::new(value, t!(format!("team_detail.{label}")).to_string())
    })
}

/// Biggest win and defeat cards, absent until the club has either.
fn render_notable_results(colors: &ColorTokens, stats: &TeamStats, cx: &mut Context<RootView>)
                          -> Option<AnyElement> {
    let cards: Vec<AnyElement> =
        [("biggest_win", &stats.biggest_win),
         ("biggest_defeat", &stats.biggest_loss)].into_iter()
                                                 .filter_map(|(key, highlight)| {
                                                     highlight.as_ref()
                         .map(|highlight| render_highlight(colors, key, highlight, cx))
                                                 })
                                                 .collect();

    (!cards.is_empty()).then(|| {
                           div().flex()
                                .gap(px(12.0))
                                .children(cards)
                                .into_any_element()
                       })
}

fn render_highlight(colors: &ColorTokens, key: &'static str, highlight: &MatchHighlight,
                    cx: &mut Context<RootView>)
                    -> AnyElement {
    let fixture_id = highlight.fixture_id.clone();

    div().id(key)
         .flex()
         .flex_col()
         .flex_1()
         .gap(px(2.0))
         .p(px(12.0))
         .rounded(px(12.0))
         .bg(colors.surface_alt)
         .cursor_pointer()
         .on_click(cx.listener(move |this, _event, _window, cx| {
                         this.open_match(fixture_id.clone(), cx);
                     }))
         .child(div().text_size(px(11.0))
                     .text_color(colors.text_tertiary)
                     .child(t!(format!("team_detail.{key}")).to_string()))
         .child(div().font_weight(gpui_kit::FontWeight::BOLD)
                     .child(highlight.score_line.clone()))
         .child(div().text_size(px(12.0))
                     .text_color(colors.text_secondary)
                     .child(highlight.label.clone()))
         .into_any_element()
}

/// The fixtures section: the window around "now", or every fixture when
/// `show_all`. Absent if the club has none.
fn render_fixtures(colors: &ColorTokens, data: &CompetitionData, team_id: &str, show_all: bool,
                   cx: &mut Context<RootView>)
                   -> Option<AnyElement> {
    let all = all_team_fixtures(&data.matches, team_id);
    let total = all.len();
    if total == 0 {
        return None;
    }
    let shown = if show_all {
        all
    }
    else {
        team_fixtures(&data.matches, team_id, TEAM_FIXTURE_LIMIT)
    };
    let rows: Vec<AnyElement> = shown.into_iter()
                                     .map(|f| render_fixture_row(colors, "team", f, cx))
                                     .collect();
    let toggle = (total > TEAM_FIXTURE_LIMIT).then(|| {
                                                 let label = if show_all {
                                                     t!("team_detail.show_recent")
                                                 }
                                                 else {
                                                     t!("team_detail.show_all", count = total)
                                                 };
                                                 Button::new("team-toggle-fixtures").ghost()
                                           .compact()
                                           .small()
                                           .label(label.to_string())
                                           .on_click(cx.listener(|this, _event, _window, cx| {
                                                           this.toggle_team_all_fixtures(cx);
                                                       }))
                                             });

    Some(div().flex()
              .flex_col()
              .gap(px(4.0))
              .child(div().flex()
                          .items_center()
                          .justify_between()
                          .child(div().font_weight(gpui_kit::FontWeight::BOLD)
                                      .child(t!("team_detail.fixtures").to_string()))
                          .children(toggle))
              .children(rows)
              .into_any_element())
}
