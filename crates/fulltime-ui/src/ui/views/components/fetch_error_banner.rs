//! Inline banner shown above a content screen when the competition fetch
//! failed in whole or in part.

use gpui_kit::component::alert::Alert;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{Context, SharedString, div, px};
use rust_i18n::t;

use crate::ui::views::root_view::RootView;

/// Renders `message` with a button that fetches the competition again.
pub fn render_fetch_error_banner(message: SharedString, cx: &mut Context<RootView>)
                                 -> impl IntoElement + use<> {
    div().flex()
         .flex_none()
         .items_center()
         .gap(px(12.0))
         .child(div().debug_selector(|| "fetch-error-alert".into())
                     .flex_1()
                     .min_w(px(0.0))
                     .child(Alert::error("fetch-error", message)))
         .child(div().debug_selector(|| "fetch-error-retry".into())
                     .child(Button::new("fetch-error-retry").compact()
                                                            .label(t!("fetch_error.retry").to_string())
                                                            .on_click(cx.listener(|this, _, _, cx| {
                                                                this.refresh_competition(cx);
                                                            }))))
}
