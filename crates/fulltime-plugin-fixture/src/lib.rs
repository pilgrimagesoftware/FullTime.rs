//! Minimal `fulltime-plugin-api` data-provider component, used only to
//! validate `fulltime-core`'s plugin host runtime end-to-end (see
//! `openspec/changes/plugin-host-runtime/tasks.md`, task 2.5) before any real
//! plugin (`Plugins/Bundesliga`) exists to test against.
//!
//! Every operation returns the same canned data, keyed off `competition_id`
//! for the two operations that take one:
//!
//! - `"panic"` deliberately panics, to exercise the host's fault isolation.
//! - `"undeclared-host"` calls the host `fetch` capability against a hostname
//!   this plugin's manifest does *not* declare, to exercise the host's
//!   network-capability scoping.
//! - `"fetch:<url>"`, `"read-file:<path>"` and `"write-file:<path>"` make
//!   `fetch_metadata` attempt that access, so the host's sandbox tests can
//!   choose the target.
//! - `"infinite-loop"`, `"sleep-forever"` and `"oom-alloc"` make
//!   `fetch_metadata` exceed an execution or memory limit.
//! - Anything else returns the fixed [`Competition`] below.

use fulltime_plugin_api::{
    Competition, Fixture, FixtureStatus, ProviderError, SchemaMappingFailure, Standings,
    StandingsGroup, StandingsRow, Team,
};

fn fixture_team() -> Team {
    Team { id:         "fixture-team".to_owned(),
           name:       "Fixture United".to_owned(),
           short_name: "FIX".to_owned(),
           logo_url:   None, }
}

fn fixture_competition() -> Competition {
    Competition { id:   "fixture-competition".to_owned(),
                  name: "Fixture League".to_owned(), }
}

fn fixture_fixture() -> Fixture {
    Fixture { id:             "fixture-match".to_owned(),
              competition_id: fixture_competition().id,
              group:          None,
              kickoff:        "2026-01-01T15:00:00Z".to_owned(),
              home_team:      fixture_team(),
              away_team:      fixture_team(),
              venue:          None,
              status:         FixtureStatus::Scheduled,
              score:          None, }
}

fn fixture_standings() -> Standings {
    Standings { competition_id: fixture_competition().id,
                groups:         vec![StandingsGroup { name: None,
                                                      rows: vec![StandingsRow { team:
                                                                                    fixture_team(),
                                                                                rank:          1,
                                                                                played:        0,
                                                                                won:           0,
                                                                                drawn:         0,
                                                                                lost:          0,
                                                                                goals_for:     0,
                                                                                goals_against: 0,
                                                                                points:        0, }], }], }
}

/// Triggers the deliberate-panic path used to exercise fault isolation.
const PANIC_TRIGGER: &str = "panic";
/// Triggers a `host.fetch` call against a hostname this plugin's manifest
/// does not declare, used to exercise network-capability scoping.
const UNDECLARED_HOST_TRIGGER: &str = "undeclared-host";
/// Spins without ever returning to the host.
const INFINITE_LOOP_TRIGGER: &str = "infinite-loop";
/// Blocks inside a WASI host call.
const SLEEP_TRIGGER: &str = "sleep-forever";
/// Allocates more linear memory than the host allows.
const OOM_TRIGGER: &str = "oom-alloc";
const OOM_BYTES: usize = 128 * 1024 * 1024;
/// Prefixes a URL to fetch through `host.fetch`.
const FETCH_PREFIX: &str = "fetch:";
/// Prefixes a host path to read directly, bypassing the host.
const READ_FILE_PREFIX: &str = "read-file:";
/// Prefixes a host path to write directly, bypassing the host.
const WRITE_FILE_PREFIX: &str = "write-file:";

/// Wraps a sandbox probe's I/O outcome; success returns what was read.
fn probe(outcome: std::io::Result<String>) -> Result<Competition, ProviderError> {
    match outcome {
        Ok(name) => Ok(Competition { name,
                                     ..fixture_competition() }),
        Err(err) => {
            Err(ProviderError::SchemaMappingFailure(SchemaMappingFailure { message: err.to_string(), }))
        }
    }
}

struct FixturePlugin;

impl fulltime_plugin_api::Guest for FixturePlugin {
    fn list_competitions() -> Result<Vec<Competition>, ProviderError> {
        Ok(vec![fixture_competition()])
    }

    fn fetch_fixtures(competition_id: String) -> Result<Vec<Fixture>, ProviderError> {
        if competition_id == PANIC_TRIGGER {
            panic!("fixture plugin: deliberate panic for fault-isolation testing");
        }
        Ok(vec![fixture_fixture()])
    }

    fn fetch_results(competition_id: String) -> Result<Vec<Fixture>, ProviderError> {
        if competition_id == PANIC_TRIGGER {
            panic!("fixture plugin: deliberate panic for fault-isolation testing");
        }
        Ok(vec![fixture_fixture()])
    }

    fn fetch_standings(competition_id: String) -> Result<Standings, ProviderError> {
        if competition_id == PANIC_TRIGGER {
            panic!("fixture plugin: deliberate panic for fault-isolation testing");
        }
        Ok(fixture_standings())
    }

    fn fetch_metadata(competition_id: String) -> Result<Competition, ProviderError> {
        if competition_id == PANIC_TRIGGER {
            panic!("fixture plugin: deliberate panic for fault-isolation testing");
        }
        if competition_id == INFINITE_LOOP_TRIGGER {
            loop {
                std::hint::black_box(());
            }
        }
        if competition_id == SLEEP_TRIGGER {
            std::thread::sleep(std::time::Duration::from_secs(3600));
        }
        if competition_id == OOM_TRIGGER {
            std::hint::black_box(vec![1u8; OOM_BYTES]);
        }
        if competition_id == UNDECLARED_HOST_TRIGGER {
            return fulltime_plugin_api::host_fetch("https://not-declared.invalid/ping")
                .map(|_| fixture_competition())
                .map_err(ProviderError::NetworkFailure);
        }
        if let Some(url) = competition_id.strip_prefix(FETCH_PREFIX) {
            return fulltime_plugin_api::host_fetch(url).map(|_| fixture_competition())
                                                       .map_err(ProviderError::NetworkFailure);
        }
        if let Some(path) = competition_id.strip_prefix(READ_FILE_PREFIX) {
            return probe(std::fs::read_to_string(path));
        }
        if let Some(path) = competition_id.strip_prefix(WRITE_FILE_PREFIX) {
            return probe(std::fs::write(path, "written by plugin").map(|()| String::new()));
        }
        Ok(fixture_competition())
    }
}

fulltime_plugin_api::export!(FixturePlugin with_types_in fulltime_plugin_api);
