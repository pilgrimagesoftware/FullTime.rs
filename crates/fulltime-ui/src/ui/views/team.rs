//! Team screen: back button + detail hero + 3-column stat grid + form dots +
//! fixtures for the selected club, or a mockup without standings.

use gpui_kit::component::IconName;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::app_state::AppScreen;
use crate::ui::plugin_manager::StandingsRowSnapshot;
use crate::ui::views::competition_data::{CompetitionData, team_fixtures, team_recent_form};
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
                          selected_id: Option<&str>, cx: &mut Context<RootView>)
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
    let fixtures: Vec<AnyElement> =
        row.map(|row| team_fixtures(&data.matches, &row.team_id, TEAM_FIXTURE_LIMIT))
           .unwrap_or_default()
           .into_iter()
           .map(|fixture| render_fixture_row(colors, "team", fixture, cx))
           .collect();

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
         .when(!fixtures.is_empty(), |this| {
             this.child(div().flex()
                             .flex_col()
                             .gap(px(4.0))
                             .child(div().font_weight(gpui_kit::FontWeight::BOLD)
                                         .child(t!("team_detail.fixtures").to_string()))
                             .children(fixtures))
         })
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
