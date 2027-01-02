//! Alert history panel: the popover anchored to the status bar's alerts
//! button, listing only `Failed` activity entries newest first.

use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{WeakEntity, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::activity::{ActivityControllerHandle, ActivityEntry, Status};
use crate::ui::views::root_view::RootView;

/// Renders the alert history, newest first, or an empty-state message if no
/// `Failed` entry has been recorded yet this session. With entries, a header
/// offers Clear, plus Retry if `retry` names a view with a competition to
/// fetch again.
pub fn render_alert_history_panel(colors: &ColorTokens, entries: &[ActivityEntry],
                                  retry: Option<WeakEntity<RootView>>)
                                  -> impl IntoElement + use<> {
    if entries.is_empty() {
        return div().w(px(220.0))
                    .text_size(px(12.0))
                    .text_color(colors.text_tertiary)
                    .child(t!("alert_history_panel.empty").to_string())
                    .into_any_element();
    }

    div().id("alert-history-panel-entries")
         .flex()
         .flex_col()
         .gap(px(8.0))
         .w(px(220.0))
         .max_h(px(320.0))
         .overflow_y_scroll()
         .child(render_actions(retry))
         .children(entries.iter().map(|entry| render_alert_row(colors, entry)))
         .into_any_element()
}

fn render_actions(retry: Option<WeakEntity<RootView>>) -> impl IntoElement {
    let retry_button = retry.map(|view| {
                                Button::new("alerts-retry").ghost()
                                                      .compact()
                                                      .xsmall()
                                                      .label(t!("fetch_error.retry").to_string())
                                                      .on_click(move |_event, _window, cx| {
                                                          // A dropped view has
                                                          // nothing to retry.
                                                          let _ = view.update(cx, |view, cx| {
                                                                      view.refresh_competition(cx);
                                                                  });
                                                      })
                            });
    let clear_button =
        Button::new("alerts-clear").ghost()
                                   .compact()
                                   .xsmall()
                                   .label(t!("alert_history_panel.clear").to_string())
                                   .on_click(|_event, _window, cx| {
                                       if let Some(handle) =
                                           cx.try_global::<ActivityControllerHandle>()
                                       {
                                           let controller = handle.0.clone();
                                           controller.update(cx, |controller, cx| {
                                                         controller.clear_alerts(cx);
                                                     });
                                       }
                                   });

    div().flex()
         .justify_end()
         .gap(px(4.0))
         .children(retry_button)
         .child(clear_button)
}

fn render_alert_row(colors: &ColorTokens, entry: &ActivityEntry) -> impl IntoElement {
    let message = match &entry.status {
        Status::Failed(message) => message.clone(),
        // `render_alert_history_panel` is only ever given `Failed` entries
        // (see `ActivityController::alert_history_snapshot`); this arm is
        // unreachable in practice but avoids a partial match.
        Status::InProgress | Status::Complete => String::new(),
    };

    div().flex()
         .flex_col()
         .gap(px(2.0))
         .child(div().text_size(px(12.0))
                     .text_color(colors.text_primary)
                     .child(entry.label.clone()))
         .child(div().text_size(px(11.0))
                     .text_color(colors.error)
                     .child(message))
}
