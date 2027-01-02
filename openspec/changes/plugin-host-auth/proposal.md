## Why

`fulltime-plugin-api` `0.4.0` (ADR 0003) introduced optional host-managed `[auth]` manifest declarations (`header` and `url-placeholder`), optional `update_source`, and `Team.logo_url` (`SCHEMA_VERSION` `2.0`). New league plugins (`Plugins/EPL`, `Plugins/LaLiga`) declare `[auth] kind = "header", header = "X-API-Key"` against `api.sportdb.dev` and target `schema_version = "2.0"`. `Apps/rust`'s `plugin_host` currently targets `0.3.0` (`SCHEMA_VERSION 1.0`) and performs no credential injection or error scrubbing, so it cannot load or authenticate `0.4.0` plugins.

## What Changes

- Upgrade `fulltime-core` and `fulltime-plugin-fixture` from `fulltime-plugin-api 0.3.0` to `0.4.0`, sync the vendored `wit/data-provider.wit` (`Team.logo_url`), and advance `plugins/bundesliga` once Bundesliga `0.4.0` lands.
- Add a host-side `CredentialStore` (per-user config file with `0600` permissions on Unix + `FULLTIME_PLUGIN_KEY_<UPPER_SNAKE_ID>` env fallback, plus an injectable test store) so WASM plugins never see raw user secrets.
- Implement host-managed `[auth]` injection in `plugin_host::host_impl`:
  - `AuthKind::Header`: attach the declared header on outbound requests strictly scoped to `network_hosts`, never forwarding auth across redirects to undeclared hosts (and disabling redirects on authenticated header requests).
  - `AuthKind::UrlPlaceholder`: substitute the placeholder **only within the parsed URL's path and query** (never scheme/authority), fall back to `default` when no user secret is configured, and enforce `check_url` after substitution.
  - Fail fast with `NetworkFailure` (no outbound request) when `required = true` and neither a user credential nor a `UrlPlaceholder::default` is present.
  - Scrub configured secret values (replaced with `[REDACTED]`) from all `NetworkFailure` error messages before returning them to the guest plugin.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `plugin-host-runtime`: upgrades host contract to `fulltime-plugin-api 0.4.0` (`SCHEMA_VERSION 2.0`) and implements host-managed credential injection, authority-safe URL placeholder substitution, and error-message secret scrubbing.

## Impact

- `crates/fulltime-core/Cargo.toml`, `crates/fulltime-plugin-fixture/Cargo.toml`, `Cargo.lock`, vendored WIT.
- `crates/fulltime-core/src/plugin_host/{mod,host_impl,auth,auth_tests}.rs`, `crates/fulltime-core/src/app/plugin_manager.rs`, `crates/fulltime-plugin-fixture/src/lib.rs`.
- `plugins/bundesliga` submodule pointer (bumped to Bundesliga `0.4.0` commit).
