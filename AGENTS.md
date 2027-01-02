# AGENTS.md

This file provides guidance to Claude Code (claude.ai/code), Codex (openai.com/codex/), GitHub Copilot (copilot.github.com) when working with code in this repository.

## Project Overview

A native desktop app for football league tables and scores, built with `gpui-kit` on GPUI (the UI
framework behind Zed). League data comes from WASI Component Model plugins implementing
`fulltime-plugin-api`; Bundesliga is the bundled plugin. See `README.md` for the workspace layout,
dev commands, and architecture overview.

## UI Controls

Use `gpui-kit` controls (`gpui_kit::component::*`) by default. Get the user's explicit approval before
building any custom UI control, including when a `gpui-kit` control has a bug or limitation. See
[ADR 0004](https://github.com/pilgrimagesoftware/FullTime/blob/master/docs/adr/0004-prefer-gpui-kit-controls-over-custom-components.md).

## Local Gate

Run `make all` before pushing; `make fmt` formats with the pinned nightly (`RUSTFMT_NIGHTLY` in the
`Makefile`). The gate rejects `.rs` files over 500 lines, source files not declared by their owning
module, and workflow `uses:` not pinned to a 40-character commit SHA.

## Gotchas

- GPUI, the platform layer, the component library and the default assets all come from `gpui-kit`
  (ADR 0002). Import them as `gpui_kit`, `gpui_kit::platform`, `gpui_kit::component` and
  `gpui_kit::assets`; don't add a direct `gpui` dependency.
- `gpui-component` ships widgets that overlap in name but not behavior with hand-rolled
  fulltime-ui code: `gpui_kit::component::badge::Badge` is a notification-count/dot overlay, not the
  same thing as an initials-based avatar badge (that maps to `gpui_kit::component::avatar::Avatar`
  instead). Check the actual widget behavior, not just the name, before assuming a match.
- `gpui-component` widgets read colors from `cx.theme()` (`gpui_kit::component::Theme`), a separate
  global from this app's own `FullTimeTheme`. The two are synced only via
  `data::theme::apply_theme_colors`, called on theme application - a `gpui-component` widget
  using a semantic color field that function doesn't map yet will silently render
  `gpui-component`'s built-in default instead of the active FullTime palette.
- The workspace denies `unwrap()`/`expect()` and `unsafe` via `[workspace.lints]` in the root
  `Cargo.toml` — this applies to every crate in the workspace, not just `fulltime-core`.
- `crates/fulltime-plugin-fixture` is excluded from `cargo build`/`cargo test`'s default set
  (workspace `default-members`) — it only builds for `wasm32-wasip2`, exercised by
  `fulltime-core`'s plugin host tests, not by a normal native build.
- `plugins/bundesliga` is a git submodule with its own `Cargo.lock`/toolchain, excluded from the
  workspace entirely (`exclude` in the root `Cargo.toml`) — it's vendored only so its source is
  available for `scripts/vendor-bundesliga-plugin.sh` to build to `wasm32-wasip2`.
