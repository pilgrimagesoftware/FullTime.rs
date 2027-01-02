//! Match screen: back button + score header + Summary/Lineups/Stats tabs for
//! the selected fixture, or placeholders when no matches are loaded.

use gpui_kit::component::IconName;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::app_state::{AppScreen, MatchStatus, MatchTab};
use crate::ui::plugin_manager::{FixtureSnapshot, FixtureStatusSnapshot};
use crate::ui::views::competition_data::{CompetitionData, format_kickoff, pick_default_fixture};
use crate::ui::views::components::fixture::{
    render_match_status, score_text, status_tag, team_avatar,
};
use crate::ui::views::components::tab_bar::render_tab_bar;
use crate::ui::views::root_view::RootView;

/// What the score header shows, for a real or placeholder fixture.
struct ScoreHeader {
    home:   (String, String),
    away:   (String, String),
    status: (MatchStatus, String),
    score:  String,
    meta:   String,
}

impl ScoreHeader {
    fn placeholder() -> Self {
        Self { home:   ("HM".to_owned(), "Home Placeholder".to_owned()),
               away:   ("AW".to_owned(), "Away Placeholder".to_owned()),
               status: (MatchStatus::Live, t!("fixture.live").to_string()),
               score:  "2 - 1".to_owned(),
               meta:   "Matchday 12 · Sample Arena".to_owned(), }
    }

    fn from_fixture(fixture: &FixtureSnapshot) -> Self {
        let meta = [fixture.group.clone(),
                    fixture.venue.clone(),
                    Some(format_kickoff(&fixture.kickoff))];
        Self { home:   (fixture.home_short_name.clone(), fixture.home_name.clone()),
               away:   (fixture.away_short_name.clone(), fixture.away_name.clone()),
               status: status_tag(fixture),
               score:  score_text(fixture),
               meta:   meta.into_iter().flatten().collect::<Vec<_>>().join(" · "), }
    }
}

pub fn render_match_screen(colors: &ColorTokens, data: &CompetitionData,
                           selected_id: Option<&str>, active_tab: MatchTab,
                           cx: &mut Context<RootView>)
                           -> AnyElement {
    let fixture = data.matches
                      .iter()
                      .find(|f| Some(f.id.as_str()) == selected_id)
                      .or_else(|| pick_default_fixture(&data.matches));
    let header = fixture.map_or_else(ScoreHeader::placeholder, ScoreHeader::from_fixture);

    div().flex()
         .flex_col()
         .gap(px(20.0))
         .child(Button::new("match-back").ghost()
                                         .compact()
                                         .small()
                                         .icon(IconName::ArrowLeft)
                                         .label(AppScreen::Standings.label())
                                         .text_size(px(13.0))
                                         .gap(px(4.0))
                                         .on_click(cx.listener(|this, _event, _window, cx| {
                                                         this.set_screen(AppScreen::Standings, cx);
                                                     })))
         .child(render_score_header(colors, header))
         .child(render_match_tabs(active_tab, cx))
         .child(render_tab_body(colors, active_tab, data.name(), fixture))
         .into_any_element()
}

fn render_score_header(colors: &ColorTokens, header: ScoreHeader) -> impl IntoElement {
    let team = |(short_name, name): (String, String)| {
        div().flex()
             .flex_col()
             .items_center()
             .gap(px(6.0))
             .child(team_avatar(colors, &short_name, 48.0))
             .child(name)
    };
    let (status, label) = header.status;

    div().flex()
         .items_center()
         .justify_center()
         .gap(px(24.0))
         .p(px(20.0))
         .rounded(px(16.0))
         .bg(colors.surface_alt)
         .child(team(header.home))
         .child(div().flex()
                     .flex_col()
                     .items_center()
                     .gap(px(6.0))
                     .child(render_match_status(status, label))
                     .child(div().text_size(px(44.0))
                                 .font_weight(gpui_kit::FontWeight::BOLD)
                                 .child(header.score))
                     .child(div().text_size(px(11.0))
                                 .text_color(colors.text_tertiary)
                                 .child(header.meta)))
         .child(team(header.away))
}

fn render_match_tabs(active_tab: MatchTab, cx: &mut Context<RootView>) -> AnyElement {
    let selected_index = MatchTab::ALL.iter()
                                      .position(|t| *t == active_tab)
                                      .unwrap_or(0);
    let labels: Vec<String> = MatchTab::ALL.iter().map(|t| t.label()).collect();

    render_tab_bar("match-detail-tabs",
                   labels,
                   selected_index,
                   cx.listener(|this, ix: &usize, _window, cx| {
                         this.set_match_tab(MatchTab::ALL[*ix], cx);
                     })).into_any_element()
}

/// `(label, value)` rows of the Summary tab.
fn summary_rows(competition: &str, fixture: &FixtureSnapshot) -> Vec<(String, String)> {
    let unknown = || t!("match_detail.unknown").to_string();
    let status = match fixture.status {
        // The tag label for a scheduled game is its kickoff, already listed.
        FixtureStatusSnapshot::Scheduled => t!("match_detail.scheduled").to_string(),
        _ => status_tag(fixture).1,
    };

    [("match_detail.competition", Some(competition.to_owned()).filter(|c| !c.is_empty())),
     ("match_detail.matchday", fixture.group.clone()),
     ("match_detail.kickoff", Some(format_kickoff(&fixture.kickoff))),
     ("match_detail.venue", fixture.venue.clone()),
     ("match_detail.status", Some(status))].into_iter()
                                           .map(|(key, value)| {
                                               (t!(key).to_string(), value.unwrap_or_else(unknown))
                                           })
                                           .collect()
}

fn render_tab_body(colors: &ColorTokens, active_tab: MatchTab, competition: &str,
                   fixture: Option<&FixtureSnapshot>)
                   -> impl IntoElement {
    let panel = div().flex()
                     .flex_col()
                     .gap(px(8.0))
                     .p(px(20.0))
                     .rounded(px(16.0))
                     .bg(colors.surface)
                     .border_1()
                     .border_color(colors.border)
                     .text_size(px(13.0))
                     .text_color(colors.text_secondary);

    let note_key = match (active_tab, fixture) {
        (MatchTab::Summary, Some(fixture)) => {
            return panel.children(summary_rows(competition, fixture).into_iter()
                                                                    .map(|(label, value)| {
                                                                        div().flex()
                                                                             .justify_between()
                                                                             .child(label)
                                                                             .child(value)
                                                                    }));
        }
        (MatchTab::Summary, None) => "match_detail.summary_placeholder",
        (MatchTab::Lineups, None) => "match_detail.lineups_placeholder",
        (MatchTab::Stats, None) => "match_detail.stats_placeholder",
        (MatchTab::Lineups, Some(_)) => "match_detail.lineups_unsupported",
        (MatchTab::Stats, Some(_)) => "match_detail.stats_unsupported",
    };

    panel.child(t!(note_key).to_string())
}
