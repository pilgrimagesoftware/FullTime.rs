# Proposal

## Why

Other `pilgrimagesoftware` Rust desktop apps (`Knot/App`, `Harbourlight/App`, `dtrpg-app.rs`) standardize local and CI verification behind a root `Makefile` that pins the exact nightly `rustfmt` toolchain, enforces file-size/declared-module/action-pin invariants, and runs lint, test, and build in one command. `FullTime.rs` lacks this `Makefile` and its supporting check scripts, leaving `pr.yaml` on an unpinned `nightly` `rustfmt` and allowing regressions (such as `registry.rs` drifting to 501 lines) to go unchecked.

## What Changes

- Add a root `Makefile` modeled on `Knot/App` and `Harbourlight/App` with targets: `default`/`all`, `help`, `print-rustfmt-nightly`, `fmt`, `fmt-check`, `size-check`, `declared-check`, `pins-check`, `vendor-plugin`, `lint`, `test`, `build`, `run`, and `package`.
- Pin `RUSTFMT_NIGHTLY ?= nightly-2026-09-21` and invoke `rustfmt` explicitly via `rustup which --toolchain $(RUSTFMT_NIGHTLY) rustfmt` (and resolve rustup's `cargo` ahead of Homebrew shadows).
- Add the three standard gate scripts under `scripts/`: `check-file-size.sh` (500-line limit), `check-declared-modules.sh`, and `check-action-pins.sh`.
- Bring the existing codebase into compliance with all gates:
  - Extract the `#[cfg(test)]` suite from `crates/fulltime-core/src/plugin_host/registry.rs` (501 lines) into `crates/fulltime-core/src/plugin_host/registry_tests.rs` (declared in `plugin_host/mod.rs`), matching `verification_tests.rs`.
  - Apply `make fmt` (one comment-wrap diff in `crates/fulltime-ui/src/ui/app/mod.rs`).
- Update `.github/workflows/pr.yaml` to install `$(make -s print-rustfmt-nightly)` and run `make fmt-check`, `make size-check`, `make declared-check`, and `make pins-check` alongside the existing clippy/build/plugin-host/UI test checks.
- Update `README.md` and `AGENTS.md` to document `make` as the standard local gate.

## Capabilities

### New Capabilities

None — build/CI tooling only (`skip_specs: true` in `.openspec.yaml`).

### Modified Capabilities

None.

## Impact

- New files: `Makefile`, `scripts/check-file-size.sh`, `scripts/check-declared-modules.sh`, `scripts/check-action-pins.sh`, `crates/fulltime-core/src/plugin_host/registry_tests.rs`.
- Modified files: `.github/workflows/pr.yaml`, `crates/fulltime-core/src/plugin_host/mod.rs`, `crates/fulltime-core/src/plugin_host/registry.rs`, `crates/fulltime-ui/src/ui/app/mod.rs`, `README.md`, `AGENTS.md`.
- No runtime behavior changes, no dependency or `Cargo.lock` changes.
