## 1. Competition/Season Option Model

- [x] 1.1 Create `SeasonOption` (`id`, `label`, `sort_years`) and `From<CompetitionSummary>` conversion under `crates/fulltime-ui/src/ui/views/components/season_picker/`.
- [x] 1.2 Implement year/range parser extracting single 4-digit years (`2026`), full ranges (`2025/2026`, `2025-2026`), and abbreviated ranges (`2025-26`, `2025/26`) from competition labels.
- [x] 1.3 Implement pure, unit-testable `SeasonSort` (`YearDesc`, `YearAsc`, `NameAsc`), `SeasonFilter` (`All`, `CurrentDecade`, `Last5Seasons`, `CustomRange { from, to }`), and `filter_and_sort(...)` applying search + filter before sort.
- [x] 1.4 Ensure non-year labels remain selectable and fall back to case-insensitive label order under year sorts.

## 2. Picker Component (`gpui-kit`)

- [x] 2.1 Implement `SeasonPickerState` entity holding items, selected ID, popover open state, search query/input, options disclosure toggle, active `SeasonSort`, and active `SeasonFilter` + custom range inputs.
- [x] 2.2 Render a compact selector-bar trigger displaying the selected competition label (or placeholder) and a visible chevron affordance.
- [x] 2.3 Render the picker popover with search input, a visible disclosable "Options" row (sort controls, filter presets, custom year range inputs, and Clear Filters action), match count, and scrollable selectable list.
- [x] 2.4 Render a clear empty state when search/filter combinations match zero items.
- [x] 2.5 Keep the current selected competition active even when search/filters exclude it from the visible list; close popover and restore trigger focus on selection.

## 3. League Selector & RootView Integration

- [x] 3.1 Replace the competition combobox slot in `crates/fulltime-ui/src/ui/views/components/league_selector.rs` with `SeasonPicker`.
- [x] 3.2 Wire `SeasonPicker` selection events into `RootView::select_competition` and sync available competitions + active selection when the selected league changes (`root_view.rs` / `root_view/leagues.rs`).
- [x] 3.3 Add localized strings in `crates/fulltime-ui/locales/` for all new UI labels, sort/filter options, and empty state.
- [x] 3.4 Keep `league_selector.rs` layout stable at the 960px minimum window width and ensure every touched Rust file stays under `RUST_FILE_LINE_LIMIT` (500 lines).

## 4. Verification

- [x] 4.1 Add focused unit tests covering year parsing (single, full range, short range, non-year), A-Z sorting, year-aware asc/desc sorting, search, preset filters, custom inclusive range intersection, clearing filters, and synthetic long lists.
- [x] 4.2 Run `make all` (`fmt-check`, `size-check`, `declared-check`, `pins-check`, `lint`, `test`, `build`) with zero warnings.
