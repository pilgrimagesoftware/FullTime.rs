## ADDED Requirements

### Requirement: Host-Managed Plugin Credential Injection
The plugin host SHALL resolve credentials declared in a plugin's `[auth]` manifest section outside the WASM sandbox and inject them into outbound `host.fetch` requests so plugins never read raw secrets.

#### Scenario: Required header credential is injected on outbound fetch
- **WHEN** a plugin declares `[auth]` with `kind = "header"` and `header = "X-API-Key"` and a credential is configured for that plugin
- **THEN** the host attaches `X-API-Key: <credential>` to outbound `host.fetch` requests to declared `network_hosts` and refuses redirects so the header is never forwarded across hops

#### Scenario: Missing required credential fails fast
- **WHEN** a plugin declares `[auth]` with `required = true`, has no `UrlPlaceholder::default`, and no credential is configured
- **THEN** `host.fetch` returns `NetworkFailure` immediately without contacting the upstream host

#### Scenario: URL placeholder substitutes only in path and query
- **WHEN** a plugin declares `[auth]` with `kind = "url-placeholder"` and a placeholder appears in the request URL
- **THEN** the host substitutes the configured credential (or `default` when unconfigured) only within the parsed URL's path and query, never modifying scheme or authority, and enforces `network_hosts` after substitution, following no redirects

#### Scenario: Secret values are scrubbed from error messages
- **WHEN** an authenticated `host.fetch` fails (transport error, non-2xx status, or redirect refusal)
- **THEN** the host scrubs the configured secret value from the `NetworkFailure` message before returning it to the WASM guest
