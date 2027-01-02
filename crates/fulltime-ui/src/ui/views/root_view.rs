//! Root view: composes the header, league/competition selector, and the
//! active screen's content area.
//!
//! Owns the app-level nav state (active screen, active match tab, open
//! history rows, and the league/competition selection) so the header,
//! selector, and content views can read and mutate it via `cx.listener`/
//! `Entity::update`. The selected competition's standings and matches are
//! fetched once per selection and shared by the Standings, Match, History and
//! Team screens.

mod fetch;
#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::rc::Rc;

use gpui_kit::component::combobox::{ComboboxEvent, ComboboxState};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Render, SharedString, Subscription, Task, Window, div, px};
use rust_i18n::t;

use crate::data::theme::{FullTimeTheme, ThemeKey};
use crate::ui::activity::ActivityControllerHandle;
use crate::ui::app_state::{AppScreen, MatchTab};
use crate::ui::plugin_manager::PluginManagerHandle;
use crate::ui::views::competition_data::{
    CompetitionData, effective_matchday_index, group_matchdays,
};
use crate::ui::views::components::league_selector::{
    CompetitionComboboxState, CompetitionItem, LeagueComboboxState, LeagueItem, competition_index,
    league_index, render_league_selector,
};
use crate::ui::views::components::loading::render_loading_screen;
use crate::ui::views::header::render_header;
use crate::ui::views::history::render_history_screen;
use crate::ui::views::match_view::render_match_screen;
use crate::ui::views::player::render_player_screen;
use crate::ui::views::plugins::render_plugins_screen;
use crate::ui::views::standings::render_standings_screen;
use crate::ui::views::status_bar::{footer_text, render_status_bar};
use crate::ui::views::team::render_team_screen;

/// Top-level GPUI view for the FullTime main window.
pub struct RootView {
    active_screen:                      AppScreen,
    active_match_tab:                   MatchTab,
    history_open_rows:                  HashSet<usize>,
    /// The screen to return to when the Plugins screen (a status-bar
    /// utility screen, not one of the header's primary nav tabs) is closed.
    /// Only updated when *entering* Plugins from elsewhere — see
    /// [`Self::toggle_plugins_screen`].
    pre_plugins_screen:                 AppScreen,
    selected_plugin_id:                 Option<String>,
    selected_competition_id:            Option<String>,
    /// The selected competition's fetched data, cached here so re-rendering
    /// doesn't re-fetch over the network every frame.
    competition_data:                   Rc<CompetitionData>,
    /// Bumped on every fetch; results from an older value are discarded.
    fetch_generation:                   u64,
    /// The in-flight fetch. Replacing it cancels calls not yet started.
    _fetch_task:                        Option<Task<()>>,
    /// Activity log entry of the in-flight fetch.
    active_fetch_activity:              Option<u64>,
    is_loading:                         bool,
    /// Club shown on the Team screen; `None` means the table leader.
    selected_team_id:                   Option<String>,
    /// Fixture shown on the Match screen; `None` means the default pick.
    selected_fixture_id:                Option<String>,
    /// Matchday picked in the Standings stepper; `None` means the default one.
    selected_matchday_index:            Option<usize>,
    league_combobox:                    Entity<LeagueComboboxState>,
    competition_combobox:               Entity<CompetitionComboboxState>,
    /// Set once at construction if the plugin host is unavailable or no
    /// leagues are loaded; `render_league_selector` shows this in place of
    /// the comboboxes. Leagues are only enumerated at startup - see
    /// `docs/openspec.md`'s scope note on live plugin enable/disable not yet
    /// refreshing this list.
    league_selector_fallback:           Option<SharedString>,
    _league_combobox_subscription:      Subscription,
    _competition_combobox_subscription: Subscription,
    /// Re-renders the status bar's activity/alerts buttons when the
    /// activity log changes. `None` if the activity controller isn't
    /// installed (shouldn't happen outside tests — `app::run` installs it
    /// unconditionally before opening the window).
    _activity_subscription:             Option<Subscription>,
}

impl RootView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (league_items, league_selector_fallback) = if !cx.has_global::<PluginManagerHandle>() {
            (Vec::new(), Some(SharedString::from(t!("league_selector.unavailable").to_string())))
        }
        else {
            let leagues: Vec<LeagueItem> = cx.global::<PluginManagerHandle>()
                                             .lock()
                                             .available_leagues()
                                             .into_iter()
                                             .map(LeagueItem::from)
                                             .collect();
            if leagues.is_empty() {
                (leagues, Some(SharedString::from(t!("league_selector.none_loaded").to_string())))
            }
            else {
                (leagues, None)
            }
        };

        let league_combobox = cx.new(|cx| {
                                    ComboboxState::new(SearchableVec::new(league_items.clone()),
                                                       Vec::new(),
                                                       window,
                                                       cx).searchable(true)
                                });
        let competition_combobox =
            cx.new(|cx| {
                  ComboboxState::new(SearchableVec::new(Vec::<CompetitionItem>::new()),
                                     Vec::new(),
                                     window,
                                     cx).searchable(true)
              });

        let league_combobox_subscription =
            cx.subscribe_in(&league_combobox,
                            window,
                            |view, _emitter, event, window, cx| {
                                if let ComboboxEvent::Confirm(values) = event
                                   && let Some(plugin_id) = values.first().cloned()
                                {
                                    view.select_league(plugin_id, window, cx);
                                }
                            });
        let competition_combobox_subscription =
            cx.subscribe_in(&competition_combobox,
                            window,
                            |view, _emitter, event, _window, cx| {
                                if let ComboboxEvent::Confirm(values) = event
                                   && let Some(competition_id) = values.first().cloned()
                                {
                                    view.select_competition(competition_id, cx);
                                }
                            });

        let activity_subscription = cx.has_global::<ActivityControllerHandle>().then(|| {
                                          let entity = cx.global::<ActivityControllerHandle>().0.clone();
                                          cx.observe(&entity, |_view, _entity, cx| cx.notify())
                                      });

        let mut view = Self { active_screen: AppScreen::Standings,
                              active_match_tab: MatchTab::Summary,
                              history_open_rows: HashSet::new(),
                              pre_plugins_screen: AppScreen::Standings,
                              selected_plugin_id: None,
                              selected_competition_id: None,
                              competition_data: Rc::default(),
                              fetch_generation: 0,
                              _fetch_task: None,
                              active_fetch_activity: None,
                              is_loading: false,
                              selected_team_id: None,
                              selected_fixture_id: None,
                              selected_matchday_index: None,
                              league_combobox,
                              competition_combobox,
                              league_selector_fallback,
                              _league_combobox_subscription: league_combobox_subscription,
                              _competition_combobox_subscription:
                                  competition_combobox_subscription,
                              _activity_subscription: activity_subscription };

        // Auto-select the first available league/competition, if any, so
        // the Standings screen shows real data immediately rather than
        // requiring the user to open the selector first.
        if let Some(league) = league_items.into_iter().next() {
            view.select_league(league.plugin_id, window, cx);
        }

        view
    }

    pub fn set_screen(&mut self, screen: AppScreen, cx: &mut Context<Self>) {
        self.active_screen = screen;
        cx.notify();
    }

    /// Opens the Plugins screen (remembering the screen to return to), or
    /// closes it back to whichever screen was active before, if it's
    /// already open. Used by both the status bar's Plugins button and the
    /// Plugins screen's own close button, so the two stay in sync.
    pub fn toggle_plugins_screen(&mut self, cx: &mut Context<Self>) {
        if self.active_screen == AppScreen::Plugins {
            self.active_screen = self.pre_plugins_screen;
        }
        else {
            self.pre_plugins_screen = self.active_screen;
            self.active_screen = AppScreen::Plugins;
        }
        cx.notify();
    }

    /// Selects `plugin_id` as the active league, auto-selecting its most
    /// recent competition, and fetches that competition's data.
    pub fn select_league(&mut self, plugin_id: String, window: &mut Window,
                         cx: &mut Context<Self>) {
        let leagues: Vec<LeagueItem> = if cx.has_global::<PluginManagerHandle>() {
            cx.global::<PluginManagerHandle>()
              .lock()
              .available_leagues()
              .into_iter()
              .map(LeagueItem::from)
              .collect()
        }
        else {
            Vec::new()
        };
        let competitions: Vec<CompetitionItem> = if cx.has_global::<PluginManagerHandle>() {
            cx.global::<PluginManagerHandle>()
              .lock()
              .competitions(&plugin_id)
              .into_iter()
              .map(CompetitionItem::from)
              .collect()
        }
        else {
            Vec::new()
        };

        let league_ix = league_index(&leagues, &plugin_id);
        let competition_id = competitions.first()
                                         .map(|competition| competition.id.clone());
        let competition_ix = competition_id.as_deref()
                                           .and_then(|id| competition_index(&competitions, id));

        self.league_combobox.update(cx, |state, cx| {
                                state.set_selected_indices(league_ix, window, cx)
                            });
        self.competition_combobox.update(cx, |state, cx| {
                                     state.set_items(SearchableVec::new(competitions), window, cx);
                                     state.set_selected_indices(competition_ix, window, cx);
                                 });

        self.selected_plugin_id = Some(plugin_id);
        self.selected_competition_id = competition_id;
        self.refetch_competition(cx);
    }

    /// Selects `competition_id` within the currently-selected league and
    /// fetches its data.
    pub fn select_competition(&mut self, competition_id: String, cx: &mut Context<Self>) {
        self.selected_competition_id = Some(competition_id);
        self.refetch_competition(cx);
    }

    /// Shows `team_id` on the Team screen.
    pub fn open_team(&mut self, team_id: String, cx: &mut Context<Self>) {
        self.selected_team_id = Some(team_id);
        self.set_screen(AppScreen::Team, cx);
    }

    /// Shows `fixture_id` on the Match screen.
    pub fn open_match(&mut self, fixture_id: String, cx: &mut Context<Self>) {
        self.selected_fixture_id = Some(fixture_id);
        self.set_screen(AppScreen::Match, cx);
    }

    /// Moves the Standings stepper `delta` matchdays, stopping at the first
    /// and last.
    pub fn step_matchday(&mut self, delta: isize, cx: &mut Context<Self>) {
        let groups = group_matchdays(&self.competition_data.matches);
        let Some(current) = effective_matchday_index(&groups, self.selected_matchday_index)
        else {
            return;
        };
        let next = current.saturating_add_signed(delta);
        self.selected_matchday_index = effective_matchday_index(&groups, Some(next));
        cx.notify();
    }

    /// Returns the Standings stepper to the default matchday.
    pub fn reset_matchday(&mut self, cx: &mut Context<Self>) {
        self.selected_matchday_index = None;
        cx.notify();
    }

    pub fn set_match_tab(&mut self, tab: MatchTab, cx: &mut Context<Self>) {
        self.active_match_tab = tab;
        cx.notify();
    }

    pub fn toggle_history_row(&mut self, ix: usize, cx: &mut Context<Self>) {
        if !self.history_open_rows.remove(&ix) {
            self.history_open_rows.insert(ix);
        }
        cx.notify();
    }

    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let current = cx.global::<FullTimeTheme>().clone();
        let next_key = match current.key {
            ThemeKey::Pitch => ThemeKey::PitchNight,
            ThemeKey::PitchNight => ThemeKey::Pitch,
        };
        let next_theme = FullTimeTheme::new(next_key, current.fonts.clone());
        cx.update_global::<gpui_kit::component::Theme, _>(|theme, _cx| {
              theme.font_family = next_theme.fonts.body_font.clone();
              crate::data::theme::apply_theme_colors(theme, &next_theme.colors);
          });
        cx.set_global(next_theme);
        cx.notify();
    }
}

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<FullTimeTheme>().clone();
        let colors = theme.colors.clone();
        let active_screen = self.active_screen;
        let active_match_tab = self.active_match_tab;
        let history_open_rows = self.history_open_rows.clone();
        let data = Rc::clone(&self.competition_data);
        let team_id = self.selected_team_id.clone();
        let fixture_id = self.selected_fixture_id.clone();
        let matchday = self.selected_matchday_index;
        let is_loading = self.is_loading;
        let show_competition = self.selected_plugin_id.is_some();

        div().flex()
             .flex_col()
             .size_full()
             .bg(colors.desktop_bg)
             .child(render_header(&colors, active_screen, theme.key, cx))
             .child(render_league_selector(&colors,
                                           &self.league_combobox,
                                           &self.competition_combobox,
                                           show_competition,
                                           self.league_selector_fallback.clone()))
             .child(div().id("content-area")
                         .flex()
                         .flex_col()
                         .flex_1()
                         .min_h(px(0.0))
                         .overflow_y_scroll()
                         .p(px(20.0))
                         .gap(px(20.0))
                         .child(match active_screen {
                                    // Player and Plugins don't use competition data.
                                    AppScreen::Standings
                                    | AppScreen::Match
                                    | AppScreen::History
                                    | AppScreen::Team
                                        if is_loading =>
                                    {
                                        render_loading_screen(&colors, active_screen, cx)
                                    }
                                    AppScreen::Standings => {
                                        render_standings_screen(&colors, &data, matchday, cx)
                                    }
                                    AppScreen::Match => render_match_screen(&colors,
                                                                            &data,
                                                                            fixture_id.as_deref(),
                                                                            active_match_tab,
                                                                            cx),
                                    AppScreen::History => render_history_screen(&colors,
                                                                                &data,
                                                                                &history_open_rows,
                                                                                cx),
                                    AppScreen::Player => {
                                        render_player_screen(&colors, cx).into_any_element()
                                    }
                                    AppScreen::Team => {
                                        render_team_screen(&colors, &data, team_id.as_deref(), cx)
                                    }
                                    AppScreen::Plugins => {
                                        render_plugins_screen(&colors, cx).into_any_element()
                                    }
                                }))
             .child(render_status_bar(&colors, active_screen, footer_text(&data, is_loading), cx))
    }
}
