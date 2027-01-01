# Proposal: Use Zilla Slab for UI Body Font

## Why

Issue `FullTime.rs#63` requests switching the UI body font from `Manrope` to `Zilla Slab` (Google Fonts `ofl/zillaslab`), while keeping `Sora` for headings. Updating both the design tokens and the embedded font assets ensures the new body typography renders consistently across macOS, Linux, and Windows without requiring host OS installation.

## What Changes

- Replace the vendored `Manrope` variable font (`crates/fulltime-ui/assets/fonts/manrope/`) with upstream `Zilla Slab` static TTF assets (`ZillaSlab-Regular.ttf`, `ZillaSlab-Medium.ttf`, `ZillaSlab-SemiBold.ttf`, `ZillaSlab-Bold.ttf`, `ZillaSlab-Italic.ttf`, `ZillaSlab-BoldItalic.ttf`) and `OFL.txt` under `crates/fulltime-ui/assets/fonts/zilla-slab/`.
- Change `DEFAULT_BODY_FONT` in `crates/fulltime-ui/src/data/theme.rs` from `"Manrope"` to `"Zilla Slab"` (keeping `DEFAULT_HEADING_FONT` as `"Sora"`).
- Embed and register all vendored `Zilla Slab` font files alongside `Sora-Variable.ttf` in `crates/fulltime-ui/src/util/init.rs` at app startup before any window is created.
- Update doc comments and unit tests referencing `Manrope` to reference `Zilla Slab`.

## Capabilities

### New Capabilities

(None)

### Modified Capabilities

- `design-tokens`: Update `Style A typography tokens` and `Embedded font assets` so the body font family is `Zilla Slab` (embedded static TTFs + `OFL.txt`) instead of `Manrope`, while keeping `Sora` as the heading font.

## Impact

- `Apps/rust` (`crates/fulltime-ui`): font assets, `src/data/theme.rs`, `src/util/init.rs`, unit tests, and `openspec/specs/design-tokens/spec.md`.
- Closes `pilgrimagesoftware/FullTime.rs#63`.
