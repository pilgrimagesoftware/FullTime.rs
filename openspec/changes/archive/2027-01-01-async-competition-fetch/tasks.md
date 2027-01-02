# Tasks

## 1. Thread-safe `PluginManager` handle

- [x] 1.1 Add `Send` bound to `PluginManager`, change `set_enabled(&mut self, id: &str, enabled: bool) -> Result<(), String>` (removing `&mut App`), and wrap `PluginManagerHandle` in `Arc<Mutex<Box<dyn PluginManager>>>` with doc comments in `crates/fulltime-ui/src/ui/plugin_manager.rs`; verify `cargo check -p fulltime-ui` passes (after 1.2/1.3).
- [x] 1.2 Update `FulltimePluginManager` and `build` in `crates/fulltime-core/src/app/plugin_manager.rs` for the `Arc<Mutex<...>>` handle and `Result`-returning `set_enabled`; verify `cargo check -p fulltime-core` passes.
- [x] 1.3 Update `crates/fulltime-ui/src/ui/views/plugins.rs` to access `PluginManagerHandle` via the mutex without holding the lock across `ActivityController` updates, recording enable/disable activity after unlocking; verify `cargo test -p fulltime-ui` passes.

## 2. In-progress activity lifecycle

- [x] 2.1 Add `ActivityController::start(&mut self, label: impl Into<String>, cx: &mut Context<Self>) -> u64` and `ActivityController::finish(&mut self, id: u64, status: Status, cx: &mut Context<Self>)` with doc comments in `crates/fulltime-ui/src/ui/activity.rs`, updating `in_progress_count` and `has_unread_alert` cleanly and handling evicted IDs without panicking.
- [x] 2.2 Add unit tests in `crates/fulltime-ui/src/ui/activity.rs` covering `start` -> `InProgress` count increment, `finish` -> `Complete` / `Failed` (including unread alert flag), and `finish` on an evicted ID; verify `cargo test -p fulltime-ui` passes.

## 3. Asynchronous competition fetch in `RootView`

- [x] 3.1 Update `RootView` in `crates/fulltime-ui/src/ui/views/root_view.rs` to track `fetch_generation: u64`, `_fetch_task: Option<Task<()>>`, `active_fetch_activity: Option<u64>`, and `is_loading: bool`, and move `refetch_competition`'s `fetch_standings`/`fetch_fixtures`/`fetch_results` calls onto `cx.background_executor().spawn(...)` via `cx.spawn(...)`.
- [x] 3.2 Finalize any prior `active_fetch_activity` before starting a new fetch, discard late results whose `generation != self.fetch_generation`, and update `competition_data` + `is_loading` + `ActivityController` on completion; add unit tests for generation supersession and activity lifecycle (using a fake `PluginManager` or GPUI test context) and verify `cargo test -p fulltime-ui` passes.

## 4. Integration verification

- [x] 4.1 Run `make all` in `Apps/rust` (including `fmt-check`, `size-check` keeping every `.rs` file <=500 lines, `declared-check`, `pins-check`, `lint`, `test`, `build`) and confirm zero warnings and all tests passing.

## Workflow follow-up

- Two independent review rounds required (concurrency change).
- Archive `async-competition-fetch` after PR merges into `develop`.
