## Why

Under the plugin-driven shell (`header.rs` + `league_selector.rs`), a league plugin can return many historical competitions/seasons (e.g. `1. Fußball-Bundesliga 2025/2026`, `2024/2025`, cups, or tournament editions). The current `CompetitionComboboxState` in `league_selector.rs` supports plain text search only: users cannot sort chronologically vs. alphabetically, narrow by decade/recent seasons/custom year range, or inspect long multi-season lists without cluttering the selector bar.

## What Changes

- Replace the plain competition combobox in `league_selector.rs` with a dedicated, discoverable `SeasonPicker` (`views/components/season_picker.rs`) built on `gpui-kit` primitives.
- Parse years and year ranges from each `CompetitionSummary.name` so the picker works across any plugin's competition naming format (`YYYY/YYYY`, `YYYY-YY`, single years, or non-year labels).
- Add competition/season search by visible label, preset filters (All, Current Decade, Last 5 Seasons), and custom inclusive year-range filtering, with a clear-filters action and empty state.
- Add configurable sorting:
  - Case-insensitive A–Z collation by display label.
  - Intelligent chronological sorting (newest-first and oldest-first) by parsed year/year-range, falling back to label collation when no year is present.
- Keep the default selector-bar trigger compact with a visible disclosure chevron, and expose a visible disclosable "Options" row inside the popover for sort/filter controls.
- Preserve existing `RootView::select_competition` behavior and keep the currently selected competition active even if an active filter hides it from the visible list.

## Capabilities

### New Capabilities

- `season-picker-ux`: Searchable, filterable, and sortable competition/season selection with a disclosable options row in the league selector bar.

### Modified Capabilities

- None.

## Impact

- `crates/fulltime-ui/src/ui/views/components/season_picker.rs` (new, plus tests module if needed to stay under the 500-line file limit): `SeasonOption` model, year parser, search/filter/sort logic, and `SeasonPicker` entity/view.
- `crates/fulltime-ui/src/ui/views/components/league_selector.rs`: swap the competition combobox slot to render `SeasonPicker` while keeping league combobox and refresh control layout stable at 960px minimum window width.
- `crates/fulltime-ui/src/ui/views/root_view.rs` & `root_view/leagues.rs`: wire `SeasonPicker` selection callback to `RootView::select_competition` and sync available `CompetitionSummary` items when the active league changes.
- `crates/fulltime-ui/locales/`: add i18n strings for picker labels, sort modes, filter presets, and empty state.
