## Context

Per ADR 0003 (`docs/adr/0003-plugin-host-auth-and-contract-extensions.md`), WASM plugins must never read raw user API keys. Instead, a plugin declares `[auth]` in `manifest.toml` (`fulltime-plugin-api 0.4.0`), and `Apps/rust`'s `plugin_host` resolves the credential outside the sandbox, injects it into outbound `host.fetch` requests, and scrubs the secret from any returned error.

## Goals / Non-Goals

**Goals:**
- Upgrade `fulltime-core` and `fulltime-plugin-fixture` to `fulltime-plugin-api = "0.4.0"` (`SCHEMA_VERSION 2.0`) and keep `vendored_wit_matches_fulltime_plugin_api` passing.
- Inject `AuthKind::Header` and `AuthKind::UrlPlaceholder` credentials strictly on the host side.
- Enforce security invariants:
  - No authority/scheme rewriting via `UrlPlaceholder` (substitute only inside parsed path and query).
  - Re-run `check_url` (`network_hosts`, `https`, public IP) after URL placeholder substitution.
  - Never forward injected auth headers across redirects (disable redirects for authenticated header clients).
  - Reject forbidden/hop-by-hop headers as defense-in-depth even though `fulltime-plugin-api` already validates them.
  - Scrub configured secret values from all `NetworkFailure` error strings returned to the plugin.
- Keep every Rust source file <= 500 lines (`make size-check`) and comply with `unsafe_code = "deny"`, `expect_used = "deny"`, `unwrap_used = "deny"`.

**Non-Goals:**
- Building a dedicated Settings UI for editing API keys in this change (separate UI follow-up; config file + env var enables immediate plugin testing and headless use).
- Implementing `plugin-update-source` (separate OpenSpec change `Apps/rust/openspec/changes/plugin-update-source`).
- Rendering `Team.logo_url` images in the UI (follow-up UI task).

## Decisions

### 1. `CredentialStore` abstraction (`plugin_host/auth.rs`)
Introduce a small `CredentialStore: Send + Sync` trait (`get(&self, plugin_id: &str) -> Option<String>`) with:
- `DefaultCredentialStore`: checks env var `FULLTIME_PLUGIN_KEY_<UPPER_SNAKE_PLUGIN_ID>` first (replacing `-` with `_`, uppercase ASCII), then a `credentials.json` map (`{ "<plugin_id>": "<key>" }`) in the app's config dir (`dirs::config_dir()`). When saving/creating `credentials.json`, enforce `0600` permissions on Unix.
- `MemoryCredentialStore` (for unit and integration tests).

### 2. Path/query-only URL placeholder substitution
For `AuthKind::UrlPlaceholder { placeholder, default }`:
1. Resolve secret: `store.get(plugin_id)` (non-empty trimmed), else `default.clone()`.
2. If `None` and `auth.required`, return `NetworkFailure` without issuing any HTTP request.
3. Parse the guest-supplied `url` with `Url::parse` and validate `check_url` BEFORE substitution.
4. Substitute `placeholder` **only** in `parsed.path()` (via `set_path`) and `parsed.query()` (via `set_query`), never in scheme, username/password, host, or port.
5. Re-validate `check_url` after substitution.

### 3. Header injection with redirect suppression
For `AuthKind::Header { header }`:
1. Resolve secret: `store.get(plugin_id)` (non-empty trimmed).
2. If `None` and `auth.required`, return `NetworkFailure` without issuing any HTTP request.
3. Validate `HeaderName::from_bytes` and `HeaderValue::from_str` (marking header value `set_sensitive(true)`).
4. Attach header to the outbound `reqwest` request; for plugins with any `[auth]` (header or URL placeholder), configure the plugin's `reqwest::Client` with `Policy::none()` so redirects can never carry the API key to another hop.

### 4. Error scrubbing
Wrap every `NetworkFailure` returned from `Host::fetch` through `scrub_secret(msg, secret)`: replace every occurrence of the configured user secret (and its percent-encoded form if present) with `"[REDACTED]"` before returning to the WASM guest. Never scrub an empty string or public default like `"123"` only when a user secret wasn't used (only scrub the active resolved user secret!).

## Risks / Trade-offs

- **Disabling redirects on `[auth]` plugins** -> `sportdbdev`'s own Rust client already uses `Policy::none()` to prevent key leakage, so matching that behavior is both safe and expected.
- **File permissions on non-Unix platforms** -> Unix uses `PermissionsExt::from_mode(0o600)`; Windows relies on user profile ACLs (documented clearly).
