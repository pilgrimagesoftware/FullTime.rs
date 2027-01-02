//! Standings matchday rail: a stepper over the competition's matchdays and the
//! selected matchday's fixtures, or placeholders without matches.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Disableable as _, IconName, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::app_state::{AppScreen, MatchStatus};
use crate::ui::plugin_manager::FixtureSnapshot;
use crate::ui::views::competition_data::{
    default_matchday_index, effective_matchday_index, group_matchdays,
};
use crate::ui::views::components::fixture::{render_fixture_row, render_match_status};
use crate::ui::views::root_view::RootView;
use crate::ui::views::standings::card_group_box;

/// Renders the rail card; `selected` is the stepper's matchday.
pub fn render_matchday_rail(colors: &ColorTokens, matches: &[FixtureSnapshot],
                            selected: Option<usize>, cx: &mut Context<RootView>)
                            -> impl IntoElement + use<> {
    let groups = group_matchdays(matches);
    let default = default_matchday_index(&groups);
    let shown = effective_matchday_index(&groups, selected).and_then(|index| {
                                                               groups.get(index)
                                                                     .map(|group| (index, group))
                                                           });

    let is_stepped_away = shown.is_some_and(|(index, _)| Some(index) != default);
    let title = div().flex()
                     .items_center()
                     .justify_between()
                     .child(div().text_size(px(14.5))
                                 .font_weight(gpui_kit::FontWeight::BOLD)
                                 .child(t!("standings.matchday").to_string()))
                     .when(is_stepped_away, |this| {
                         this.child(Button::new("matchday-current")
                                        .ghost()
                                        .xsmall()
                                        .label(t!("standings.current_matchday").to_string())
                                        .on_click(cx.listener(|this, _event, _window, cx| {
                                                        this.reset_matchday(cx);
                                                    })))
                     });

    let (stepper, fixtures): (Option<AnyElement>, Vec<AnyElement>) = match shown {
        Some((index, group)) => {
            let stepper = render_stepper(group.label.clone(), index, groups.len(), cx);
            let rows = group.fixtures
                            .iter()
                            .map(|f| render_fixture_row(colors, "rail", f, cx))
                            .collect();
            (Some(stepper), rows)
        }
        None => (None, (1..=4).map(placeholder_fixture).collect()),
    };

    let schedule_link = div().id("full-schedule")
                             .cursor_pointer()
                             .text_size(px(12.0))
                             .text_color(colors.accent)
                             .child(t!("standings.full_schedule").to_string())
                             .on_click(cx.listener(|this, _event, _window, cx| {
                                             this.set_screen(AppScreen::History, cx);
                                         }));

    card_group_box(cx).child(title)
                      .children(stepper)
                      .children(fixtures)
                      .child(schedule_link)
}

/// Previous button, matchday label, next button.
fn render_stepper(label: String, index: usize, count: usize, cx: &mut Context<RootView>)
                  -> AnyElement {
    let step = |id: &'static str, icon: IconName, tooltip: String, delta: isize| {
        Button::new(id).ghost()
                       .compact()
                       .xsmall()
                       .icon(icon)
                       .tooltip(tooltip)
                       .on_click(cx.listener(move |this, _event, _window, cx| {
                                       this.step_matchday(delta, cx);
                                   }))
    };
    let previous = step("matchday-previous",
                        IconName::ChevronLeft,
                        t!("standings.previous_matchday").to_string(),
                        -1).disabled(index == 0);
    let next = step("matchday-next",
                    IconName::ChevronRight,
                    t!("standings.next_matchday").to_string(),
                    1).disabled(index + 1 >= count);

    div().flex()
         .items_center()
         .justify_between()
         .text_size(px(12.0))
         .child(previous)
         .child(label)
         .child(next)
         .into_any_element()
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
