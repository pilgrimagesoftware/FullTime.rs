//! Status bar view: the persistent footer, matching the mockup's
//! disclaimer text on the left, plus a right-aligned row of icon buttons
//! for cross-screen utilities — Plugins, Activity, and Alerts — matching
//! the status-bar convention in `dtrpg-app.rs`.

use gpui_kit::component::badge::Badge;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::progress::ProgressCircle;
use gpui_kit::component::status_bar::StatusBar;
use gpui_kit::component::{Icon, Selectable as _, Sizable as _, Size};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, Context, WeakEntity, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::activity::ActivityControllerHandle;
use crate::ui::app_state::AppScreen;
use crate::ui::views::competition_data::CompetitionData;
use crate::ui::views::components::activity_panel::render_activity_panel;
use crate::ui::views::components::alert_history_panel::render_alert_history_panel;
use crate::ui::views::root_view::RootView;

/// The footer's left text: loading, live-data attribution, or the prototype
/// disclaimer while only placeholder data is shown.
pub fn footer_text(data: &CompetitionData, is_loading: bool) -> String {
    if is_loading {
        t!("status_bar.loading").to_string()
    }
    else if data.standings.is_none() && data.matches.is_empty() {
        t!("status_bar.disclaimer").to_string()
    }
    else if data.name().is_empty() {
        t!("status_bar.live_data").to_string()
    }
    else {
        t!("status_bar.live_data_competition",
           competition = data.name()).to_string()
    }
}

/// Renders the footer row: `text` on the left, utility buttons on the
/// right. `active_screen` is only used to highlight the Plugins button
/// while that screen is open.
pub fn render_status_bar(colors: &ColorTokens, active_screen: AppScreen, text: String,
                         can_refresh: bool, cx: &mut Context<RootView>)
                         -> impl IntoElement {
    let footer = div().text_size(px(11.0))
                      .text_color(colors.text_tertiary)
                      .child(text);

    let plugins_button =
        Button::new("status-bar-plugins").ghost()
                                         .compact()
                                         .xsmall()
                                         .selected(active_screen == AppScreen::Plugins)
                                         .icon(Icon::default().path("icons/plug.svg"))
                                         .tooltip(t!("status_bar.plugins_tooltip").to_string())
                                         .on_click(cx.listener(|this, _event, _window, cx| {
                                                         this.toggle_plugins_screen(cx);
                                                     }));

    let (in_progress_count, has_unread) = cx.try_global::<ActivityControllerHandle>()
                                            .map(|handle| {
                                                let controller = handle.0.read(cx);
                                                (controller.activity_snapshot().in_progress_count,
                                                 controller.alert_history_snapshot().has_unread)
                                            })
                                            .unwrap_or_default();

    let utility_buttons =
        div().flex()
             .items_center()
             .gap(px(4.0))
             .child(plugins_button)
             .child(render_activity_button(colors, in_progress_count > 0))
             .child(render_alerts_button(colors,
                                         has_unread,
                                         can_refresh.then(|| cx.weak_entity())));

    StatusBar::new().flex_none()
                    .px(px(12.0))
                    .left(footer)
                    .right(utility_buttons)
}

/// The activity button: a ghost/compact `Button` wrapping a
/// `ProgressCircle` that idles as a static ring when nothing is
/// `InProgress`, and opens a popover listing the activity log (newest
/// first) when clicked.
fn render_activity_button(colors: &ColorTokens, is_in_progress: bool) -> impl IntoElement {
    let colors = colors.clone();

    Popover::new("status-bar-activity-popover")
        .anchor(Anchor::BottomRight)
        .trigger(Button::new("status-bar-activity").ghost()
                                                    .compact()
                                                    .xsmall()
                                                    .tooltip(t!("status_bar.activity_tooltip").to_string())
                                                    .child(ProgressCircle::new("status-bar-activity-progress").with_size(Size::XSmall)
                                                                                                               .value(0.0)
                                                                                                               .loading(is_in_progress)))
        .content(move |_state, _window, cx| {
            let entries = cx.try_global::<ActivityControllerHandle>()
                            .map(|handle| handle.0.read(cx).activity_snapshot().entries)
                            .unwrap_or_default();
            render_activity_panel(&colors, &entries)
        })
}

/// The alerts button: a ghost/compact `Button` with a bell icon and an
/// unread-dot overlay, opening a popover listing only `Failed` entries
/// (newest first) when clicked. Opening the popover clears the unread
/// indicator via [`ActivityController::set_alerts_panel_open`].
fn render_alerts_button(colors: &ColorTokens, has_unread: bool,
                        retry: Option<WeakEntity<RootView>>)
                        -> impl IntoElement {
    let colors_for_content = colors.clone();

    let trigger =
        Button::new("status-bar-alerts").ghost()
                                        .compact()
                                        .xsmall()
                                        .icon(Icon::default().path("icons/bell.svg"))
                                        .tooltip(t!("status_bar.alerts_tooltip").to_string());

    let popover =
        Popover::new("status-bar-alerts-popover")
            .anchor(Anchor::BottomRight)
            .trigger(trigger)
            .on_open_change(|is_open, _window, cx| {
                if let Some(handle) = cx.try_global::<ActivityControllerHandle>() {
                    let controller = handle.0.clone();
                    controller.update(cx, |controller, cx| {
                                  controller.set_alerts_panel_open(*is_open, cx);
                              });
                }
            })
            .content(move |_state, _window, cx| {
                let entries = cx.try_global::<ActivityControllerHandle>()
                                .map(|handle| handle.0.read(cx).alert_history_snapshot().entries)
                                .unwrap_or_default();
                render_alert_history_panel(&colors_for_content, &entries, retry.clone())
            });

    if has_unread {
        Badge::new().dot().child(popover).into_any_element()
    }
    else {
        popover.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::ui::plugin_manager::StandingsSnapshot;

    #[test]
    fn footer_reflects_loading_live_and_placeholder_data() {
        let empty = CompetitionData::default();
        let live = CompetitionData { standings: Some(StandingsSnapshot { competition_name:
                                                                             "Liga".to_owned(),
                                                                         rows:             Vec::new(), }),
                                     matches:   Vec::new(), };

        assert_eq!(footer_text(&empty, true), t!("status_bar.loading"));
        assert_eq!(footer_text(&empty, false), t!("status_bar.disclaimer"));
        assert_eq!(footer_text(&live, false),
                   t!("status_bar.live_data_competition", competition = "Liga"));
    }
}
