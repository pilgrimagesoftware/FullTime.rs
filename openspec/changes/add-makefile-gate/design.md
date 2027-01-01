# Design

## Context

`FullTime.rs` shares the `rustfmt.toml` unstable-options configuration (`indent_style = "Visual"`, `wrap_comments = true`, etc.), `gpui-kit` stack, and `cargo-packager` packaging setup of sibling `pilgrimagesoftware` desktop apps (`Knot/App`, `Harbourlight/App`, `dtrpg-app.rs`). Two `FullTime.rs`-specific details shape the `Makefile`:

1. **Non-default WASM workspace member:** `Cargo.toml` sets `default-members = ["crates/fulltime-core", "crates/fulltime-ui"]` and intentionally excludes `crates/fulltime-plugin-fixture` from native builds/tests because it only targets `wasm32-wasip2`. Passing `--workspace` to `cargo clippy` or `cargo build` would try to compile the WASM fixture natively, so `lint` and `build` operate on default members (plus `--features plugin-host` on `fulltime-core`).
2. **Bundled plugin & feature-gated tests:** `fulltime-core`'s plugin-host tests live behind `--features plugin-host` and require the vendored Bundesliga WASM artifact from `./scripts/vendor-bundesliga-plugin.sh`.

## Decisions

### 1. Single-source `RUSTFMT_NIGHTLY` & Homebrew-safe toolchain resolution

- Define `RUSTFMT_NIGHTLY ?= nightly-2026-09-21` and `print-rustfmt-nightly` in `Makefile`, matching `Knot/App`, `Harbourlight/App`, and `dtrpg-app.rs`.
- Invoke `rustfmt` with `RUSTFMT="$$(rustup which --toolchain $(RUSTFMT_NIGHTLY) rustfmt)" rustup run $(RUSTFMT_NIGHTLY) cargo fmt --all` (twice in `fmt` because `indent_style = "Visual"` is not single-pass idempotent).
- Prepend rustup's active `cargo` directory to `PATH` (when `rustup` is available) so local macOS runs don't hit Homebrew's older `cargo` binary.

### 2. Standard gate scripts under `scripts/`

Adopt the three bash 3.2- and Linux-compatible scripts from `Harbourlight/App/scripts/`:
- `scripts/check-file-size.sh` (default limit 500 lines across `crates/**/*.rs`).
- `scripts/check-declared-modules.sh` (ensures every `crates/*/src/**/*.rs` file is declared by its owning module).
- `scripts/check-action-pins.sh` (ensures every third-party `uses:` in `.github/workflows` is pinned to a 40-hex commit SHA).

### 3. `Makefile` targets

- `default: all` / `all: fmt-check size-check declared-check pins-check lint test build`
- `vendor-plugin`: `./scripts/vendor-bundesliga-plugin.sh`
- `lint`: `cargo clippy --all-targets -- -D warnings` and `cargo clippy -p fulltime-core --features plugin-host --all-targets -- -D warnings`
- `test`: depends on `vendor-plugin`, runs `cargo test -p fulltime-core --features plugin-host` and `cargo test -p fulltime-ui`
- `build`: `cargo build`
- `run`: `cargo run -p fulltime-core`
- `package`: `cd crates/fulltime-core && cargo packager --release --formats app,dmg`

### 4. Bring existing files into compliance

- Extract `#[cfg(test)] mod tests` from `crates/fulltime-core/src/plugin_host/registry.rs` (501 lines) into `crates/fulltime-core/src/plugin_host/registry_tests.rs`, declared as `#[cfg(test)] mod registry_tests;` in `crates/fulltime-core/src/plugin_host/mod.rs` (matching `verification_tests.rs`). Widen only the private items those tests need to `pub(super)`.
- Run `make fmt` so `crates/fulltime-ui/src/ui/app/mod.rs` matches `nightly-2026-09-21`.

### 5. CI alignment (`pr.yaml`)

- Replace unpinned `toolchain: nightly` + `cargo +nightly fmt --check` in `.github/workflows/pr.yaml` with `rustup toolchain install "$(make -s print-rustfmt-nightly)" --profile minimal --component rustfmt` and `make fmt-check`.
- Add `make size-check`, `make declared-check`, and `make pins-check` steps to `pr.yaml`.
- Keep `rust-toolchain.toml` (`1.100.1`) active for `cargo clippy`/`build`/`test` steps (avoid setting nightly as default toolchain).
