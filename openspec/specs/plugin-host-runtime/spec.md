# plugin-host-runtime Specification

## Purpose

How the host loads WASM plugins and constrains what they can reach, including outbound HTTP.

## Requirements

### Requirement: Encrypted Plugin Fetches
The host fetch capability SHALL accept only `https` URLs, for the initial request and for
every redirect hop, and SHALL apply the manifest's declared hosts to each hop.

#### Scenario: Plugin requests a plaintext URL
- **WHEN** a plugin calls the fetch capability with an `http` URL on a declared host
- **THEN** the host returns a network failure without making the request

#### Scenario: Redirect downgrades to plaintext
- **WHEN** a declared host redirects to an `http` URL
- **THEN** the host does not follow it and returns a network failure

### Requirement: Bounded Plugin Fetches
The host SHALL bound each fetch by redirect count, connect time, total time, and response
body size.

#### Scenario: Too many redirects
- **WHEN** a request is redirected more than 10 times
- **THEN** the fetch fails

#### Scenario: Server stalls
- **WHEN** a server does not complete a response within the request timeout
- **THEN** the fetch fails

#### Scenario: Oversized response
- **WHEN** a response body exceeds 10 MiB
- **THEN** the fetch fails without buffering the remainder

### Requirement: Bounded Plugin Execution
The host SHALL bound each plugin call's wall-clock execution time via `wasmtime` epoch interruption and SHALL cap each plugin instance's linear memory via `wasmtime::StoreLimits`, folding any limit violation into a caught `PluginHostError::Call` without crashing the host or affecting subsequent calls or other plugins.

#### Scenario: Infinite loop inside plugin is interrupted
- **WHEN** a plugin enters an unbounded CPU loop during a data-provider call
- **THEN** the host interrupts execution once the call's epoch deadline expires and returns `PluginHostError::Call`, leaving the host and other loaded plugins operational

#### Scenario: Memory-hungry plugin hits linear memory cap
- **WHEN** a plugin attempts to allocate linear memory beyond `MAX_PLUGIN_MEMORY_BYTES`
- **THEN** memory growth is refused, the call fails with `PluginHostError::Call`, and subsequent calls on the same or other plugins continue to succeed

### Requirement: Public-Address Plugin Fetches
The host fetch capability SHALL reject outbound requests and redirect hops whose target is a non-public IP literal or whose hostname resolves via DNS to any non-public IP address (including loopback, RFC1918/ULA private, link-local, CGNAT, unspecified, broadcast, multicast, documentation, reserved, and IPv4-mapped IPv6 equivalents).

#### Scenario: Non-public IP literal is rejected
- **WHEN** a plugin calls the fetch capability with a URL targeting a non-public IP literal (even if listed in `network_hosts`)
- **THEN** the host returns a network failure without opening a connection

#### Scenario: DNS resolution to a private or loopback IP is rejected
- **WHEN** a declared hostname resolves to a loopback, RFC1918 private, link-local, or other non-public IP address
- **THEN** the host's DNS resolver rejects the resolution and the fetch fails without opening a connection

### Requirement: Sandboxed Plugin Execution
`fulltime-core` SHALL execute data-provider plugins inside a WASM sandbox with no ambient
filesystem, process, or network access.

#### Scenario: Plugin attempts unauthorized filesystem access
- **WHEN** a loaded plugin attempts to read or write a file on the host filesystem
- **THEN** the WASM runtime denies the operation and the plugin call fails with a
  capability error, without crashing the host

#### Scenario: Plugin attempts direct network access
- **WHEN** a loaded plugin attempts to open a raw socket or make an HTTP call without
  going through the host-provided fetch capability
- **THEN** the operation is unavailable to the plugin because no such import is granted by
  the runtime

### Requirement: Host-Provided HTTP Capability
The host SHALL expose a constrained HTTP fetch function that plugins call to reach their
upstream data source, scoped to the hosts declared in the plugin's manifest.

#### Scenario: Plugin fetches from a declared host
- **WHEN** a plugin calls the host fetch capability with a request to a hostname listed in
  its manifest's declared network capabilities
- **THEN** the host performs the HTTP request and returns the response to the plugin

#### Scenario: Plugin fetches from an undeclared host
- **WHEN** a plugin calls the host fetch capability with a request to a hostname not
  listed in its manifest
- **THEN** the host rejects the request without making the network call and returns a
  capability error to the plugin

### Requirement: Plugin Lifecycle Management
The host SHALL support loading, initializing, invoking, and unloading a plugin instance
without requiring an app restart.

#### Scenario: Plugin loads successfully
- **WHEN** the host loads a plugin whose manifest declares a schema and interface version
  compatible with the host's current `fulltime-plugin-api` versions
- **THEN** the plugin is instantiated and becomes available for data-provider calls

#### Scenario: Plugin fails to load due to incompatible version
- **WHEN** the host loads a plugin whose manifest declares a schema or interface version
  the host does not support
- **THEN** the host refuses to instantiate the plugin and reports an incompatibility error
  identifying the plugin and the mismatched version

#### Scenario: Plugin is unloaded and reloaded without an app restart
- **WHEN** a user disables then re-enables a plugin, or a plugin is updated on disk
- **THEN** the host drops the existing instance and re-instantiates it on the next call
  without requiring the app to restart

### Requirement: Fault Isolation
A failure or panic inside a plugin SHALL NOT crash the host application or affect other
loaded plugins.

#### Scenario: Plugin call panics
- **WHEN** a plugin's data-provider call panics or traps during execution
- **THEN** the host catches the trap, marks the call as failed, and continues operating
  normally including serving other loaded plugins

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
