# Design

## Context

See `proposal.md` for motivation. `PluginManagerHandle` currently stores `Box<dyn PluginManager>` directly as a GPUI global (`!Send`), forcing `RootView::refetch_competition` to borrow the global mutably on the UI thread for the duration of three synchronous WASM/HTTPS calls (`fetch_standings`, `fetch_fixtures`, `fetch_results`). Meanwhile, `FulltimePluginManager` already wraps `PluginHost` (`Engine`, `Linker`, `tokio::runtime::Runtime`, `reqwest::Client`, `AbortHandle`) and `PluginRegistry`, which are all `Send`, and `ActivityController` already reserves `Status::InProgress` for async producers.

## Goals / Non-Goals

**Goals:**
- Run competition data fetches (`fetch_standings`, `fetch_fixtures`, `fetch_results`) on GPUI's background executor without blocking the main thread.
- Prevent stale-write races when a user switches competitions or leagues while an earlier fetch is still running.
- Surface fetch progress through the existing status bar `ActivityController` spinner (`Status::InProgress` -> `Complete` / `Failed`).
- Preserve the architectural boundary: `fulltime-ui` must still have zero dependency on `wasmtime` or `fulltime-plugin-api`.

**Non-Goals:**
- Concurrent parallel plugin calls inside `PluginHost` (a single `Mutex` around `Box<dyn PluginManager>` serializes host access safely; concurrent plugin execution is not required here).
- Persisted disk caching or refresh-cooldown UI (tracked separately).
- Moving `available_leagues` / `list` off the UI thread (they are fast in-memory lookups).

## Decisions

1. **Shared `Arc<Mutex<Box<dyn PluginManager>>>` handle with `PluginManager: Send + 'static`**
   - `PluginManagerHandle` wraps `Arc<Mutex<Box<dyn PluginManager>>>`, allowing `RootView` to clone the `Arc` cheaply on the UI thread and move the clone into `cx.background_executor().spawn(...)`.
   - *Alternative considered*: Channel-based dedicated actor thread. Rejected for now because `Mutex<Box<dyn PluginManager>>` keeps the existing trait ergonomics, requires zero extra background threads when idle, and compiles directly in unit tests with fake `PluginManager` implementations.
   - To avoid holding the `Mutex` across GPUI `App` updates (potential lock inversion), `PluginManager::set_enabled(&mut self, id: &str, enabled: bool) -> Result<(), String>` drops its `&mut App` parameter and returns the outcome so the UI caller (`views/plugins.rs`) records the activity entry after releasing the lock.

2. **Generation counter + stored `Task<()>` on `RootView`**
   - `RootView` increments `fetch_generation: u64` on every `refetch_competition` call, resets per-competition selection (`selected_team_id`, `selected_fixture_id`, `history_open_rows`), clears stale `competition_data` (or marks `is_loading = true`), and replaces `_fetch_task: Option<Task<()>>` with the new `cx.spawn(...)` task.
   - Dropping the previous `Task<()>` cancels the UI-side continuation; additionally checking `this.fetch_generation == generation` before applying fetched data guarantees a late background response can never overwrite a newer selection.
   - When a task is superseded, its `InProgress` activity entry is still finalized (e.g. marked `Complete` or cancelled) when the previous fetch is replaced or finishes so `in_progress_count` never leaks.

3. **In-place `ActivityController::start` / `finish`**
   - `ActivityController::start(&mut self, label: impl Into<String>, cx: &mut Context<Self>) -> u64` records an `InProgress` entry and returns its `id`.
   - `ActivityController::finish(&mut self, id: u64, status: Status, cx: &mut Context<Self>)` locates the entry by `id` (if not already evicted past `ACTIVITY_LOG_CAP`), updates its `status` and `occurred_at`, marks `has_unread_alert` if `Failed` and alerts panel is closed, and calls `cx.notify()`.
   - Because `ActivityController::finish` is a no-op if `id` was evicted, rapid activity bursts never panic.

## Risks / Trade-offs

- **[Mutex contention while a slow background fetch holds the lock]** → Clicking the Plugins toggle or switching competitions while a slow fetch is in flight will wait on the `Mutex` for the current plugin call to finish (bounded by `PLUGIN_CALL_TIMEOUT` / `REQUEST_TIMEOUT`). Acceptable for single-user desktop use; if ever noticeable, `PluginManager` can split `list`/`available_leagues` from fetch execution or move to an actor.
- **[Poisoned `Mutex` if a test or unexpected panic occurs while locked]** → Recover via `.unwrap_or_else(|e| e.into_inner())` (or log & return empty) rather than panicking the UI thread; keep zero `.unwrap()` in production code.
- **[Leaked `InProgress` count if a `Task<()>` is dropped on supersession]** → Finish the previous activity entry synchronously inside `refetch_competition` before starting the new one (storing `active_fetch_activity: Option<u64>` on `RootView`), so `in_progress_count` is always exact even when tasks are dropped early.
