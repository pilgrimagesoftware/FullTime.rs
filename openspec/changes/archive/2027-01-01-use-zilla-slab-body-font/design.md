## Context

`FontSelections` (`crates/fulltime-ui/src/data/theme.rs`) currently selects `Sora` for headings and `Manrope` for body text, and `crates/fulltime-ui/src/util/init.rs` embeds both variable fonts via `include_bytes!` and registers them via `cx.text_system().add_fonts(...)` at startup before any window renders.

Unlike `Sora` and `Manrope`, upstream `google/fonts` (`ofl/zillaslab`) distributes `Zilla Slab` only as static per-weight/style `.ttf` files (no variable font file exists).

## Goals / Non-Goals

**Goals:**
- Switch the default UI body font family from `Manrope` to `Zilla Slab` across all views and `gpui-component` widgets (`theme.font_family` is already synced from `FullTimeTheme.fonts.body_font`).
- Keep `Sora` unchanged as the heading font family.
- Embed the required `Zilla Slab` weights and italic variants at compile time so the app never falls back to a host OS font.
- Remove the now-unused `Manrope` font assets and references to avoid dead binary weight.

**Non-Goals:**
- Changing the type scale, color palette, or heading font (`Sora`).
- Adding runtime font selection or user font preferences.
- Vendoring unused `Light` / `MediumItalic` / `SemiBoldItalic` static faces unless needed later.

## Decisions

- **Vendor static TTFs for the weights used in the UI (`Regular`, `Medium`, `SemiBold`, `Bold`, `Italic`, `BoldItalic`) plus `OFL.txt`** under `crates/fulltime-ui/assets/fonts/zilla-slab/` from `google/fonts` `ofl/zillaslab`. These cover `NORMAL` (400), `MEDIUM` (500), `SEMIBOLD` (600), and `BOLD` (700) plus standard italic styles used by UI copy and tables without bloating the binary with unused light/extra-italic weights.
- **Embed via `include_bytes!` and register in `util/init.rs`** alongside `SORA_VARIABLE`, preserving the fatal `.expect(...)` registration contract from `embed-claude-design-fonts`.
- **Delete `crates/fulltime-ui/assets/fonts/manrope/`** so no unreferenced font binary stays in the repository or compiled app.

## Risks / Trade-offs

- [Static TTFs increase binary size slightly more than a single variable TTF (~600 KB total for 6 faces vs ~165 KB for Manrope variable)] -> Acceptable for a desktop binary; removing `Manrope-Variable.ttf` offsets part of the delta.
- [Slab-serif horizontal metrics differ slightly from Manrope] -> Visually verify during the manual UI pass (`migrate-to-gpui-kit` task 3.3 / UX pass).

## Open Questions

None.
