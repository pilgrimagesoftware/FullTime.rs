//! Fetches the selected competition's data on the background executor.

use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::{AsyncApp, Context, Entity, Task};
use rust_i18n::t;

use super::RootView;
use crate::ui::activity::{ActivityController, ActivityControllerHandle, Status};
use crate::ui::plugin_manager::{
    FixtureSnapshot, PluginManager, PluginManagerHandle, SharedPluginManager, StandingsSnapshot,
    lock_manager,
};
use crate::ui::views::competition_data::{CompetitionData, merge_fixtures};

impl RootView {
    /// Whether the selected competition's data is still being fetched.
    pub fn is_loading(&self) -> bool {
        self.is_loading
    }

    /// Whether there's a competition to fetch and no fetch in flight.
    pub fn can_refresh(&self) -> bool {
        !self.is_loading
        && self.selected_plugin_id.is_some()
        && self.selected_competition_id.is_some()
    }

    /// Fetches the selected competition again, unless a fetch is in flight.
    /// The shown data and selections stay while it runs.
    pub fn refresh_competition(&mut self, cx: &mut Context<Self>) {
        if self.can_refresh() {
            self.start_fetch(cx);
        }
    }

    /// Clears the previous competition's data and starts fetching the
    /// selected one, superseding any fetch still in flight.
    pub(super) fn refetch_competition(&mut self, cx: &mut Context<Self>) {
        self.competition_data = Rc::default();
        self.sync_tables(cx);
        // Selections and open rows refer to the previous competition.
        self.selected_team_id = None;
        self.team_show_all_fixtures = false;
        self.selected_fixture_id = None;
        self.selected_matchday_index = None;
        self.history_open_rows.clear();
        self.start_fetch(cx);
    }

    fn start_fetch(&mut self, cx: &mut Context<Self>) {
        self.fetch_generation += 1;
        let generation = self.fetch_generation;
        self._fetch_task = None;
        self.finish_fetch_activity(Status::Complete, cx);
        self.is_loading = false;
        self.last_fetch_error = None;
        cx.notify();

        let (Some(plugin_id), Some(competition_id)) =
            (self.selected_plugin_id.clone(), self.selected_competition_id.clone())
        else {
            return;
        };
        let Some(manager) = cx.try_global::<PluginManagerHandle>()
                              .map(|handle| Arc::clone(&handle.0))
        else {
            return;
        };

        self.is_loading = true;
        self.active_fetch_activity =
            activity(cx).map(|activity| {
                            let label = t!("activity.loading_competition");
                            activity.update(cx, |controller, cx| controller.start(label, cx))
                        });
        let ids = (plugin_id, competition_id);
        self._fetch_task =
            Some(cx.spawn(async move |this, cx| {
                       // One background task per call, so a superseded fetch
                       // stops at the next call boundary
                       // and the lock is free between calls.
                       let standings =
                           call(cx, &manager, &ids, |m, p, c| m.fetch_standings(p, c)).await;
                       let fixtures =
                           call(cx, &manager, &ids, |m, p, c| m.fetch_fixtures(p, c)).await;
                       let results =
                           call(cx, &manager, &ids, |m, p, c| m.fetch_results(p, c)).await;
                       let (data, error) = collect(standings, fixtures, results);
                       // Fails only if the view is gone, leaving nothing to
                       // update.
                       let _ = this.update(cx, |view, cx| {
                                       view.apply_fetch(generation, data, error, cx);
                                   });
                   }));
    }

    /// Shows `data`, and `error` if part of it failed, unless a newer
    /// selection has superseded the fetch. A failed refresh keeps what was
    /// already shown.
    pub(super) fn apply_fetch(&mut self, generation: u64, mut data: CompetitionData,
                              error: Option<String>, cx: &mut Context<Self>) {
        if generation != self.fetch_generation {
            return;
        }
        if error.is_some() {
            // Empty after a switch, so this only matters to a refresh.
            let shown = &self.competition_data;
            data.standings = data.standings.or_else(|| shown.standings.clone());
            data.matches = merge_fixtures(shown.matches.clone(), data.matches);
        }
        let status = error.clone().map_or(Status::Complete, Status::Failed);
        self.finish_fetch_activity(status, cx);
        self.is_loading = false;
        self.last_fetch_error = error.map(Into::into);
        self.competition_data = Rc::new(data);
        self.sync_tables(cx);
        cx.notify();
    }

    fn finish_fetch_activity(&mut self, status: Status, cx: &mut Context<Self>) {
        if let Some(id) = self.active_fetch_activity.take()
           && let Some(activity) = activity(cx)
        {
            activity.update(cx, |controller, cx| controller.finish(id, status, cx));
        }
    }
}

/// Keeps whatever succeeded and joins the distinct error messages.
fn collect(standings: Result<StandingsSnapshot, String>,
           fixtures: Result<Vec<FixtureSnapshot>, String>,
           results: Result<Vec<FixtureSnapshot>, String>)
           -> (CompetitionData, Option<String>) {
    let mut errors: Vec<String> = Vec::new();
    let mut note = |error: String| {
        if !errors.contains(&error) {
            errors.push(error);
        }
    };
    let standings = standings.map_err(&mut note).ok();
    let fixtures = fixtures.map_err(&mut note).unwrap_or_default();
    let results = results.map_err(&mut note).unwrap_or_default();

    let data = CompetitionData { standings,
                                 matches: merge_fixtures(fixtures, results) };
    (data, (!errors.is_empty()).then(|| errors.join(" ")))
}

fn activity(cx: &Context<RootView>) -> Option<Entity<ActivityController>> {
    cx.try_global::<ActivityControllerHandle>()
      .map(|handle| handle.0.clone())
}

/// Runs one plugin call for `(plugin_id, competition_id)` off the UI thread.
fn call<T: Send + 'static>(cx: &AsyncApp, manager: &SharedPluginManager, ids: &(String, String),
                           fetch: fn(&mut dyn PluginManager, &str, &str) -> T)
                           -> Task<T> {
    let manager = Arc::clone(manager);
    let (plugin_id, competition_id) = ids.clone();
    cx.background_executor()
      .spawn(async move { fetch(lock_manager(&manager).as_mut(), &plugin_id, &competition_id) })
}
