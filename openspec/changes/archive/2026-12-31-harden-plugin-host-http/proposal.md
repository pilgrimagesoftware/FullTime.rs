## Why

`host.fetch` is a plugin's only capability, and it accepts plaintext `http`, has no timeout,
buffers response bodies without limit, allocates a `reqwest::Client` per call, and follows one
redirect fewer than `MAX_REDIRECTS` says. CI never builds or tests the `plugin-host` feature.

## What Changes

- **BREAKING** (plugins): `host.fetch` requires `https` on the request and every redirect hop.
- Connect and total request timeouts.
- Response bodies are streamed and capped at 10 MiB.
- One `reqwest::Client` per loaded plugin.
- `MAX_REDIRECTS` redirects are followed; one more fails.
- PR CI runs `fulltime-core` tests with `plugin-host`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `plugin-host-runtime`: the HTTP capability gains transport and resource limits. That
  capability is still an unarchived change, so this delta only adds requirements.

## Impact

`crates/fulltime-core/src/{constants.rs,plugin_host/}`, `.github/workflows/pr.yaml`.
