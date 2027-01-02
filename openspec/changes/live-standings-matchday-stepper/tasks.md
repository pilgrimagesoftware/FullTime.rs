# Tasks

## 1. Pure matchday-stepping helpers

- [x] 1.1 Add `default_matchday_index` and `effective_matchday_index` (with doc comments, zero `.unwrap()`) to `crates/fulltime-ui/src/ui/views/competition_data.rs`, resolving the first group with a live or scheduled match (else the last group) and clamping explicit selections safely.
- [x] 1.2 Add unit tests in `crates/fulltime-ui/src/ui/views/competition_data.rs` covering empty matches, active mid-season matchday, completed season (defaults to last matchday), clamping out-of-bounds indices, and stepping bounds; verify `cargo test -p fulltime-ui` passes.

## 2. Interactive Matchday Stepper in `RootView` and Standings

- [x] 2.1 Add `selected_matchday_index: Option<usize>` plus `step_matchday(&mut self, delta: isize, cx: &mut Context<Self>)` and `reset_matchday(&mut self, cx: &mut Context<Self>)` to `RootView` (`root_view.rs`), clearing `selected_matchday_index` on competition switch in `root_view/fetch.rs`.
- [x] 2.2 Wire interactive Previous / Next stepper buttons, the active matchday label, and a "Current" reset control (when stepped away from default) into `crates/fulltime-ui/src/ui/views/standings.rs`, displaying that matchday's fixtures in the right rail with click-through to Match detail; add i18n keys in `crates/fulltime-ui/i18n/en.yaml`.
- [x] 2.3 Add `RootView` GPUI tests in `crates/fulltime-ui/src/ui/views/root_view/tests.rs` verifying stepping backward/forward, clamping at first/last matchday, resetting to default, and clearing selection on competition switch.

## 3. Loading states and live status-bar footer

- [x] 3.1 Create a shared loading skeleton/card helper (e.g. `crates/fulltime-ui/src/ui/views/components/loading.rs`, declared in `components/mod.rs`) using `ColorTokens` and `ProgressCircle`, and render loading states in `standings.rs`, `history.rs`, `match_view.rs`, and `team.rs` while `is_loading` is true (keeping mockup fallbacks only when `!is_loading` and no plugin data is available).
- [x] 3.2 Update `crates/fulltime-ui/src/ui/views/status_bar.rs` (and `en.yaml`) so the left footer text reflects loading or live plugin data when active, reserving the prototype disclaimer for placeholder fallback mode.

## 4. Verification

- [x] 4.1 Run `make all` (`fmt-check`, `size-check`, `declared-check`, `pins-check`, `lint`, `test`, `build`) and `openspec validate live-standings-matchday-stepper --strict`; confirm zero warnings and every `.rs` file <= 500 lines.
