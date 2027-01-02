//! Root view: composes the header, league/competition selector, and the
//! active screen's content area.
//!
//! Owns the app-level nav state (active screen, active match tab, open
//! history rows, and the league/competition selection) so the header,
//! selector, and content views can read and mutate it via `cx.listener`/
//! `Entity::update`. The selected competition's standings and matches are
//! fetched once per selection and shared by the Standings, Match, History,
//! Team and Stats screens.

#[cfg(test)]
mod control_tests;
mod fetch;
mod leagues;
#[cfg(test)]
mod table_tests;
#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::rc::Rc;

use gpui_kit::component::combobox::{ComboboxEvent, ComboboxState};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Entity, FocusHandle, Focusable as _, Render, SharedString, Subscription, Task, Window,
    div, px,
};

use crate::data::preferences::{PreferencesStore, UserPreferences};
use crate::data::theme::{FullTimeTheme, ThemeKey};
use crate::ui::actions::RefreshCompetition;
use crate::ui::activity::ActivityControllerHandle;
use crate::ui::app_state::{AppScreen, MatchTab};
use crate::ui::views::club_table::{ClubRow, ClubTableState, new_form_table, new_standings_table};
use crate::ui::views::competition_data::{
    CompetitionData, effective_matchday_index, group_matchdays,
};
use crate::ui::views::competition_stats::compute_league_stats;
use crate::ui::views::components::fetch_error_banner::render_fetch_error_banner;
use crate::ui::views::components::league_selector::{LeagueComboboxState, render_league_selector};
use crate::ui::views::components::loading::render_loading_screen;
use crate::ui::views::components::season_picker::{SeasonPickerState, SeasonSelected};
use crate::ui::views::header::render_header;
use crate::ui::views::history::render_history_screen;
use crate::ui::views::match_view::render_match_screen;
use crate::ui::views::player::render_player_screen;
use crate::ui::views::plugins::render_plugins_screen;
use crate::ui::views::standings::{render_standings_screen, standings_rows};
use crate::ui::views::stats::render_stats_screen;
use crate::ui::views::status_bar::{footer_text, render_status_bar};
use crate::ui::views::team::render_team_screen;

/// Top-level GPUI view for the FullTime main window.
pub struct RootView {
    active_screen:                 AppScreen,
    active_match_tab:              MatchTab,
    history_open_rows:             HashSet<usize>,
    /// The screen to return to when the Plugins screen (a status-bar
    /// utility screen, not one of the header's primary nav tabs) is closed.
    /// Only updated when *entering* Plugins from elsewhere — see
    /// [`Self::toggle_plugins_screen`].
    pre_plugins_screen:            AppScreen,
    selected_plugin_id:            Option<String>,
    selected_competition_id:       Option<String>,
    /// The selected competition's fetched data, cached here so re-rendering
    /// doesn't re-fetch over the network every frame.
    competition_data:              Rc<CompetitionData>,
    /// Bumped on every fetch; results from an older value are discarded.
    fetch_generation:              u64,
    /// The in-flight fetch. Replacing it cancels calls not yet started.
    _fetch_task:                   Option<Task<()>>,
    /// Activity log entry of the in-flight fetch.
    active_fetch_activity:         Option<u64>,
    is_loading:                    bool,
    /// Why the last fetch failed, shown in the banner with Retry.
    last_fetch_error:              Option<SharedString>,
    /// Keeps key bindings such as refresh dispatching to this view.
    focus_handle:                  FocusHandle,
    /// Club shown on the Team screen; `None` means the table leader.
    selected_team_id:              Option<String>,
    /// Whether the Team screen lists every fixture of the club.
    team_show_all_fixtures:        bool,
    /// Fixture shown on the Match screen; `None` means the default pick.
    selected_fixture_id:           Option<String>,
    /// Matchday picked in the Standings stepper; `None` means the default one.
    selected_matchday_index:       Option<usize>,
    /// Persisted so sorting, widths and selection survive re-renders; see
    /// [`Self::sync_tables`].
    standings_table:               Entity<ClubTableState>,
    form_table:                    Entity<ClubTableState>,
    league_combobox:               Entity<LeagueComboboxState>,
    season_picker:                 Entity<SeasonPickerState>,
    /// Shown in place of the comboboxes while the plugin host is unavailable
    /// or no leagues are loaded.
    league_selector_fallback:      Option<SharedString>,
    _league_combobox_subscription: Subscription,
    _season_picker_subscription:   Subscription,
    /// Re-renders the status bar's activity/alerts buttons when the
    /// activity log changes. `None` if the activity controller isn't
    /// installed (shouldn't happen outside tests — `app::run` installs it
    /// unconditionally before opening the window).
    _activity_subscription:        Option<Subscription>,
}

impl RootView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let league_items = leagues::available(cx);
        let league_selector_fallback = leagues::fallback(&league_items, cx);

        let league_combobox = cx.new(|cx| {
                                    ComboboxState::new(SearchableVec::new(league_items.clone()),
                                                       Vec::new(),
                                                       window,
                                                       cx).searchable(true)
                                });
        let season_picker = cx.new(|cx| SeasonPickerState::new(window, cx));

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
        let season_picker_subscription =
            cx.subscribe(&season_picker,
                         |view, _picker, event: &SeasonSelected, cx| {
                             view.select_competition(event.0.clone(), cx);
                         });

        let activity_subscription = cx.has_global::<ActivityControllerHandle>().then(|| {
                                          let entity = cx.global::<ActivityControllerHandle>().0.clone();
                                          cx.observe(&entity, |_view, _entity, cx| cx.notify())
                                      });

        let standings_table = new_standings_table(window, cx);
        let form_table = new_form_table(window, cx);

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
                              last_fetch_error: None,
                              focus_handle: cx.focus_handle(),
                              selected_team_id: None,
                              team_show_all_fixtures: false,
                              selected_fixture_id: None,
                              selected_matchday_index: None,
                              standings_table,
                              form_table,
                              league_combobox,
                              season_picker,
                              league_selector_fallback,
                              _league_combobox_subscription: league_combobox_subscription,
                              _season_picker_subscription: season_picker_subscription,
                              _activity_subscription: activity_subscription };

        window.focus(&view.focus_handle, cx);
        view.sync_tables(cx);

        // Select the saved league, or else the first one, so the Standings
        // screen shows real data without opening the selector first.
        view.restore_selection(&league_items, window, cx);

        view
    }

    /// Loads the current competition data into the tables. Call whenever
    /// `competition_data` changes.
    fn sync_tables(&mut self, cx: &mut Context<Self>) {
        let standings = standings_rows(&self.competition_data);
        let form = (1..).zip(&compute_league_stats(&self.competition_data).form_table)
                        .map(|(position, row)| ClubRow::form(position, row))
                        .collect();
        for (table, rows) in [(&self.standings_table, standings), (&self.form_table, form)] {
            table.update(cx, |table, cx| {
                     table.delegate_mut().set_rows(rows);
                     // Positions now belong to other rows.
                     table.clear_selection(cx);
                     table.refresh(cx);
                 });
        }
    }

    /// Takes focus back from a table that's no longer on screen, so key
    /// bindings such as refresh still reach this view.
    fn reclaim_focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        let hidden = [(&self.standings_table, AppScreen::Standings),
                      (&self.form_table, AppScreen::Stats)];
        if hidden.into_iter()
                 .any(|(table, screen)| {
                     screen != self.active_screen && table.focus_handle(cx).is_focused(window)
                 })
        {
            window.focus(&self.focus_handle, cx);
        }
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

    /// Selects `competition_id` within the currently-selected league and
    /// fetches its data.
    pub fn select_competition(&mut self, competition_id: String, cx: &mut Context<Self>) {
        self.season_picker.update(cx, |picker, cx| {
                              picker.set_selected(competition_id.clone(), cx);
                          });
        self.selected_competition_id = Some(competition_id);
        self.save_selection(cx);
        self.refetch_competition(cx);
    }

    /// Shows `team_id` on the Team screen.
    pub fn open_team(&mut self, team_id: String, cx: &mut Context<Self>) {
        self.selected_team_id = Some(team_id);
        self.team_show_all_fixtures = false;
        self.set_screen(AppScreen::Team, cx);
    }

    /// Switches the Team screen between recent and all fixtures.
    pub fn toggle_team_all_fixtures(&mut self, cx: &mut Context<Self>) {
        self.team_show_all_fixtures = !self.team_show_all_fixtures;
        cx.notify();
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

    /// Replaces the set of expanded History matchdays.
    pub fn set_history_rows(&mut self, open: &[usize], cx: &mut Context<Self>) {
        self.history_open_rows = open.iter().copied().collect();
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
        Self::save_preferences(cx, |preferences| preferences.theme = next_key);
        cx.notify();
    }

    fn save_selection(&self, cx: &mut Context<Self>) {
        let plugin_id = self.selected_plugin_id.clone();
        let competition_id = self.selected_competition_id.clone();
        Self::save_preferences(cx, |preferences| {
            preferences.selected_plugin_id = plugin_id;
            preferences.selected_competition_id = competition_id;
        });
    }

    /// Does nothing if no [`PreferencesStore`] is installed.
    fn save_preferences(cx: &mut Context<Self>, mutate: impl FnOnce(&mut UserPreferences)) {
        if cx.has_global::<PreferencesStore>() {
            cx.global_mut::<PreferencesStore>().update(mutate);
        }
    }
}

impl Render for RootView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.reclaim_focus(window, cx);
        let theme = cx.global::<FullTimeTheme>().clone();
        let colors = theme.colors.clone();
        let active_screen = self.active_screen;
        let active_match_tab = self.active_match_tab;
        let history_open_rows = self.history_open_rows.clone();
        let data = Rc::clone(&self.competition_data);
        let team_id = self.selected_team_id.clone();
        let show_all_fixtures = self.team_show_all_fixtures;
        let fixture_id = self.selected_fixture_id.clone();
        let matchday = self.selected_matchday_index;
        let is_loading = self.is_loading;
        let show_competition = self.selected_plugin_id.is_some();
        let can_refresh = self.can_refresh();
        let fetch_error = self.last_fetch_error
                              .clone()
                              .filter(|_| {
                                  matches!(active_screen,
                                           AppScreen::Standings
                                           | AppScreen::Match
                                           | AppScreen::History
                                           | AppScreen::Team
                                           | AppScreen::Stats)
                              })
                              .map(|message| render_fetch_error_banner(message, cx));

        div().flex()
             .flex_col()
             .size_full()
             .bg(colors.desktop_bg)
             .track_focus(&self.focus_handle)
             .on_action(cx.listener(|this, _: &RefreshCompetition, _window, cx| {
                              this.refresh_competition(cx);
                          }))
             .child(render_header(&colors, active_screen, theme.key, cx))
             .child(render_league_selector(&colors,
                                           &self.league_combobox,
                                           &self.season_picker,
                                           show_competition,
                                           self.league_selector_fallback.clone(),
                                           can_refresh,
                                           cx))
             .child(div().id("content-area")
                         .flex()
                         .flex_col()
                         .flex_1()
                         .min_h(px(0.0))
                         .overflow_y_scroll()
                         .p(px(20.0))
                         .gap(px(20.0))
                         .children(fetch_error)
                         .child(match active_screen {
                                    // Player and Plugins don't use competition data.
                                    AppScreen::Standings
                                    | AppScreen::Match
                                    | AppScreen::History
                                    | AppScreen::Team
                                    | AppScreen::Stats
                                        if is_loading
                                           && data.standings.is_none()
                                           && data.matches.is_empty() =>
                                    {
                                        render_loading_screen(&colors, active_screen, cx)
                                    }
                                    AppScreen::Standings => {
                                        render_standings_screen(&colors,
                                                                &data,
                                                                matchday,
                                                                &self.standings_table,
                                                                cx)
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
                                    AppScreen::Team => render_team_screen(&colors,
                                                                          &data,
                                                                          team_id.as_deref(),
                                                                          show_all_fixtures,
                                                                          cx),
                                    AppScreen::Stats => {
                                        render_stats_screen(&colors, &data, &self.form_table, cx)
                                    }
                                    AppScreen::Plugins => {
                                        render_plugins_screen(&colors, cx).into_any_element()
                                    }
                                }))
             .child(render_status_bar(&colors,
                                      active_screen,
                                      footer_text(&data, is_loading),
                                      can_refresh,
                                      cx))
    }
}
