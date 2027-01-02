//! History screen: back button + hero + an accordion list of matchdays, from
//! the competition's fetched matches, or placeholders when there are none.

use std::collections::HashSet;

use gpui_kit::component::IconName;
use gpui_kit::component::Sizable;
use gpui_kit::component::accordion::Accordion;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::app_state::AppScreen;
use crate::ui::views::competition_data::{CompetitionData, group_matchdays};
use crate::ui::views::components::fixture::render_fixture_row;
use crate::ui::views::components::hero::render_hero;
use crate::ui::views::root_view::RootView;

const PLACEHOLDER_MATCHDAY_COUNT: usize = 6;

pub fn render_history_screen(colors: &ColorTokens, data: &CompetitionData,
                             open_rows: &HashSet<usize>, cx: &mut Context<RootView>)
                             -> AnyElement {
    let (kicker, matchdays) = if data.matches.is_empty() {
        ("Bundesliga".to_owned(), placeholder_matchdays(colors, open_rows))
    }
    else {
        (data.name().to_owned(), matchdays(colors, data, open_rows, cx))
    };

    let back_button =
        Button::new("history-back").ghost()
                                   .compact()
                                   .small()
                                   .icon(IconName::ArrowLeft)
                                   .label(AppScreen::Standings.label())
                                   .text_size(px(13.0))
                                   .gap(px(4.0))
                                   .on_click(cx.listener(|this, _event, _window, cx| {
                                                   this.set_screen(AppScreen::Standings, cx);
                                               }));
    let hero = render_hero(kicker,
                           t!("history.matchday_count", count = matchdays.len()).to_string(),
                           div(),
                           cx);

    div().flex()
         .flex_col()
         .gap(px(16.0))
         .child(back_button)
         .child(hero)
         .child(render_accordion(matchdays, cx))
         .into_any_element()
}

/// One matchday: its label and, while expanded, its fixtures.
struct Matchday {
    label: String,
    body:  Option<Vec<AnyElement>>,
}

fn matchdays(colors: &ColorTokens, data: &CompetitionData, open_rows: &HashSet<usize>,
             cx: &mut Context<RootView>)
             -> Vec<Matchday> {
    group_matchdays(&data.matches).into_iter()
                                  .enumerate()
                                  .map(|(ix, group)| {
                                      let body = open_rows.contains(&ix).then(|| {
                                                                            group.fixtures
                                               .iter()
                                               .map(|f| {
                                                   render_fixture_row(colors, "history", f, cx)
                                               })
                                               .collect()
                                                                        });
                                      Matchday { label: group.label,
                                                 body }
                                  })
                                  .collect()
}

fn placeholder_matchdays(colors: &ColorTokens, open_rows: &HashSet<usize>) -> Vec<Matchday> {
    (0..PLACEHOLDER_MATCHDAY_COUNT).map(|ix| {
                                       let label = t!("history.matchday_number", number = ix + 1);
                                       Matchday { label: label.to_string(),
                                                  body:  open_rows.contains(&ix)
                                                                  .then(|| {
                                                                      placeholder_fixtures(colors)
                                                                  }), }
                                   })
                                   .collect()
}

fn placeholder_fixtures(colors: &ColorTokens) -> Vec<AnyElement> {
    (1..=4).map(|i| {
               div().flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(12.5))
                    .text_color(colors.text_secondary)
                    .child(format!("Home {i}"))
                    .child("2 - 1")
                    .child(format!("Away {i}"))
                    .into_any_element()
           })
           .collect()
}

/// The matchdays as an accordion; any number of them can be open.
fn render_accordion(matchdays: Vec<Matchday>, cx: &mut Context<RootView>) -> Accordion {
    let view = cx.entity();
    let accordion = Accordion::new("history-matchdays").multiple(true)
                                                       .h_auto()
                                                       .on_toggle_click(move |open, _window, cx| {
                                                           view.update(cx, |this, cx| {
                                                                   this.set_history_rows(open, cx);
                                                               });
                                                       });

    matchdays.into_iter()
             .enumerate()
             .fold(accordion, |accordion, (ix, matchday)| {
                 let link = standings_link(ix, cx);
                 accordion.item(|item| {
                              let title =
                         div().flex()
                              .flex_1()
                              .items_center()
                              .justify_between()
                              .child(div().debug_selector(move || format!("history-label-{ix}"))
                                          .child(matchday.label.clone()))
                              .child(div().debug_selector(move || format!("history-link-{ix}"))
                                          .child(link));
                              let item = item.title(title)
                                             .accessibility_label(matchday.label)
                                             .open(matchday.body.is_some());
                              match matchday.body {
                         Some(rows) => {
                             item.child(div().debug_selector(move || format!("history-body-{ix}"))
                                             .flex()
                                             .flex_col()
                                             .gap(px(6.0))
                                             .children(rows))
                         }
                         None => item,
                     }
                          })
             })
}

/// A link in a matchday's header; `Button` keeps its click from toggling the
/// row.
fn standings_link(ix: usize, cx: &mut Context<RootView>) -> Button {
    Button::new(("history-standings", ix)).link()
                                          .xsmall()
                                          .label(t!("history.view_standings").to_string())
                                          .on_click(cx.listener(|this, _event, _window, cx| {
                                                          // The header is the
                                                          // row's toggle; don't
                                                          // let the click reach
                                                          // it.
                                                          cx.stop_propagation();
                                                          this.set_screen(AppScreen::Standings, cx);
                                                      }))
}
