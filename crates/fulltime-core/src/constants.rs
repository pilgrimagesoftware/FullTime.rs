// These three are only read from `logging::init_sentry_client`, which is
// compiled only under the `sentry` feature; allow dead-code lint in default
// builds (`cargo check`/`cargo clippy` without `--tests`).

use std::time::Duration;

/// Sentry DSN. Presence of this variable (with the `sentry` feature compiled
/// in) is what switches Sentry reporting on; absence leaves it off.
#[cfg_attr(not(feature = "sentry"), allow(dead_code))]
pub const SENTRY_DSN_ENV: &str = "FULLTIME_SENTRY_DSN";
/// Optional override for the Sentry environment tag. Defaults to
/// `"production"`.
#[cfg_attr(not(feature = "sentry"), allow(dead_code))]
pub const SENTRY_ENVIRONMENT_ENV: &str = "FULLTIME_SENTRY_ENVIRONMENT";
/// Optional override for the Sentry release tag. Defaults to
/// `CARGO_PKG_VERSION`.
#[cfg_attr(not(feature = "sentry"), allow(dead_code))]
pub const SENTRY_RELEASE_ENV: &str = "FULLTIME_SENTRY_RELEASE";
#[cfg_attr(not(feature = "sentry"), allow(dead_code))]
pub const SENTRY_DEFAULT_ENVIRONMENT: &str = "production";

/// Bundle identifier, used to name the app's per-user directories.
pub const APP_IDENTIFIER: &str = "com.pilgrimagesoftware.fulltime";
/// Per-plugin credential map (`{ "<plugin id>": "<key>" }`) in the config
/// directory.
pub const CREDENTIALS_FILE: &str = "credentials.json";
/// Prefix of the environment variable that overrides a plugin's stored
/// credential.
pub const PLUGIN_KEY_ENV_PREFIX: &str = "FULLTIME_PLUGIN_KEY_";
/// Replaces a credential in any message a plugin can read.
pub const REDACTED: &str = "[REDACTED]";
/// Headers a plugin's `[auth]` may never set: framing, routing, connection and
/// cookies.
pub const FORBIDDEN_AUTH_HEADERS: [&str; 11] = ["host",
                                                "content-length",
                                                "transfer-encoding",
                                                "connection",
                                                "keep-alive",
                                                "proxy-connection",
                                                "proxy-authorization",
                                                "te",
                                                "trailer",
                                                "upgrade",
                                                "cookie"];

/// Redirect hops a plugin's `host.fetch` follows before failing.
pub const MAX_REDIRECTS: usize = 10;
/// Time a plugin's `host.fetch` may spend connecting.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Total time for one `host.fetch`, redirects and body included.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// Largest response body a plugin's `host.fetch` accepts.
pub const MAX_RESPONSE_BYTES: usize = 10 * 1024 * 1024;

/// How often the plugin host advances the `wasmtime` epoch.
pub const PLUGIN_EPOCH_TICK: Duration = Duration::from_millis(100);
/// Total time for one plugin call. Exceeds [`REQUEST_TIMEOUT`] so one slow
/// fetch isn't cut off.
pub const PLUGIN_CALL_TIMEOUT: Duration = Duration::from_secs(60);
/// Largest size one of a plugin's linear memories can grow to.
pub const MAX_PLUGIN_MEMORY_BYTES: usize = 64 * 1024 * 1024;
/// Largest table a plugin instance can create.
pub const MAX_PLUGIN_TABLE_ELEMENTS: usize = 10_000;
/// Most instances, memories, and tables (each) one plugin call can create.
pub const MAX_PLUGIN_RESOURCES: usize = 10;

/// Base URL of the API queried for plugin releases.
pub const GITHUB_API_BASE: &str = "https://api.github.com";
/// `User-Agent` of update checks; GitHub rejects requests without one.
pub const UPDATE_USER_AGENT: &str = concat!("FullTime/", env!("CARGO_PKG_VERSION"));
/// Largest release description an update check reads.
pub const MAX_RELEASE_BYTES: usize = 256 * 1024;
/// Total time for one plugin update check.
pub const UPDATE_CHECK_TIMEOUT: Duration = Duration::from_secs(10);
