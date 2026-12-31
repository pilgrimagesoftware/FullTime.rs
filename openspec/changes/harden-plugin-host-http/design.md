## Context

Builds on `plugin-host-runtime/design.md`. Redirects already stop at undeclared hosts.

## Decisions

- One URL check (declared host, `https`) serves the initial request and the redirect policy,
  so the two cannot drift.
- Plain `http` to loopback is allowed only under `cfg!(test)`; the sandbox tests have no TLS
  server. `ClientBuilder::https_only` would block them.
- The client is built at load time and kept with the compiled component, so reloading a
  plugin picks up a changed host list.
- The body is read with `Response::chunk`; a declared `Content-Length` over the cap fails
  before any body is read.

## Risks / Trade-offs

- [A provider serving only `http`] → it fails; no known plugin needs `http`.
- [A declared host resolving to a private address] → out of scope.
- [A plugin looping over `fetch` or computing forever] → each request is bounded, the call as
  a whole is not; needs `wasmtime` fuel or epochs, a separate change.
