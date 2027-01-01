# Tasks

## 1. Gate Scripts & Makefile

- [x] 1.1 Add `scripts/check-file-size.sh`, `scripts/check-declared-modules.sh`, and `scripts/check-action-pins.sh` (`chmod +x`, ShellCheck-clean, bash 3.2 + Linux compatible) matching `Harbourlight/App/scripts/`.
- [x] 1.2 Add root `Makefile` with `default`/`all`, `help`, `print-rustfmt-nightly`, `fmt`, `fmt-check`, `size-check`, `declared-check`, `pins-check`, `vendor-plugin`, `lint`, `test`, `build`, `run`, and `package`, pinning `RUSTFMT_NIGHTLY ?= nightly-2026-09-21` and guarding against Homebrew `cargo`/`rustfmt` shadowing.

## 2. Codebase Gate Compliance

- [x] 2.1 Extract the `#[cfg(test)]` unit tests from `crates/fulltime-core/src/plugin_host/registry.rs` into `crates/fulltime-core/src/plugin_host/registry_tests.rs` and declare `#[cfg(test)] mod registry_tests;` in `crates/fulltime-core/src/plugin_host/mod.rs` so `registry.rs` is under 500 lines and `make size-check` / `make declared-check` pass.
- [x] 2.2 Run `make fmt` so formatting matches `nightly-2026-09-21`.

## 3. CI & Docs

- [x] 3.1 Update `.github/workflows/pr.yaml` to install `$(make -s print-rustfmt-nightly)` (without overriding the default toolchain) and run `make fmt-check`, `make size-check`, `make declared-check`, `make pins-check`, and validate with `actionlint`.
- [x] 3.2 Update `README.md` and `AGENTS.md` to document `make` / `make fmt` / `make all` and the 500-line / declared-module / action-pin gates.

## 4. Verification

- [x] 4.1 Run `make all` locally in the worktree and verify all gates (`fmt-check`, `size-check`, `declared-check`, `pins-check`, `lint`, `test`, `build`) pass with zero warnings.
