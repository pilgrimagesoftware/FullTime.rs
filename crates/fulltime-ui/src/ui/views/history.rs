//! History screen: back button + hero + an accordion list of matchdays, from
//! the competition's fetched matches, or placeholders when there are none.

use std::collections::HashSet;

use gpui_kit::component::IconName;
use gpui_kit::component::Sizable;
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
    let (kicker, rows) = if data.matches.is_empty() {
        ("Bundesliga".to_owned(), placeholder_rows(colors, open_rows, cx))
    }
    else {
        (data.name().to_owned(), matchday_rows(colors, data, open_rows, cx))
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
                           t!("history.matchday_count", count = rows.len()).to_string(),
                           div(),
                           cx);

    div().flex()
         .flex_col()
         .gap(px(16.0))
         .child(back_button)
         .child(hero)
         .child(div().flex().flex_col().gap(px(8.0)).children(rows))
         .into_any_element()
}

fn matchday_rows(colors: &ColorTokens, data: &CompetitionData, open_rows: &HashSet<usize>,
                 cx: &mut Context<RootView>)
                 -> Vec<AnyElement> {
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
                                      render_matchday_row(colors, ix, group.label, body, cx)
                                  })
                                  .collect()
}

fn placeholder_rows(colors: &ColorTokens, open_rows: &HashSet<usize>, cx: &mut Context<RootView>)
                    -> Vec<AnyElement> {
    (0..PLACEHOLDER_MATCHDAY_COUNT).map(|ix| {
                                       let label = t!("history.matchday_number", number = ix + 1);
                                       let body = open_rows.contains(&ix)
                                                           .then(|| placeholder_fixtures(colors));
                                       render_matchday_row(colors, ix, label.to_string(), body, cx)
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

/// One accordion row; `body` is `Some` while the row is expanded.
fn render_matchday_row(colors: &ColorTokens, ix: usize, label: String,
                       body: Option<Vec<AnyElement>>, cx: &mut Context<RootView>)
                       -> AnyElement {
    let chevron = if body.is_some() { "▾" } else { "▸" };
    let standings_link = div().id(("history-standings", ix))
                              .text_size(px(12.0))
                              .text_color(colors.accent)
                              .child(t!("history.view_standings").to_string())
                              .on_click(cx.listener(|this, _event, _window, cx| {
                                              cx.stop_propagation();
                                              this.set_screen(AppScreen::Standings, cx);
                                          }));

    div().flex()
         .flex_col()
         .rounded(px(12.0))
         .border_1()
         .border_color(colors.border)
         .overflow_hidden()
         .child(div().id(("history-row", ix))
                     .flex()
                     .items_center()
                     .justify_between()
                     .px(px(14.0))
                     .py(px(10.0))
                     .bg(colors.surface_alt)
                     .cursor_pointer()
                     .on_click(cx.listener(move |this, _event, _window, cx| {
                                     this.toggle_history_row(ix, cx);
                                 }))
                     .child(div().flex()
                                 .items_center()
                                 .gap(px(8.0))
                                 .child(chevron)
                                 .child(label))
                     .child(standings_link))
         .when_some(body, |this, rows| {
             this.child(div().flex()
                             .flex_col()
                             .gap(px(6.0))
                             .p(px(14.0))
                             .children(rows))
         })
         .into_any_element()
}
