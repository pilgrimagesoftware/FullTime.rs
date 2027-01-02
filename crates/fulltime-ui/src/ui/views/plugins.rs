//! Plugins screen: lists installed data-provider plugins with an
//! enable/disable switch per plugin. Data comes from the
//! [`PluginManagerHandle`](crate::ui::plugin_manager::PluginManagerHandle)
//! global; see that module for why `fulltime-ui` doesn't own this state
//! directly.

use gpui_kit::component::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::group_box::{GroupBox, GroupBoxVariants as _};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tag::Tag;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, SharedString, Window, div, px};
use rust_i18n::t;

use crate::data::theme::{ColorTokens, FullTimeTheme};
use crate::ui::activity::{ActivityControllerHandle, Status};
use crate::ui::plugin_manager::{PluginManagerHandle, PluginSummary};
use crate::ui::views::root_view::RootView;

#[cfg(test)]
mod tests;

pub fn render_plugins_screen(colors: &ColorTokens, cx: &mut Context<RootView>) -> impl IntoElement {
    let title = div().flex()
                     .items_center()
                     .justify_between()
                     .child(div().text_size(px(20.0))
                                 .font_weight(gpui_kit::FontWeight::BOLD)
                                 .text_color(colors.text_primary)
                                 .child(t!("screen.plugins").to_string()))
                     .child(Button::new("plugins-close").ghost()
                                                        .compact()
                                                        .icon(IconName::Close)
                                                        .tooltip(t!("plugins.close_tooltip").to_string())
                                                        .on_click(cx.listener(
        |this, _event, _window, cx| {
            this.toggle_plugins_screen(cx);
        },
    )));

    let Some(handle) = cx.try_global::<PluginManagerHandle>()
    else {
        return div().flex()
                    .flex_col()
                    .gap(px(20.0))
                    .child(title)
                    .child(div().text_color(colors.text_tertiary)
                                .child(t!("plugins.unavailable").to_string()))
                    .into_any_element();
    };

    let mut plugins = handle.lock().list();
    plugins.sort_by(|a, b| a.id.cmp(&b.id));

    if plugins.is_empty() {
        return div().flex()
                    .flex_col()
                    .gap(px(20.0))
                    .child(title)
                    .child(div().text_color(colors.text_tertiary)
                                .child(t!("plugins.none_installed").to_string()))
                    .into_any_element();
    }

    let mut rows = Vec::with_capacity(plugins.len());
    for plugin in plugins {
        rows.push(render_plugin_row(colors, plugin, cx).into_any_element());
    }

    div().flex()
         .flex_col()
         .gap(px(20.0))
         .child(title)
         .child(div().flex().flex_col().gap(px(12.0)).children(rows))
         .into_any_element()
}

fn render_plugin_row(colors: &ColorTokens, plugin: PluginSummary, cx: &mut Context<RootView>)
                     -> impl IntoElement {
    let id = plugin.id.clone();
    let switch_id: SharedString = format!("plugin-toggle-{}", plugin.id).into();
    let update = plugin.latest_version
                       .map(|latest| update_tag(plugin.id.clone(), &latest));
    let failed = plugin.load_error
                       .is_some()
                       .then(|| failed_tag(plugin.id.clone()));
    let error = plugin.load_error
                      .map(|error| error_line(colors, plugin.id.clone(), error));

    row_card(cx).child(div().flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .gap(px(2.0))
                            .child(div().font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .child(plugin.id.clone()))
                            .child(div().text_size(px(12.0))
                                        .text_color(colors.text_tertiary)
                                        .child(format!("v{}", plugin.version)))
                            .children(error))
                .child(div().flex()
                            .items_center()
                            .gap(px(12.0))
                            .children(update)
                            .children(failed)
                            .child(Switch::new(switch_id).checked(plugin.enabled).on_click(
        cx.listener(move |this, checked, window, cx| {
            this.set_plugin_enabled(&id, *checked, window, cx);
        }),
    )))
}

/// Says that `latest` is available for the plugin `id`.
fn update_tag(id: String, latest: &str) -> impl IntoElement + use<> {
    div().debug_selector(move || format!("plugin-update-{id}"))
         .child(Tag::info().child(t!("plugins.update_available", version = latest).to_string()))
}

/// Marks the plugin `id` as enabled but not loaded.
fn failed_tag(id: String) -> impl IntoElement {
    div().debug_selector(move || format!("plugin-failed-{id}"))
         .child(Tag::danger().child(t!("plugins.failed_to_load").to_string()))
}

/// Why the plugin `id` failed to load.
fn error_line(colors: &ColorTokens, id: String, error: String) -> impl IntoElement + use<> {
    div().debug_selector(move || format!("plugin-error-{id}"))
         .text_size(px(12.0))
         .text_color(colors.text_secondary)
         .child(error)
}

impl RootView {
    /// Toggles a plugin and brings the league/competition selectors in line.
    pub(crate) fn set_plugin_enabled(&mut self, id: &str, enabled: bool, window: &mut Window,
                                     cx: &mut Context<Self>) {
        toggle_plugin(id, enabled, cx);
        self.refresh_leagues(window, cx);
    }
}

/// Enables or disables `id` and records the outcome in the activity log.
fn toggle_plugin(id: &str, enabled: bool, cx: &mut App) {
    // The lock guard is a temporary, released before the activity update.
    let Some(result) = cx.try_global::<PluginManagerHandle>()
                         .map(|handle| handle.lock().set_enabled(id, enabled))
    else {
        return;
    };
    let Some(activity) = cx.try_global::<ActivityControllerHandle>()
                           .map(|handle| handle.0.clone())
    else {
        return;
    };

    let (label, status) = match (result, enabled) {
        (Ok(()), true) => (t!("activity.plugin_enabled", id = id), Status::Complete),
        (Ok(()), false) => (t!("activity.plugin_disabled", id = id), Status::Complete),
        (Err(error), true) => (t!("activity.plugin_enable_failed", id = id), Status::Failed(error)),
        (Err(error), false) => {
            (t!("activity.plugin_disable_failed", id = id), Status::Failed(error))
        }
    };
    activity.update(cx, |controller, cx| controller.record(label, status, cx));
}

/// Bordered, rounded row card via `gpui_kit::component::group_box::GroupBox`,
/// overriding the content container to lay out its children as a
/// space-between row (matching the plugin row's previous hand-rolled
/// `.flex_row().items_center().justify_between()` card) and to match this
/// app's `surface`/`radius.base`/`px(12.0)`-gap tokens rather than
/// `GroupBox`'s defaults.
fn row_card(cx: &App) -> GroupBox {
    let theme = cx.global::<FullTimeTheme>();
    let mut content_style = div().flex_row()
                                 .items_center()
                                 .justify_between()
                                 .bg(theme.colors.surface)
                                 .rounded(theme.radius.base)
                                 .gap(px(12.0));

    GroupBox::new().outline()
                   .content_style(content_style.style().clone())
}
