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
