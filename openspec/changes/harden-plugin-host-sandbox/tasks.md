# Tasks

## 1. Constants & DNS Guard

- [x] 1.1 Add `PLUGIN_EPOCH_TICK`, `PLUGIN_CALL_TIMEOUT` (60s), and `MAX_PLUGIN_MEMORY_BYTES` (64 MiB) to `crates/fulltime-core/src/constants.rs`.
- [x] 1.2 Add `crates/fulltime-core/src/plugin_host/dns.rs` implementing `is_public_ip(IpAddr) -> bool` (covering IPv4/IPv6 loopback, RFC1918/ULA private, link-local, CGNAT, unspecified, broadcast, documentation, benchmarking, reserved, multicast, and IPv4-mapped IPv6) and `PublicDnsResolver` implementing `reqwest::dns::Resolve`.
- [x] 1.3 Wire `is_public_ip` into `check_url` (blocking non-public IP literals while preserving the `cfg!(test)` `http://127.0.0.1` loopback test allowance) and install `PublicDnsResolver` in `scoped_client` (with a `#[cfg(test)]` `scoped_client_with_resolver` helper for DNS-rebinding tests).

## 2. Wasmtime Execution & Memory Limits

- [x] 2.1 Enable `Config::epoch_interruption(true)` in `PluginHost::new()`, start a background epoch ticker task on `self.runtime`, and abort it cleanly in `Drop for PluginHost`.
- [x] 2.2 Attach `wasmtime::StoreLimits` (`MAX_PLUGIN_MEMORY_BYTES`, bounded tables/instances/memories) to `HostState` and configure `store.limiter(...)`, `store.set_epoch_deadline(...)`, and `store.epoch_deadline_trap()` in `PluginHost::prepare()` (plus a `#[cfg(test)]` `with_call_timeout` helper).

## 3. Fixture Probes & Tests

- [x] 3.1 Add `infinite-loop` and `oom-alloc` triggers to `crates/fulltime-plugin-fixture/src/lib.rs`.
- [x] 3.2 Add unit and integration tests covering: `is_public_ip` edge cases (IPv4 + IPv6 + IPv4-mapped), non-public IP literal rejection, DNS-rebinding rejection via mock resolver, infinite-loop epoch interruption + host recovery, and memory-cap enforcement + host recovery.

## 4. Verification

- [x] 4.1 Verify every touched `.rs` file stays under 500 lines and run `make all` (`fmt-check`, `size-check`, `declared-check`, `pins-check`, `lint`, `test`, `build`) with zero warnings.
