//! Inline banner shown above a content screen when the competition fetch
//! failed in whole or in part.

use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{Context, SharedString, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::views::root_view::RootView;

/// Renders `message` with a button that fetches the competition again.
pub fn render_fetch_error_banner(colors: &ColorTokens, message: SharedString,
                                 cx: &mut Context<RootView>)
                                 -> impl IntoElement + use<> {
    div().flex()
         .flex_none()
         .items_center()
         .justify_between()
         .gap(px(12.0))
         .p(px(12.0))
         .border_1()
         .border_color(colors.error)
         .bg(colors.surface)
         .child(div().flex_1()
                     .text_size(px(12.0))
                     .text_color(colors.text_primary)
                     .child(message))
         .child(Button::new("fetch-error-retry").compact()
                                                .label(t!("fetch_error.retry").to_string())
                                                .on_click(cx.listener(|this, _event, _window, cx| {
                                                                this.refresh_competition(cx);
                                                            })))
}
