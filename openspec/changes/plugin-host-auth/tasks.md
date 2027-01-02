## 1. Contract Upgrade (`fulltime-plugin-api 0.4.0`)

- [x] 1.1 Bump `fulltime-plugin-api` to `"0.4.0"` in `crates/fulltime-core/Cargo.toml` and `crates/fulltime-plugin-fixture/Cargo.toml`, and update `Cargo.lock`.
- [x] 1.2 Sync vendored `wit/data-provider.wit` in `crates/fulltime-core` with `fulltime-plugin-api 0.4.0` (`Team.logo_url`) and update `crates/fulltime-plugin-fixture` (`schema_version = "2.0"`, `logo_url: None`).
- [ ] 1.3 Update `plugins/bundesliga` submodule to the Bundesliga `0.4.0` commit on `origin/develop` (if merged) so `discover_bundled_finds_and_loads_the_real_bundesliga_plugin` passes with `SCHEMA_VERSION 2.0`.

## 2. Host Credential Store & Injection

- [x] 2.1 Add `crates/fulltime-core/src/plugin_host/auth.rs` implementing `CredentialStore` trait, `DefaultCredentialStore` (env `FULLTIME_PLUGIN_KEY_<UPPER_SNAKE_ID>` + config-dir `credentials.json` with `0600` perms on Unix), `MemoryCredentialStore`, path/query-only URL placeholder substitution, and `scrub_secret`.
- [x] 2.2 Wire `CredentialStore` and the plugin's `Option<AuthSpec>` into `PluginHost`, `LoadedPlugin`, `HostState`, and `app::plugin_manager`.
- [x] 2.3 Implement `AuthKind::Header` injection (with `set_sensitive(true)` and `Policy::none()` redirect refusal) and `AuthKind::UrlPlaceholder` path/query-only substitution (with `default` fallback and post-substitution `check_url`) in `host_impl.rs`.
- [x] 2.4 Fail fast with `NetworkFailure` (no network call) when `required = true` and neither user secret nor `UrlPlaceholder::default` is available; scrub configured user secret from every returned `NetworkFailure` message.

## 3. Security Tests & Verification

- [x] 3.1 Add `crates/fulltime-core/src/plugin_host/auth_tests.rs` testing: header injection reaches mock server, redirects refused when header auth is active, missing required key fails without hitting server, optional auth proceeds unauthenticated, `UrlPlaceholder` substitutes in path & query, `UrlPlaceholder` `default` satisfies `required`, `UrlPlaceholder` cannot rewrite URL authority/host, and configured secrets are scrubbed (`[REDACTED]`) from error messages.
- [ ] 3.2 Run `make all` (`fmt-check`, `size-check`, `declared-check`, `pins-check`, `lint`, `test`, `build`) with zero warnings (all Rust files <= 500 lines; `unsafe_code`/`expect_used`/`unwrap_used` denied).
