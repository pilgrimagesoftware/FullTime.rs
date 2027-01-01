# Proposal: Harden Plugin Host Sandbox (Execution Limits & Private-IP DNS)

## Why

The security audit (`40_security_smell_audit.md`, Medium #1) identified two remaining defense-in-depth gaps in the WASM plugin host before third-party plugins ship:
1. Plugin invocations run with no `wasmtime` execution timeout or linear-memory cap, so a looping or memory-hungry plugin can stall or bloat its caller thread indefinitely.
2. `host.fetch` validates URL hostnames against `network_hosts`, but does not validate resolved IP addresses or IP literals — allowing DNS rebinding or misconfigured manifests to reach loopback, RFC1918 private networks, or cloud metadata (`169.254.169.254`).

## What Changes

- Enable `wasmtime` epoch interruption (`Config::epoch_interruption(true)`) with a background epoch ticker owned by `PluginHost` (cleaned up on `Drop`) and a per-call execution deadline (`PLUGIN_CALL_TIMEOUT = 60s`), trapping runaway WASM loops into `PluginHostError::Call`.
- Attach `wasmtime::StoreLimits` (`MAX_PLUGIN_MEMORY_BYTES = 64 MiB` plus bounded instances/tables/memories) to every per-call `Store`, preventing linear-memory OOM bombs from affecting the host or other plugins.
- Add a non-global IP filter (`is_public_ip`) enforced both in `check_url` (for IP literals, which bypass `reqwest`'s DNS resolver) and in a custom `reqwest::dns::Resolve` wrapper (`PublicDnsResolver`) installed on every plugin's `reqwest::Client`, rejecting loopback, RFC1918/ULA private, link-local, CGNAT, unspecified, broadcast, documentation, benchmarking, reserved, multicast, and IPv4-mapped IPv6 non-public addresses.
- Add fixture probes (`infinite-loop`, `oom-alloc`) and verification tests covering epoch timeout interruption, linear-memory limit enforcement, IP literal rejection, and DNS-rebinding rejection.

## Capabilities

### New Capabilities

(None)

### Modified Capabilities

- `plugin-host-runtime`: Add `Bounded Plugin Execution` (wall-time epoch interruption and linear-memory limits per plugin call) and `Public-Address Plugin Fetches` (reject non-public IP literals and non-public DNS resolutions for outbound fetches and redirects).

## Impact

- `Apps/rust` (`crates/fulltime-core/src/constants.rs`, `crates/fulltime-core/src/plugin_host/{mod,host_impl,dns,verification_tests}.rs`, `crates/fulltime-plugin-fixture/src/lib.rs`, `openspec/specs/plugin-host-runtime/spec.md`).
- Security-sensitive plugin host/sandbox change: requires 2 independent review rounds.
