//! Shared fixture widgets: status tag, team avatar, score text and the
//! clickable fixture row used by the Standings rail, History and Team screens.

use gpui_kit::component::Sizable;
use gpui_kit::component::avatar::Avatar;
use gpui_kit::component::tag::{Tag, TagVariant};
use gpui_kit::prelude::*;
use gpui_kit::{AnimationExt, AnyElement, Context, Hsla, SharedString, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::app_state::MatchStatus;
use crate::ui::plugin_manager::{FixtureSnapshot, FixtureStatusSnapshot};
use crate::ui::views::competition_data::format_kickoff;
use crate::ui::views::root_view::RootView;

/// Renders a match status indicator via `gpui_kit::component::tag::Tag`:
/// `Live` is `Danger` (this app's "urgent" state) with a looping opacity
/// pulse, `FullTime` is `Secondary`, and `Scheduled` is `Warning`.
pub fn render_match_status(status: MatchStatus, label: impl Into<SharedString>) -> AnyElement {
    let variant = match status {
        MatchStatus::Live => TagVariant::Danger,
        MatchStatus::FullTime => TagVariant::Secondary,
        MatchStatus::Scheduled => TagVariant::Warning,
    };

    let tag = Tag::new().with_variant(variant)
                        .rounded_full()
                        .px(px(8.0))
                        .py(px(2.0))
                        .text_size(px(11.0))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .child(label.into());

    if status == MatchStatus::Live {
        tag.with_animation("live-status-pulse",
                           gpui_kit::Animation::new(std::time::Duration::from_millis(1600)).repeat(),
                           |this, delta| {
                               let opacity =
                                   1.0 - (delta * std::f32::consts::PI).sin().abs() * 0.65;
                               this.opacity(opacity)
                           })
           .into_any_element()
    }
    else {
        tag.into_any_element()
    }
}

/// The tag style and label for a fetched fixture. Postponed and cancelled
/// games have no style of their own, so they borrow the neutral ones.
pub fn status_tag(fixture: &FixtureSnapshot) -> (MatchStatus, String) {
    match fixture.status {
        FixtureStatusSnapshot::Scheduled => {
            (MatchStatus::Scheduled, format_kickoff(&fixture.kickoff))
        }
        FixtureStatusSnapshot::Live => (MatchStatus::Live, t!("fixture.live").to_string()),
        FixtureStatusSnapshot::Finished => {
            (MatchStatus::FullTime, t!("fixture.full_time").to_string())
        }
        FixtureStatusSnapshot::Postponed => {
            (MatchStatus::Scheduled, t!("fixture.postponed").to_string())
        }
        FixtureStatusSnapshot::Cancelled => {
            (MatchStatus::FullTime, t!("fixture.cancelled").to_string())
        }
    }
}

/// `"2 - 1"`, or "vs" for an unplayed fixture.
pub fn score_text(fixture: &FixtureSnapshot) -> String {
    fixture.score
           .map_or_else(|| t!("fixture.versus").to_string(),
                        |score| format!("{} - {}", score.home, score.away))
}

/// Circular initials badge for a team.
pub fn team_avatar(colors: &ColorTokens, name: &str, size: f32) -> Avatar {
    Avatar::new().name(name.to_owned())
                 .with_size(px(size))
                 .bg(Hsla { a: 0.18,
                            ..colors.accent })
                 .text_color(colors.text_primary)
                 .text_size(px(size * 0.38))
                 .border_0()
}

/// One fixture line that opens the Match screen when clicked. `scope` keeps
/// element ids unique between lists showing the same fixture.
pub fn render_fixture_row(colors: &ColorTokens, scope: &str, fixture: &FixtureSnapshot,
                          cx: &mut Context<RootView>)
                          -> AnyElement {
    let (status, label) = status_tag(fixture);
    let fixture_id = fixture.id.clone();

    div().id(SharedString::from(format!("{scope}-{}", fixture.id)))
         .flex()
         .items_center()
         .justify_between()
         .gap(px(8.0))
         .py(px(4.0))
         .cursor_pointer()
         .text_size(px(12.0))
         .text_color(colors.text_secondary)
         .on_click(cx.listener(move |this, _event, _window, cx| {
                         this.open_match(fixture_id.clone(), cx);
                     }))
         .child(div().flex_1().child(fixture.home_short_name.clone()))
         .child(score_text(fixture))
         .child(div().flex_1()
                     .text_right()
                     .child(fixture.away_short_name.clone()))
         .child(render_match_status(status, label))
         .into_any_element()
}
