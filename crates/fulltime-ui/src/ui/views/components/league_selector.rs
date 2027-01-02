//! League/competition selector row, rendered under the header on every
//! screen. Replaces the header's old static 5-league tab bar: leagues are
//! now whatever plugins are actually loaded, not a fixed list - see
//! `ui::plugin_manager::PluginManager::available_leagues`.
//!
//! Left to right: a searchable League combobox (one entry per loaded plugin)
//! and the [`SeasonPickerState`] over that plugin's competitions.
//! Selecting in either updates `RootView`'s selection and triggers a live
//! standings fetch - see `RootView::select_league`/`select_competition`.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::combobox::{Combobox, ComboboxState};
use gpui_kit::component::searchable_list::{SearchableListItem, SearchableVec};
use gpui_kit::component::{Disableable as _, IndexPath};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, SharedString, div, px};
use rust_i18n::t;

use crate::data::theme::ColorTokens;
use crate::ui::plugin_manager::LeagueSummary;
use crate::ui::views::components::season_picker::SeasonPickerState;
use crate::ui::views::root_view::RootView;

/// A league combobox row: one entry per loaded plugin.
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueItem {
    pub plugin_id:    String,
    pub display_name: SharedString,
}

impl SearchableListItem for LeagueItem {
    type Value = String;

    fn title(&self) -> SharedString {
        self.display_name.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.plugin_id
    }
}

impl From<LeagueSummary> for LeagueItem {
    fn from(league: LeagueSummary) -> Self {
        Self { plugin_id:    league.plugin_id,
               display_name: league.display_name.into(), }
    }
}

/// Combobox state type for the league selector.
pub type LeagueComboboxState = ComboboxState<SearchableVec<LeagueItem>>;
/// Finds `plugin_id`'s index among `items`, for seeding a league combobox's
/// selection.
pub fn league_index(items: &[LeagueItem], plugin_id: &str) -> Option<IndexPath> {
    items.iter()
         .position(|item| item.plugin_id == plugin_id)
         .map(IndexPath::new)
}

pub fn render_league_selector(colors: &ColorTokens,
                              league_combobox: &Entity<LeagueComboboxState>,
                              season_picker: &Entity<SeasonPickerState>, show_competition: bool,
                              fallback_message: Option<SharedString>, can_refresh: bool,
                              cx: &mut Context<RootView>)
                              -> AnyElement {
    let content: AnyElement = if let Some(message) = fallback_message {
        div().text_size(px(12.0))
             .text_color(colors.text_tertiary)
             .child(message)
             .into_any_element()
    }
    else {
        div().flex()
             .items_center()
             .gap(px(12.0))
             .child(div().w(px(220.0)).child(
                 Combobox::new(league_combobox).placeholder(t!("league_selector.select_league").to_string())
                                               .search_placeholder(t!("league_selector.search").to_string()),
             ))
             .when(show_competition, |this| {
                 this.child(div().w(px(280.0)).child(season_picker.clone()))
             })
             .into_any_element()
    };

    div().flex()
         .items_center()
         .px(px(20.0))
         .py(px(12.0))
         .border_b_1()
         .border_color(colors.border)
         .bg(colors.surface)
         .justify_between()
         .child(content)
         .child(Button::new("competition-refresh").ghost()
                                                  .compact()
                                                  .label(t!("league_selector.refresh").to_string())
                                                  .disabled(!can_refresh)
                                                  .on_click(cx.listener(|this, _event, _window, cx| {
                                                                  this.refresh_competition(cx);
                                                              })))
         .into_any_element()
}
