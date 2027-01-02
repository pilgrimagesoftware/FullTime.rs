//! Bridges `fulltime-core`'s [`PluginHost`]/[`PluginRegistry`] into
//! `fulltime-ui`'s [`PluginManager`] trait, so the Plugins screen can list
//! and toggle real plugins without `fulltime-ui` depending on `wasmtime` or
//! `fulltime-plugin-api` — see that trait's own doc comment for why.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use fulltime_ui::ui::activity::{ActivityControllerHandle, Status};
use fulltime_ui::ui::plugin_manager::{
    CompetitionSummary, FetchFailure, FixtureSnapshot, FixtureStatusSnapshot, LeagueSummary,
    PluginManager, PluginManagerHandle, PluginSummary, ScoreSnapshot, StandingsRowSnapshot,
    StandingsSnapshot,
};
use gpui_kit::App;

use crate::constants::{GITHUB_API_BASE, UPDATE_CHECK_TIMEOUT};
use crate::plugin_host::auth::DefaultCredentialStore;
use crate::plugin_host::registry::PluginRegistry;
use crate::plugin_host::update::{check_for_updates, update_client};
use crate::plugin_host::{Fixture, FixtureStatus, PluginHost, PluginHostError, ProviderError};

/// Records `label`/`status` into the activity log, if the controller is
/// installed (see `fulltime_ui::ui::activity::install`, called before
/// [`build`] in `app::run`). A no-op otherwise, so this never panics if the
/// activity controller isn't wired up (e.g. in a future headless build).
fn record_activity(cx: &mut App, label: impl Into<String>, status: Status) {
    let Some(entity) = cx.try_global::<ActivityControllerHandle>()
                         .map(|handle| handle.0.clone())
    else {
        return;
    };
    entity.update(cx, |controller, cx| controller.record(label, status, cx));
}

/// Reduces a host error to a user-safe category; the detail is only logged.
fn fetch_failure(error: &PluginHostError) -> FetchFailure {
    match error {
        PluginHostError::NotLoaded { .. } => FetchFailure::NotLoaded,
        PluginHostError::ProviderError { source, .. } => match source {
            ProviderError::NetworkFailure(_) => FetchFailure::Network,
            ProviderError::RateLimited(_) => FetchFailure::RateLimited,
            ProviderError::SchemaMappingFailure(_) => FetchFailure::BadData,
        },
        _ => FetchFailure::Internal,
    }
}

/// Logs a failed fetch and returns the message to show for it.
fn report(error: &PluginHostError, what: &str, plugin_id: &str, competition_id: &str) -> String {
    tracing::warn!(%plugin_id, %competition_id, %error, "failed to fetch {what}");
    fetch_failure(error).message()
}

/// Converts a fixture fetch into UI snapshots.
fn fixture_snapshots(result: Result<Vec<Fixture>, PluginHostError>, what: &str, plugin_id: &str,
                     competition_id: &str)
                     -> Result<Vec<FixtureSnapshot>, String> {
    result.map(|fixtures| fixtures.into_iter().map(fixture_snapshot).collect())
          .map_err(|error| report(&error, what, plugin_id, competition_id))
}

fn fixture_snapshot(fixture: Fixture) -> FixtureSnapshot {
    let status = match fixture.status {
        FixtureStatus::Scheduled => FixtureStatusSnapshot::Scheduled,
        FixtureStatus::Live => FixtureStatusSnapshot::Live,
        FixtureStatus::Finished => FixtureStatusSnapshot::Finished,
        FixtureStatus::Postponed => FixtureStatusSnapshot::Postponed,
        FixtureStatus::Cancelled => FixtureStatusSnapshot::Cancelled,
    };

    FixtureSnapshot { id: fixture.id,
                      group: fixture.group,
                      kickoff: fixture.kickoff,
                      home_team_id: fixture.home_team.id,
                      home_name: fixture.home_team.name,
                      home_short_name: fixture.home_team.short_name,
                      away_team_id: fixture.away_team.id,
                      away_name: fixture.away_team.name,
                      away_short_name: fixture.away_team.short_name,
                      venue: fixture.venue,
                      status,
                      score: fixture.score.map(|score| ScoreSnapshot { home: score.home,
                                                                       away: score.away, }) }
}

struct FulltimePluginManager {
    host:        PluginHost,
    registry:    PluginRegistry,
    /// Why each enabled plugin is not loaded, keyed by plugin id.
    load_errors: HashMap<String, String>,
}

/// The first line of `error`; the full chain stays in the log.
fn concise(error: &impl std::fmt::Display) -> String {
    error.to_string()
         .lines()
         .next()
         .unwrap_or_default()
         .to_owned()
}

impl FulltimePluginManager {
    /// Loads every enabled plugin, remembering the ones that fail.
    fn load(mut host: PluginHost, registry: PluginRegistry)
            -> (Self, Vec<(String, PluginHostError)>) {
        let failures = registry.load_enabled(&mut host);
        let load_errors = failures.iter()
                                  .map(|(id, error)| (id.clone(), concise(error)))
                                  .collect();
        (Self { host,
                registry,
                load_errors },
         failures)
    }
}

impl PluginManager for FulltimePluginManager {
    fn list(&self) -> Vec<PluginSummary> {
        self.registry
            .discovered()
            .map(|(id, plugin)| {
                let latest = self.registry.updates().get(id);
                PluginSummary { id:             id.to_owned(),
                                version:        plugin.manifest.version.clone(),
                                enabled:        self.registry.is_enabled(id),
                                latest_version: latest.map(|version| version.to_string()),
                                load_error:     self.load_errors.get(id).cloned(), }
            })
            .collect()
    }

    fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<(), String> {
        let result = if enabled {
            self.registry
                .enable(&mut self.host, id)
                .map_err(|error| error.to_string())
        }
        else {
            self.registry
                .disable(&mut self.host, id)
                .map_err(|error| error.to_string())
        };

        match &result {
            Ok(()) => {
                self.load_errors.remove(id);
            }
            Err(error) if enabled => {
                self.load_errors.insert(id.to_owned(), concise(error));
            }
            // A failed disable says nothing about whether the plugin loads.
            Err(_) => {}
        }

        result.inspect_err(|error| {
                  tracing::warn!(plugin_id = id, %error, "failed to toggle plugin enabled state");
              })
    }

    fn available_leagues(&self) -> Vec<LeagueSummary> {
        let locale = rust_i18n::locale();
        self.registry
            .discovered()
            .filter(|(id, _)| self.host.is_loaded(id))
            .map(|(id, plugin)| LeagueSummary { plugin_id:    id.to_owned(),
                                                display_name: plugin.manifest
                                                                    .localized_name(&locale)
                                                                    .to_owned(), })
            .collect()
    }

    fn competitions(&mut self, plugin_id: &str) -> Vec<CompetitionSummary> {
        let mut competitions = match self.host.list_competitions(plugin_id) {
            Ok(competitions) => competitions,
            Err(error) => {
                tracing::warn!(%plugin_id, %error, "failed to list competitions");
                return Vec::new();
            }
        };

        // Sort most-recent-first, using the trailing numeric component of
        // the competition id as a recency heuristic (e.g. Plugins/
        // Bundesliga issues `bl1-<season>` ids) — the canonical schema has
        // no structured season field to sort on instead.
        competitions.sort_by_key(|competition| {
                        std::cmp::Reverse(competition.id
                                                     .rsplit('-')
                                                     .next()
                                                     .and_then(|suffix| suffix.parse::<u32>().ok())
                                                     .unwrap_or(0))
                    });

        competitions.into_iter()
                    .map(|competition| CompetitionSummary { id:   competition.id,
                                                            name: competition.name, })
                    .collect()
    }

    fn fetch_standings(&mut self, plugin_id: &str, competition_id: &str)
                       -> Result<StandingsSnapshot, String> {
        let standings =
            self.host
                .fetch_standings(plugin_id, competition_id)
                .map_err(|error| report(&error, "standings", plugin_id, competition_id))?;

        let rows = standings.groups
                            .into_iter()
                            .flat_map(|group| group.rows)
                            .map(|row| StandingsRowSnapshot { team_id:         row.team.id,
                                                              team_name:       row.team.name,
                                                              team_short_name: row.team.short_name,
                                                              rank:            row.rank,
                                                              played:          row.played,
                                                              won:             row.won,
                                                              drawn:           row.drawn,
                                                              lost:            row.lost,
                                                              goals_for:       row.goals_for,
                                                              goals_against:   row.goals_against,
                                                              points:          row.points, })
                            .collect();

        let competition_name = self.competitions(plugin_id)
                                   .into_iter()
                                   .find(|competition| competition.id == competition_id)
                                   .map(|competition| competition.name)
                                   .unwrap_or_default();

        Ok(StandingsSnapshot { competition_name,
                               rows })
    }

    fn fetch_fixtures(&mut self, plugin_id: &str, competition_id: &str)
                      -> Result<Vec<FixtureSnapshot>, String> {
        let result = self.host.fetch_fixtures(plugin_id, competition_id);
        fixture_snapshots(result, "fixtures", plugin_id, competition_id)
    }

    fn fetch_results(&mut self, plugin_id: &str, competition_id: &str)
                     -> Result<Vec<FixtureSnapshot>, String> {
        let result = self.host.fetch_results(plugin_id, competition_id);
        fixture_snapshots(result, "results", plugin_id, competition_id)
    }
}

/// `~/Library/Application Support/com.pilgrimagesoftware.fulltime` on
/// macOS (matching `logging::platform_log_dir`'s bundle-identifier
/// convention, but under Application Support rather than Logs), or the
/// platform-equivalent local-data directory elsewhere.
pub(super) fn app_data_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        dirs::home_dir().map(|home| {
                            home.join("Library/Application Support/com.pilgrimagesoftware.fulltime")
                        })
                        .unwrap_or_else(|| PathBuf::from("/tmp/com.pilgrimagesoftware.fulltime"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        dirs::data_local_dir()
            .map(|dir| dir.join("com.pilgrimagesoftware.fulltime"))
            .unwrap_or_else(|| PathBuf::from("/tmp/com.pilgrimagesoftware.fulltime"))
    }
}

/// Checks for newer plugin releases in the background, then redraws so the
/// Plugins screen shows them. Never delays startup; the request task ends with
/// the host's runtime.
fn start_update_check(cx: &mut App, host: &PluginHost, registry: &PluginRegistry) {
    let candidates = registry.update_candidates();
    if candidates.is_empty() {
        return;
    }
    let client = match update_client(UPDATE_CHECK_TIMEOUT) {
        Ok(client) => client,
        Err(error) => {
            tracing::warn!(%error, "skipping plugin update check");
            return;
        }
    };
    let check = host.spawn(check_for_updates(client,
                                             GITHUB_API_BASE.to_owned(),
                                             candidates,
                                             registry.updates().clone()));
    cx.spawn(async move |cx| {
          if check.await.is_ok() {
              cx.update(|cx| cx.refresh_windows());
          }
      })
      .detach();
}

/// Builds the real plugin manager: discovers bundled and user-installed
/// plugins and loads the enabled ones into a fresh [`PluginHost`]. Returns a
/// handle ready for `cx.set_global`; no standings fetch happens here
/// anymore — the league/competition selector fetches on demand once the
/// window is up (see `ui::views::root_view::RootView::new`).
///
/// A plugin that fails to load at startup is logged and skipped rather than
/// failing the whole app, matching the registry's own discovery behavior.
/// Every *discovered* plugin's load outcome (success or failure) is also
/// recorded into the activity log — see `fulltime_ui::ui::activity::install`,
/// which callers must have already run on `cx` before calling this, so the
/// entries have somewhere to land. A plugin that fails discovery itself
/// (e.g. an invalid manifest) never reaches this function's loop and so has
/// no activity entry, only the registry's own `tracing::warn!`.
///
/// # Errors
/// Returns an error only if the [`PluginHost`] or its state file can't be
/// initialized at all — never for an individual plugin failing to load.
pub fn build(cx: &mut App) -> anyhow::Result<PluginManagerHandle> {
    let data_dir = app_data_dir();

    let mut registry = PluginRegistry::new(data_dir.join("plugin_state.json"))?;
    registry.discover_bundled();
    registry.discover_user_installed(&data_dir.join("plugins"));

    let credentials = DefaultCredentialStore::new(DefaultCredentialStore::default_path());
    let host = PluginHost::new()?.with_credentials(Arc::new(credentials));
    let (manager, failures) = FulltimePluginManager::load(host, registry);
    let failed_ids: HashSet<&str> = failures.iter().map(|(id, _)| id.as_str()).collect();

    for (plugin_id, error) in &failures {
        tracing::warn!(%plugin_id, %error, "failed to load plugin at startup");
        record_activity(cx,
                        format!("Plugin {plugin_id} failed to load"),
                        Status::Failed(error.to_string()));
    }
    for (plugin_id, _) in
        manager.registry
               .discovered()
               .filter(|(id, _)| manager.registry.is_enabled(id) && !failed_ids.contains(id))
    {
        record_activity(cx, format!("Plugin {plugin_id} loaded"), Status::Complete);
    }

    start_update_check(cx, &manager.host, &manager.registry);

    Ok(PluginManagerHandle::new(manager))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin_host::test_support::build_fixture;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// A manager over the fixture plugin with an unloadable component, plus
    /// the component's path and the bytes that repair it.
    fn broken_fixture(
        dir: &std::path::Path)
        -> Result<(FulltimePluginManager, PathBuf, PathBuf), Box<dyn std::error::Error>> {
        let (manifest, wasm) = build_fixture()?;
        let plugin_dir = dir.join("plugins/fixture");
        std::fs::create_dir_all(&plugin_dir)?;
        std::fs::copy(manifest, plugin_dir.join("manifest.toml"))?;
        let component = plugin_dir.join("plugin.wasm");
        std::fs::write(&component, b"not wasm")?;

        let mut registry = PluginRegistry::new(dir.join("state.json"))?;
        registry.discover_user_installed(&dir.join("plugins"));
        let (manager, _) = FulltimePluginManager::load(PluginHost::new()?, registry);
        Ok((manager, component, wasm))
    }

    fn load_error(manager: &FulltimePluginManager) -> Option<String> {
        manager.list()
               .into_iter()
               .find_map(|plugin| plugin.load_error)
    }

    #[test]
    fn a_startup_load_failure_is_listed() -> TestResult {
        let dir = tempfile::tempdir()?;
        let (manager, ..) = broken_fixture(dir.path())?;

        assert!(load_error(&manager).is_some_and(|error| error.contains("fixture")));
        Ok(())
    }

    #[test]
    fn disabling_clears_the_load_error() -> TestResult {
        let dir = tempfile::tempdir()?;
        let (mut manager, ..) = broken_fixture(dir.path())?;

        manager.set_enabled("fixture", false)?;

        assert_eq!(load_error(&manager), None);
        Ok(())
    }

    #[test]
    fn enabling_records_a_failure_and_clears_it_on_success() -> TestResult {
        let dir = tempfile::tempdir()?;
        let (mut manager, component, wasm) = broken_fixture(dir.path())?;
        manager.set_enabled("fixture", false)?;

        assert!(manager.set_enabled("fixture", true).is_err());
        assert!(load_error(&manager).is_some());

        std::fs::copy(wasm, component)?;
        manager.set_enabled("fixture", true)?;
        assert_eq!(load_error(&manager), None);
        Ok(())
    }

    #[test]
    fn host_errors_reduce_to_user_safe_categories() {
        let not_loaded = PluginHostError::NotLoaded { plugin_id: "secret-id".into(), };
        let trap = PluginHostError::Call { plugin_id: "secret-id".into(),
                                           source:    anyhow::anyhow!("wasm backtrace"), };

        assert_eq!(fetch_failure(&not_loaded), FetchFailure::NotLoaded);
        assert_eq!(fetch_failure(&trap), FetchFailure::Internal);
        assert!(!fetch_failure(&trap).message().contains("backtrace"));
    }
}
