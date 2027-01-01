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

/// Redirect hops a plugin's `host.fetch` follows before failing.
#[cfg_attr(not(feature = "plugin-host"), allow(dead_code))]
pub const MAX_REDIRECTS: usize = 10;
/// Time a plugin's `host.fetch` may spend connecting.
#[cfg_attr(not(feature = "plugin-host"), allow(dead_code))]
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Total time for one `host.fetch`, redirects and body included.
#[cfg_attr(not(feature = "plugin-host"), allow(dead_code))]
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// Largest response body a plugin's `host.fetch` accepts.
#[cfg_attr(not(feature = "plugin-host"), allow(dead_code))]
pub const MAX_RESPONSE_BYTES: usize = 10 * 1024 * 1024;

/// How often the plugin host advances the `wasmtime` epoch.
#[cfg_attr(not(feature = "plugin-host"), allow(dead_code))]
pub const PLUGIN_EPOCH_TICK: Duration = Duration::from_millis(100);
/// Total time for one plugin call. Exceeds [`REQUEST_TIMEOUT`] so one slow
/// fetch isn't cut off.
#[cfg_attr(not(feature = "plugin-host"), allow(dead_code))]
pub const PLUGIN_CALL_TIMEOUT: Duration = Duration::from_secs(60);
/// Largest size one of a plugin's linear memories can grow to.
#[cfg_attr(not(feature = "plugin-host"), allow(dead_code))]
pub const MAX_PLUGIN_MEMORY_BYTES: usize = 64 * 1024 * 1024;
/// Largest table a plugin instance can create.
#[cfg_attr(not(feature = "plugin-host"), allow(dead_code))]
pub const MAX_PLUGIN_TABLE_ELEMENTS: usize = 10_000;
/// Most instances, memories, and tables (each) one plugin call can create.
#[cfg_attr(not(feature = "plugin-host"), allow(dead_code))]
pub const MAX_PLUGIN_RESOURCES: usize = 10;
