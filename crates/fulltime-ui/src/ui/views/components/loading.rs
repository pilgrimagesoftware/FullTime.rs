//! Loading state shown instead of a data screen while a competition fetch is
//! in flight.

use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::progress::ProgressCircle;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{IconName, Size};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::app_state::AppScreen;
use crate::ui::views::components::hero::render_hero;
use crate::ui::views::root_view::RootView;

/// Skeleton bars under the spinner.
const SKELETON_ROWS: usize = 6;

/// Renders `screen`'s title over a spinner and skeleton rows, with a back
/// button on screens other than Standings.
pub fn render_loading_screen(colors: &ColorTokens, screen: AppScreen, cx: &mut Context<RootView>)
                             -> AnyElement {
    let back_button = (screen != AppScreen::Standings).then(|| {
                                                          Button::new("loading-back").ghost()
                                   .compact()
                                   .small()
                                   .icon(IconName::ArrowLeft)
                                   .label(AppScreen::Standings.label())
                                   .on_click(cx.listener(|this, _event, _window, cx| {
                                                   this.set_screen(AppScreen::Standings, cx);
                                               }))
                                                      });
    let spinner = ProgressCircle::new("loading-progress").with_size(Size::Small)
                                                         .loading(true);
    let rows = (0..SKELETON_ROWS).map(|ix| {
                                     div().debug_selector(move || format!("loading-skeleton-{ix}"))
                                          .child(Skeleton::new().h(px(18.0)).rounded(px(6.0)))
                                 });

    div().flex()
         .flex_col()
         .gap(px(20.0))
         .children(back_button)
         .child(render_hero(t!("loading.competition").to_string(),
                            screen.label(),
                            spinner,
                            cx))
         .child(div().flex()
                     .flex_col()
                     .gap(px(12.0))
                     .p(px(20.0))
                     .rounded(px(16.0))
                     .bg(colors.surface)
                     .border_1()
                     .border_color(colors.border)
                     .children(rows))
         .into_any_element()
}
