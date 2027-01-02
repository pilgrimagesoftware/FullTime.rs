//! The interface the Plugins screen (`ui::views::plugins`) uses to list and
//! toggle installed data-provider plugins.
//!
//! `fulltime-ui` has no dependency on `wasmtime`/`fulltime-plugin-api` — the
//! real implementation (backed by `fulltime-core`'s `PluginHost`/
//! `PluginRegistry`) lives in `fulltime-core` and is injected as a
//! [`gpui_kit::Global`] before the main window opens (see
//! `fulltime-core`'s `app::plugin_manager`). This keeps the plugin host
//! runtime out of the UI crate's dependency graph, the same way it has no
//! direct dependency on league-data types.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use gpui_kit::Global;
use rust_i18n::t;

/// A plugin as the Plugins screen displays it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginSummary {
    /// The plugin's manifest-declared `id`. Manifests have no separate
    /// display-name field, so this doubles as the label shown in the UI.
    pub id:             String,
    /// The plugin's own release version (manifest `version` field).
    pub version:        String,
    /// Whether the plugin is currently enabled.
    pub enabled:        bool,
    /// A newer release than `version`, if one has been found.
    pub latest_version: Option<String>,
    /// Why the plugin failed to load, if it is enabled but not running.
    pub load_error:     Option<String>,
}

/// One row of a fetched standings table, mirroring `fulltime-plugin-api`'s
/// canonical `standings-row` shape. The schema has no "recent form" field;
/// it's derived from finished fixtures (see `ui::views::competition_data`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingsRowSnapshot {
    pub team_id:         String,
    pub team_name:       String,
    pub team_short_name: String,
    pub rank:            u16,
    pub played:          u16,
    pub won:             u16,
    pub drawn:           u16,
    pub lost:            u16,
    pub goals_for:       u16,
    pub goals_against:   u16,
    pub points:          u16,
}

/// Lifecycle state of a fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureStatusSnapshot {
    Scheduled,
    Live,
    Finished,
    Postponed,
    Cancelled,
}

/// Final or in-progress score of a fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreSnapshot {
    pub home: u16,
    pub away: u16,
}

/// A scheduled, running or completed match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureSnapshot {
    pub id:              String,
    /// Named matchday or group, absent for some formats.
    pub group:           Option<String>,
    /// RFC 3339 timestamp.
    pub kickoff:         String,
    pub home_team_id:    String,
    pub home_name:       String,
    pub home_short_name: String,
    pub away_team_id:    String,
    pub away_name:       String,
    pub away_short_name: String,
    pub venue:           Option<String>,
    pub status:          FixtureStatusSnapshot,
    pub score:           Option<ScoreSnapshot>,
}

/// A fetched standings table for one competition, single-group only (the
/// Standings screen doesn't yet render group-stage tournaments).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingsSnapshot {
    pub competition_name: String,
    pub rows:             Vec<StandingsRowSnapshot>,
}

/// A league available through a loaded plugin, as the league selector shows
/// it. One entry per loaded plugin — manifests have no display-name field,
/// so `display_name` is currently always the plugin's `id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeagueSummary {
    pub plugin_id:    String,
    pub display_name: String,
}

/// A competition a league's plugin can supply data for, as the competition
/// selector shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetitionSummary {
    pub id:   String,
    pub name: String,
}

/// Lists and toggles installed plugins, and exposes the league/competition
/// selection + standings fetch wired up so far. Implemented by
/// `fulltime-core`.
pub trait PluginManager: Send + 'static {
    /// Every discovered plugin (bundled and user-installed), in whatever
    /// order the implementation finds natural — the screen sorts for
    /// display.
    fn list(&self) -> Vec<PluginSummary>;

    /// Enables or disables `id`, taking effect immediately.
    ///
    /// # Errors
    /// Returns a description of the failure (e.g. an unknown `id`).
    /// Implementations must not touch GPUI state here: the caller holds the
    /// manager lock, and records the outcome after releasing it.
    fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<(), String>;

    /// Every currently loaded and enabled plugin, as a league the selector
    /// can offer. Empty if no plugin is loaded.
    fn available_leagues(&self) -> Vec<LeagueSummary>;

    /// Every competition `plugin_id` can supply data for, most recent
    /// first. Empty if `plugin_id` isn't loaded or the underlying call
    /// fails.
    fn competitions(&mut self, plugin_id: &str) -> Vec<CompetitionSummary>;

    /// Fetches `competition_id`'s standings table from `plugin_id`, live.
    ///
    /// # Errors
    /// Returns a user-safe message (see [`FetchFailure::message`]) if the
    /// plugin isn't loaded or the fetch fails.
    fn fetch_standings(&mut self, plugin_id: &str, competition_id: &str)
                       -> Result<StandingsSnapshot, String>;

    /// Fetches `competition_id`'s fixtures, live.
    ///
    /// # Errors
    /// As for [`Self::fetch_standings`].
    fn fetch_fixtures(&mut self, plugin_id: &str, competition_id: &str)
                      -> Result<Vec<FixtureSnapshot>, String>;

    /// Fetches `competition_id`'s completed fixtures, live.
    ///
    /// # Errors
    /// As for [`Self::fetch_standings`].
    fn fetch_results(&mut self, plugin_id: &str, competition_id: &str)
                     -> Result<Vec<FixtureSnapshot>, String>;
}

/// Why a fetch failed, reduced to what's safe and useful to show a user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchFailure {
    /// The plugin is disabled or never loaded.
    NotLoaded,
    /// The data source couldn't be reached.
    Network,
    /// The data source is throttling requests.
    RateLimited,
    /// The data source returned something the plugin couldn't read.
    BadData,
    /// The plugin or host failed.
    Internal,
}

impl FetchFailure {
    /// The localized message shown for this failure.
    pub fn message(self) -> String {
        let key = match self {
            Self::NotLoaded => "fetch_error.not_loaded",
            Self::Network => "fetch_error.network",
            Self::RateLimited => "fetch_error.rate_limited",
            Self::BadData => "fetch_error.bad_data",
            Self::Internal => "fetch_error.internal",
        };
        t!(key).to_string()
    }
}

/// A [`PluginManager`] shared between the UI thread and background fetches.
pub type SharedPluginManager = Arc<Mutex<Box<dyn PluginManager>>>;

/// Locks `manager`, recovering from poisoning so that one panicked call
/// doesn't take the UI down with it.
pub fn lock_manager(manager: &SharedPluginManager) -> MutexGuard<'_, Box<dyn PluginManager>> {
    manager.lock().unwrap_or_else(PoisonError::into_inner)
}

/// [`gpui_kit::Global`] wrapper so a [`SharedPluginManager`] can be registered
/// with `cx.set_global`. Absent entirely (no global set) means the plugin
/// host runtime isn't compiled in for this build.
pub struct PluginManagerHandle(pub SharedPluginManager);

impl PluginManagerHandle {
    /// Wraps `manager` for sharing.
    pub fn new(manager: impl PluginManager) -> Self {
        Self(Arc::new(Mutex::new(Box::new(manager))))
    }

    /// Locks the manager; see [`lock_manager`]. Blocks while a background
    /// fetch is inside a plugin call.
    pub fn lock(&self) -> MutexGuard<'_, Box<dyn PluginManager>> {
        lock_manager(&self.0)
    }
}

impl Global for PluginManagerHandle {}
