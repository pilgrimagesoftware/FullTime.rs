## Context

`PluginHost` (`crates/fulltime-core/src/plugin_host/mod.rs`) already creates a fresh `wasmtime::Store` per call and bounds outbound `host.fetch` by HTTPS-only, `network_hosts` per redirect hop, `MAX_REDIRECTS`, `CONNECT_TIMEOUT`, `REQUEST_TIMEOUT`, and `MAX_RESPONSE_BYTES`. However:
- `Config::new()` does not enable epoch interruption, so an infinite loop inside WASM never yields or terminates.
- `Store::new()` has no `ResourceLimiter`, so a plugin can grow WASM linear memory until host OOM.
- `reqwest`'s default DNS resolver connects to whatever IP a declared hostname resolves to (DNS rebinding to `127.0.0.1` / `10.0.0.0/8` / `169.254.169.254` / `::1`), and `reqwest` skips `dns_resolver` entirely for IP literal URLs.

## Goals / Non-Goals

**Goals:**
- Bound every plugin call's execution time via `wasmtime` epoch interruption without stalling or leaking ticker threads when `PluginHost` is dropped.
- Cap every plugin call's linear memory (`64 MiB`) and Wasmtime table/instance/memory counts via `StoreLimits`.
- Block outbound `host.fetch` connections to any non-public IP address, whether passed as an IP literal or returned by DNS resolution (including redirects).
- Keep all source files under the 500-line gate (`make size-check`).

**Non-Goals:**
- Fine-grained deterministic instruction-count metering (`fuel`) — wall-clock epoch interruption is lower overhead and directly bounds UI/caller stall time.
- Full outbound firewalling of public internet ranges or custom DNS-over-HTTPS servers.
- Changing the `fulltime-plugin-api` WIT contract or manifest schema.

## Decisions

- **Epoch interruption (`100ms` tick interval, `60s` default call deadline)**: `PluginHost::new()` enables `config.epoch_interruption(true)` and spawns a Tokio interval task on `self.runtime` that calls `engine.increment_epoch()` every `100ms`. `PluginHost` stores the ticker's `JoinHandle` / `AbortHandle` and aborts it in `Drop` so no background task leaks. `prepare()` sets `store.set_epoch_deadline(deadline_ticks)` and `store.epoch_deadline_trap()`. `60s` exceeds `REQUEST_TIMEOUT` (`30s`) so a slow legitimate fetch isn't falsely aborted while runaway loops trap cleanly. A `#[cfg(test)]` helper (`with_call_timeout`) lets tests verify interruption in `<1s`.
- **Linear memory cap (`MAX_PLUGIN_MEMORY_BYTES = 64 MiB`)**: `HostState` holds a `wasmtime::StoreLimits` built via `StoreLimitsBuilder::new().memory_size(MAX_PLUGIN_MEMORY_BYTES).table_elements(10_000).instances(10).memories(10).tables(10).build()`, attached via `store.limiter(|state| &mut state.limits)`. Note: `fulltime-plugin-fixture` and `Plugins/Bundesliga` need only a few MiB; 64 MiB gives generous headroom for real league datasets while preventing OOM.
- **Dedicated `dns.rs` module for `is_public_ip` + `PublicDnsResolver`**:
  - Keeps `host_impl.rs` and `mod.rs` well below the 500-line file-size limit.
  - `is_public_ip(IpAddr) -> bool` rejects IPv4 loopback (`127.0.0.0/8`), private (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`), link-local (`169.254.0.0/16`), CGNAT (`100.64.0.0/10`), unspecified (`0.0.0.0`), broadcast (`255.255.255.255`), multicast (`224.0.0.0/4`), documentation (`192.0.2.0/24`, `198.51.100.0/24`, `203.0.113.0/24`), benchmarking (`198.18.0.0/15`), and reserved (`240.0.0.0/4`). For IPv6, rejects loopback (`::1`), unspecified (`::`), unique-local (`fc00::/7`), unicast link-local (`fe80::/10`), multicast (`ff00::/8`), documentation (`2001:db8::/32`), and unwraps IPv4-mapped IPv6 (`::ffff:0:0/96`) to apply the IPv4 rules.
  - `check_url` rejects non-public IP literals (with `cfg!(test)` allowance only for `http://127.0.0.1` test loopback, matching existing `test_loopback`).
  - `PublicDnsResolver` implements `reqwest::dns::Resolve` using `tokio::net::lookup_host((name.as_str(), 0))` and rejects the resolution if any returned address fails `is_public_ip` (never silently connecting to a private address, and never exempting domain names resolving to `127.0.0.1` even under `cfg!(test)`).
  - Unit tests cover `is_public_ip` exhaustively plus a mock `Resolve` / `scoped_client_with_resolver` test proving DNS rebinding to `127.0.0.1` or `169.254.169.254` is blocked without touching the socket.

- **Wall-clock timeout around the call**: epoch traps only fire while WASM runs, so a plugin blocked in a host call (e.g. a WASI sleep) is also bounded by `tokio::time::timeout` with the same deadline.
- **No proxy for plugin fetches**: a proxy resolves names itself and would bypass `PublicDnsResolver`, so the client sets `no_proxy()`.

## Risks / Trade-offs

- [Plugin fetches ignore `HTTP(S)_PROXY`] -> Users who can only reach the internet through a proxy get fetch failures.
- [`StoreLimits::memory_size` is per linear memory] -> A component with several memories could reach 10 x 64 MiB; the shipped plugins have one.

- [A plugin making two sequential 30s HTTP fetches could approach the 60s epoch deadline] -> Acceptable; data-provider calls should complete well inside 60s, and `PLUGIN_CALL_TIMEOUT` lives in `constants.rs` if tuning is ever needed.
- [A dual-stack hostname returning one public and one private IP fails the whole resolution rather than filtering] -> Failing closed prevents partial DNS-rebinding bypasses and surfaces misconfigured DNS loudly.
- [Keeping `mod.rs` under 500 lines] -> Put `is_public_ip` / `PublicDnsResolver` in `plugin_host/dns.rs` and new tests in `verification_tests.rs` (or `dns_tests.rs` if needed) so every `.rs` file stays well under 500 lines.

## Open Questions

None.
