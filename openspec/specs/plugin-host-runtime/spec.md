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
