## Context

The app shell renders a persistent `header.rs` (brand, screen nav, theme toggle) above `components/league_selector.rs` (League combobox, Competition selector, Refresh button). Each loaded plugin supplies `Vec<CompetitionSummary>` (`id: String`, `name: String`), where each entry typically identifies a competition and season (e.g., `"1. Fußball-Bundesliga 2025/2026"`).

This change upgrades the competition selector slot in `league_selector.rs` to a rich `SeasonPicker` built with `gpui-kit` `1.2.0` primitives, without changing `fulltime-plugin-api` or the plugin data layer.

## Goals / Non-Goals

**Goals:**
- Make competition/season selection searchable, filterable, and sortable across any plugin's `CompetitionSummary` list.
- Keep the closed trigger compact in `league_selector.rs` at the minimum desktop window width (`960px`).
- Make sort and filter controls disclosable via a visible "Options" row inside the popover so they are discoverable without cluttering the selector bar.
- Handle both multi-year labels (`2025/2026`, `2025-26`), single-year labels (`World Cup 2026`), and labels with no parseable year.
- Respect the repo's 500-line Rust file limit (`make size-check`) by separating pure model/logic/tests from UI rendering if needed.

**Non-Goals:**
- Extending `fulltime-plugin-api` with a separate `season` parameter.
- Redesigning `header.rs` or the league combobox.
- Persisting filter/sort picker state across app launches.

## Decisions

### 1. Dedicated `season_picker` component module under `views/components/`
Add `crates/fulltime-ui/src/ui/views/components/season_picker.rs` (with sibling `season_picker_model.rs` or `season_picker/tests.rs` as needed to stay well under 500 lines per file). Keep `league_selector.rs` responsible only for bar layout.

### 2. Pure `SeasonOption` model and year parser
Map each `CompetitionSummary` into:
```rust
pub struct SeasonOption {
    pub id: String,
    pub label: SharedString,
    pub sort_years: Vec<i32>,
}
```
Parse 4-digit years (`1850..=2199`) and two-digit range suffixes like `2025-26` or `2025/26` (expanding the second token into `2026`) from `label`. If no year is found, `sort_years` is empty and the item stays selectable, falling back to case-insensitive label ordering.

### 3. Filter-before-sort pipeline
Apply search (case-insensitive substring match on `label`) and active filter (`All`, `CurrentDecade`, `Last5Seasons`, or `CustomRange { from: Option<i32>, to: Option<i32> }` with inclusive range intersection against `sort_years`) before applying the selected sort mode (`YearDesc` default, `YearAsc`, or `NameAsc`). Items without `sort_years` are excluded by year-based filters when a year filter is active and included under `All`.

### 4. Compact trigger + `gpui-kit` popover with disclosable Options row
Use `Entity<SeasonPickerState>` owned by `RootView` to persist open/closed state, search input, options-expanded toggle, sort mode, and filter state across renders. Render a compact trigger button showing the currently selected competition label + chevron affordance. When opened, show search input, visible "Options" disclosure row (expanding sort mode buttons + filter preset buttons + custom `from`/`to` year inputs + Clear button), result count ("Showing N of M"), and scrollable selectable list with an empty state when 0 items match.

### 5. Selection preservation
Selecting an item emits a selection event wired to `RootView::select_competition(id, cx)`, closes the popover, and restores focus to the trigger. Changing filters or search never clears `RootView`'s active `selected_competition_id` even when the selected item is currently filtered out.

## Risks / Trade-offs

- **500-line file limit (`make size-check`)** -> Keep `root_view.rs` lean and split `season_picker` into focused submodules (`mod.rs`, `model.rs`, `tests.rs`) if approaching 400 lines.
- **Popover / input primitives in `gpui-kit` 1.2.0** -> Reuse existing `gpui-kit` components (`Popover`, `InputState`/`Input`, `Button`) rather than inventing custom overlay positioning.
- **Ambiguous labels without years** -> Documented fallback to case-insensitive label order; unit tested explicitly.
