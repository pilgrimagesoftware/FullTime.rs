# Design

## Context

`RootView` already fetches standings, fixtures, and results asynchronously via `refetch_competition` into `CompetitionData` (`standings: Option<StandingsSnapshot>`, `matches: Vec<FixtureSnapshot>`) and tracks `is_loading: bool`. `competition_data::group_matchdays(&data.matches)` already groups all season fixtures into ordered `MatchdayGroup<'_>` buckets.

However:
1. `standings.rs` only calls `matchday_rail_fixtures(&data.matches, ...)` with no interactive stepper, leaving users unable to browse earlier or later matchdays without leaving Standings.
2. When `refetch_competition` clears `competition_data` and sets `is_loading = true`, the views see `None`/`empty` and fall back to static mockup placeholders ("Sample FC", "2025/26") until the fetch settles.
3. `status_bar.rs` unconditionally renders `"Prototype data is illustrative, not live sports data."` regardless of whether live plugin data is active.

## Decisions

### 1. Matchday Stepper State & Pure Helpers
- Add pure functions in `competition_data.rs`:
  - `default_matchday_index(groups: &[MatchdayGroup<'_>]) -> Option<usize>`: returns the first group containing a `Live` or `Scheduled` fixture, else the last group (`groups.len().checked_sub(1)`).
  - `effective_matchday_index(groups: &[MatchdayGroup<'_>], selected: Option<usize>) -> Option<usize>`: clamps `selected` to `groups.len() - 1` when `Some`, otherwise falls back to `default_matchday_index(groups)`.
- Store `selected_matchday_index: Option<usize>` on `RootView`. Reset it to `None` inside `refetch_competition` when switching competitions.
- Provide `RootView::step_matchday(&mut self, delta: isize, cx: &mut Context<Self>)` and `RootView::reset_matchday(&mut self, cx: &mut Context<Self>)`:
  - Stepping from `None` starts from `default_matchday_index(&groups)` before applying `delta`, clamped to `0..groups.len()`.
  - Prev button is disabled when at index `0` (or no groups); Next button is disabled when at `groups.len() - 1` (or no groups).
  - When `selected_matchday_index` resolves to a different index than `default_matchday_index`, display a compact "Current" ghost button to snap back (`reset_matchday`).
- Render the Matchday Stepper in the Standings matchday rail header (or hero bar + rail header consistently) showing the active group's label (e.g., `"18. Spieltag"` or `"Matchday 18"`) and listing all fixtures in that selected matchday (scrollable / capped cleanly so all fixtures of a matchday are visible and clickable to open Match detail).

### 2. Loading States Without Flashing Mockup Placeholders
- Introduce a small shared loading card / skeleton helper (e.g., in `crates/fulltime-ui/src/ui/views/components/` or a concise helper module to keep every file `<= 500` lines) using existing `ColorTokens` (`surface`, `surface_raised`, `border`, `text_tertiary`) and `gpui_kit`'s `ProgressCircle::new(...).loading(true)`.
- `RootView::render` dispatches Standings, History, Match, and Team to one shared `render_loading_screen` while `is_loading` is true, so the individual renderers stay unaware of loading.
- When `is_loading` is `true` and `data.standings.is_none()` / `data.matches.is_empty()`:
  - Render the screen's hero/header frame with a clean loading indicator and subtle skeleton rows instead of fake "Sample FC" / "2025/26" mockup placeholders.
- When `is_loading` is `false` and no plugin data is present (e.g., no plugins enabled or in standalone placeholder tests):
  - Retain the existing empty-state mockup fallback so existing placeholder specs and tests remain valid.

### 3. Live Status Bar Footer Text
- Pass a compact status descriptor (e.g. `has_live_data: bool` + `is_loading: bool` or `Option<&str>` competition name) into `render_status_bar`.
- When `is_loading` is true: show a concise loading label (e.g., `t!("status_bar.loading")`).
- When live plugin data is present (`data.standings.is_some() || !data.matches.is_empty()`): show live-data attribution (e.g., `t!("status_bar.live_data")`, avoiding the misleading "Prototype data is illustrative..." text).
- Otherwise (no plugin data / placeholder mode): show `t!("status_bar.disclaimer")` as before.

## Risks / Trade-offs
- Keep every `.rs` file strictly `<= 500` lines (`make size-check`). If `standings.rs` approaches 450 lines, extract the loading skeleton component into `crates/fulltime-ui/src/ui/views/components/loading.rs` and declare it in `components/mod.rs`.
- Zero `.unwrap()` / `.expect()` in production UI code; handle empty `groups` safely with `checked_sub` and `.get(...)`.
