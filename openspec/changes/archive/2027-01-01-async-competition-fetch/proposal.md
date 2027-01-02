# Proposal

## Why

`RootView::refetch_competition` currently executes `fetch_standings`, `fetch_fixtures`, and `fetch_results` synchronously on the GPUI main thread whenever the app starts or the user switches competitions. Because each call invokes a WASM plugin that performs live HTTPS requests, the window freezes until all three calls return, and rapid competition switches cannot supersede an in-flight fetch.

## What Changes

- Make `PluginManager` thread-safe (`Send`) and share it via `Arc<Mutex<Box<dyn PluginManager>>>` inside `PluginManagerHandle` so background tasks can invoke plugin fetches without blocking the UI thread.
- Add in-progress lifecycle helpers (`start` / `finish`) on `ActivityController` so asynchronous fetches appear as `InProgress` in the status bar activity spinner while running and transition to `Complete` or `Failed` when done.
- Move competition data fetching (`RootView::refetch_competition`) onto GPUI's background executor with a generation counter and task handle so switching competitions supersedes stale in-flight results and keeps the UI responsive.
- Expose a loading state on `RootView` while a fetch is in flight and update the views when the latest generation's data arrives.

## Capabilities

### New Capabilities

*(none)*

### Modified Capabilities

- `view-shell-layouts`: Competition data fetches run asynchronously off the UI thread, superseding stale in-flight requests when the selection changes.
- `activity-and-alerts`: `ActivityController` supports starting an `InProgress` entry and transitioning it in place to `Complete` or `Failed` so the status bar activity button reflects live background fetches.

## Impact

- `crates/fulltime-ui/src/ui/plugin_manager.rs`: Require `Send` on `PluginManager`, decouple `set_enabled` from `&mut App` (returning `Result<(), String>` so callers can record activity outside the lock), and wrap `PluginManagerHandle` in `Arc<Mutex<...>>`.
- `crates/fulltime-core/src/app/plugin_manager.rs`: Update `FulltimePluginManager` and `build` for the `Arc<Mutex<...>>` handle and `Result`-returning `set_enabled`.
- `crates/fulltime-ui/src/ui/activity.rs`: Add `start` / `finish` methods (plus unit tests) to transition an `InProgress` entry in place.
- `crates/fulltime-ui/src/ui/views/plugins.rs`: Update `PluginManagerHandle` access and record `set_enabled` activity after releasing the lock.
- `crates/fulltime-ui/src/ui/views/root_view.rs`: Spawn background fetches via `cx.spawn` + `cx.background_executor().spawn(...)` with generation tracking, `ActivityController` progress reporting, and stale-response cancellation.
