## Why

The Standings table is a CSS grid and the Stats form table is flex rows. ADR 0004 requires `gpui-kit` controls, and
neither hand-rolled table can sort, resize columns or be driven from the keyboard.

## What Changes

- Replace both tables with `gpui_kit::component::table::DataTable` over one shared delegate.
- Add column sorting, resizing, double-click auto-fit, row selection and Enter to open a club.
- Map the component theme's table colors to the FullTime light and dark palettes.
- Move column headers into the translation file.

## Capabilities

### New Capabilities

### Modified Capabilities

- `view-shell-layouts`: the Standings and last-five form tables become interactive data tables.

## Impact

`fulltime-ui`: new `ui/views/club_table.rs`; `standings.rs`, `stats.rs`, `root_view.rs`, `data/theme.rs` and
`i18n/en.yaml` change. No new dependencies.
