## Why

`gpui`, `gpui_platform`, `gpui-component` and `gpui-component-assets` are pinned to git revisions that have to be
kept in step by hand. `gpui-kit` 1.2.0 ships a matching set on crates.io. See ADR 0002 in the root repo.

## What Changes

- Replace the four git dependencies with `gpui-kit = "1.2.0"`, which brings `gpui` 0.3.0 and `gpui-component` 1.2.0.
- Import GPUI, components, assets and platform through `gpui_kit`.
- Remove the macOS dependencies and the `zed-font-kit` git dependency that no source file uses.
- **BREAKING** (build): raise the toolchain from 1.95.0 to 1.100.1, which `gpui` 0.3.0 needs.
- Update call sites for the new APIs.

This supersedes the `fork-gpui-component-gpui-ce` proposal, which was never merged.

## Capabilities

### New Capabilities

- `ui-dependencies`: where `fulltime-ui` and `fulltime-core` get GPUI and its component library from.

### Modified Capabilities

None. `shared-ui-components` keeps its widget choices; `gpui_component` is now reached as `gpui_kit::component`.

## Impact

`Cargo.toml`, `Cargo.lock`, `crates/fulltime-{core,ui}` manifests and sources, `AGENTS.md`, `CLAUDE.md`, `README.md`.
Widget appearance may change with the component library upgrade, so the UI needs a manual pass.
