## ADDED Requirements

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
