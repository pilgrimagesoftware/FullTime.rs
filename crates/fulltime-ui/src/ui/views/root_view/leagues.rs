//! Keeps the league/competition comboboxes in step with the loaded plugins.

use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::{App, Context, SharedString, Window};
use rust_i18n::t;

use super::RootView;
use crate::ui::plugin_manager::PluginManagerHandle;
use crate::ui::views::components::league_selector::{
    CompetitionItem, LeagueItem, competition_index, league_index,
};

/// The leagues currently offered by loaded plugins.
pub(super) fn available(cx: &App) -> Vec<LeagueItem> {
    cx.try_global::<PluginManagerHandle>()
      .map(|handle| handle.lock().available_leagues())
      .unwrap_or_default()
      .into_iter()
      .map(LeagueItem::from)
      .collect()
}

/// The message to show instead of the comboboxes, if there's nothing to pick.
pub(super) fn fallback(leagues: &[LeagueItem], cx: &App) -> Option<SharedString> {
    let key = if !cx.has_global::<PluginManagerHandle>() {
        "league_selector.unavailable"
    }
    else if leagues.is_empty() {
        "league_selector.none_loaded"
    }
    else {
        return None;
    };
    Some(t!(key).to_string().into())
}

impl RootView {
    /// Selects `plugin_id` as the active league, auto-selecting its most
    /// recent competition, and fetches that competition's data.
    pub fn select_league(&mut self, plugin_id: String, window: &mut Window,
                         cx: &mut Context<Self>) {
        let leagues = available(cx);
        let competitions: Vec<CompetitionItem> =
            cx.try_global::<PluginManagerHandle>()
              .map(|handle| handle.lock().competitions(&plugin_id))
              .unwrap_or_default()
              .into_iter()
              .map(CompetitionItem::from)
              .collect();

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

    /// Re-reads the available leagues after a plugin is enabled or disabled.
    /// The current selection is kept (without refetching) while its plugin is
    /// still loaded; otherwise the first remaining league is selected.
    pub fn refresh_leagues(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let leagues = available(cx);
        self.league_selector_fallback = fallback(&leagues, cx);
        let selected_ix = self.selected_plugin_id
                              .as_deref()
                              .and_then(|id| league_index(&leagues, id));
        let first = leagues.first().map(|league| league.plugin_id.clone());

        self.league_combobox.update(cx, |state, cx| {
                                state.set_items(SearchableVec::new(leagues), window, cx);
                                state.set_selected_indices(selected_ix, window, cx);
                            });

        match (selected_ix, first) {
            (Some(_), _) => cx.notify(),
            (None, Some(plugin_id)) => self.select_league(plugin_id, window, cx),
            (None, None) => {
                self.selected_plugin_id = None;
                self.selected_competition_id = None;
                self.competition_combobox.update(cx, |state, cx| {
                                             state.set_items(SearchableVec::new(Vec::new()),
                                                             window,
                                                             cx);
                                             state.set_selected_indices(None, window, cx);
                                         });
                // Supersedes any fetch in flight and clears the data.
                self.refetch_competition(cx);
            }
        }
    }
}
