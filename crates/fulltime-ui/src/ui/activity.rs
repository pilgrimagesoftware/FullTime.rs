//! Session-only activity/alert log the status bar's Activity and Alerts
//! buttons render from.
//!
//! One [`ActivityEntry`] model with a [`Status`] enum serves both the
//! activity panel (every entry) and the alerts panel (only `Failed`
//! entries, filtered on render) — see
//! `openspec/changes/add-activity-and-alerts-status-bar/design.md` for why
//! this isn't split into two types the way `dtrpg-app.rs` splits
//! `ActivityItem`/`AlertEntry`.

use std::collections::VecDeque;

use chrono::{DateTime, Utc};
use gpui_kit::{App, AppContext as _, Context, Entity, Global};

/// Oldest-evicted-first cap on the in-memory log, matching `dtrpg-app.rs`'s
/// `ALERT_LOG_CAP`. Fixed rather than configurable — see design.md's Open
/// Questions.
const ACTIVITY_LOG_CAP: usize = 50;

/// The final or in-flight state of an [`ActivityEntry`]. `InProgress` is
/// used by asynchronous producers (competition data fetches); see
/// [`ActivityController::start`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    InProgress,
    Complete,
    Failed(String),
}

/// One recorded activity: a plugin load, a plugin enable/disable, or
/// a data fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityEntry {
    pub id:          u64,
    pub label:       String,
    pub status:      Status,
    pub occurred_at: DateTime<Utc>,
}

/// What the status bar's activity button and its popover render from.
#[derive(Debug, Clone)]
pub struct ActivitySnapshot {
    /// Newest first.
    pub entries:           Vec<ActivityEntry>,
    pub in_progress_count: usize,
}

/// What the status bar's alerts button and its popover render from —
/// [`ActivitySnapshot`] filtered to `Failed` entries only.
#[derive(Debug, Clone)]
pub struct AlertHistorySnapshot {
    /// Newest first.
    pub entries:    Vec<ActivityEntry>,
    pub has_unread: bool,
}

/// Owns the activity/alert log. `fulltime-core` calls [`Self::record`] at
/// its plugin load/enable/disable call sites; `fulltime-ui`'s status bar
/// renders from the snapshots.
pub struct ActivityController {
    entries:           VecDeque<ActivityEntry>,
    next_id:           u64,
    alerts_panel_open: bool,
    has_unread_alert:  bool,
}

impl ActivityController {
    pub fn new() -> Self {
        Self { entries:           VecDeque::new(),
               next_id:           0,
               alerts_panel_open: false,
               has_unread_alert:  false, }
    }

    /// Appends a new entry, evicting the oldest if the log is already at
    /// [`ACTIVITY_LOG_CAP`]. A `Failed` entry also marks the alerts button
    /// unread — unless the alerts panel is already open, in which case
    /// there's nothing to mark unread since the user is looking at it.
    pub fn record(&mut self, label: impl Into<String>, status: Status, cx: &mut Context<Self>) {
        if self.entries.len() >= ACTIVITY_LOG_CAP {
            self.entries.pop_front();
        }
        self.mark_unread_if_failed(&status);
        self.entries.push_back(ActivityEntry { id: self.next_id,
                                               label: label.into(),
                                               status,
                                               occurred_at: Utc::now() });
        self.next_id += 1;
        cx.notify();
    }

    /// Records an `InProgress` entry and returns its id for
    /// [`Self::finish`].
    pub fn start(&mut self, label: impl Into<String>, cx: &mut Context<Self>) -> u64 {
        let id = self.next_id;
        self.record(label, Status::InProgress, cx);
        id
    }

    /// Moves entry `id` to `status` in place. Does nothing if the entry has
    /// already been evicted.
    pub fn finish(&mut self, id: u64, status: Status, cx: &mut Context<Self>) {
        if !self.entries.iter().any(|entry| entry.id == id) {
            return;
        }
        self.mark_unread_if_failed(&status);
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) {
            entry.status = status;
            entry.occurred_at = Utc::now();
        }
        cx.notify();
    }

    fn mark_unread_if_failed(&mut self, status: &Status) {
        if matches!(status, Status::Failed(_)) && !self.alerts_panel_open {
            self.has_unread_alert = true;
        }
    }

    /// Tracks the alerts popover's open state; opening it clears the unread
    /// indicator even if no entry was individually read.
    pub fn set_alerts_panel_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.alerts_panel_open = open;
        if open {
            self.has_unread_alert = false;
        }
        cx.notify();
    }

    /// Drops every `Failed` entry and the unread indicator; in-progress and
    /// completed entries stay.
    pub fn clear_alerts(&mut self, cx: &mut Context<Self>) {
        self.entries
            .retain(|entry| !matches!(entry.status, Status::Failed(_)));
        self.has_unread_alert = false;
        cx.notify();
    }

    pub fn activity_snapshot(&self) -> ActivitySnapshot {
        let in_progress_count = self.entries
                                    .iter()
                                    .filter(|entry| matches!(entry.status, Status::InProgress))
                                    .count();
        ActivitySnapshot { entries: self.entries.iter().rev().cloned().collect(),
                           in_progress_count }
    }

    pub fn alert_history_snapshot(&self) -> AlertHistorySnapshot {
        let entries = self.entries
                          .iter()
                          .rev()
                          .filter(|entry| matches!(entry.status, Status::Failed(_)))
                          .cloned()
                          .collect();
        AlertHistorySnapshot { entries,
                               has_unread: self.has_unread_alert }
    }
}

impl Default for ActivityController {
    fn default() -> Self {
        Self::new()
    }
}

/// [`Global`] wrapper so a shared [`ActivityController`] entity can be
/// reached from anywhere with an `App`/`Context`, matching
/// [`crate::ui::plugin_manager::PluginManagerHandle`]'s pattern.
pub struct ActivityControllerHandle(pub Entity<ActivityController>);

impl Global for ActivityControllerHandle {}

/// Installs the activity controller as a global, if not already installed,
/// and returns it.
///
/// Must run before anything records into or renders from it — in
/// particular, before `fulltime-core`'s plugin manager starts recording
/// load outcomes, so callers install this ahead of
/// `app::plugin_manager::build()` rather than waiting for
/// `fulltime-ui::util::init::init_globals`.
pub fn install(cx: &mut App) -> Entity<ActivityController> {
    if !cx.has_global::<ActivityControllerHandle>() {
        let entity = cx.new(|_| ActivityController::new());
        cx.set_global(ActivityControllerHandle(entity));
    }
    cx.global::<ActivityControllerHandle>().0.clone()
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;

    use super::*;

    #[gpui_kit::test]
    fn eviction_removes_oldest_entry_first(cx: &mut TestAppContext) {
        let controller = cx.new(|_| ActivityController::new());
        controller.update(cx, |controller, cx| {
                      for i in 0..ACTIVITY_LOG_CAP {
                          controller.record(format!("entry-{i}"), Status::Complete, cx);
                      }
                      controller.record("overflow", Status::Complete, cx);
                  });

        let snapshot = controller.read_with(cx, |controller, _| controller.activity_snapshot());
        assert_eq!(snapshot.entries.len(), ACTIVITY_LOG_CAP);
        assert!(snapshot.entries
                        .iter()
                        .all(|entry| entry.label != "entry-0"));
        assert_eq!(snapshot.entries.first().map(|entry| entry.label.as_str()),
                   Some("overflow"));
    }

    #[gpui_kit::test]
    fn alert_snapshot_includes_only_failed_entries(cx: &mut TestAppContext) {
        let controller = cx.new(|_| ActivityController::new());
        controller.update(cx, |controller, cx| {
                      controller.record("ok", Status::Complete, cx);
                      controller.record("bad", Status::Failed("boom".into()), cx);
                  });

        let snapshot =
            controller.read_with(cx, |controller, _| controller.alert_history_snapshot());
        assert_eq!(snapshot.entries.len(), 1);
        assert_eq!(snapshot.entries[0].label, "bad");
    }

    #[gpui_kit::test]
    fn opening_alerts_panel_clears_unread(cx: &mut TestAppContext) {
        let controller = cx.new(|_| ActivityController::new());
        controller.update(cx, |controller, cx| {
                      controller.record("bad", Status::Failed("boom".into()), cx);
                  });
        assert!(controller.read_with(cx, |controller, _| {
                              controller.alert_history_snapshot().has_unread
                          }));

        controller.update(cx, |controller, cx| {
                      controller.set_alerts_panel_open(true, cx);
                  });
        assert!(!controller.read_with(cx, |controller, _| {
                               controller.alert_history_snapshot().has_unread
                           }));
    }

    #[gpui_kit::test]
    fn clearing_alerts_removes_only_failed_entries(cx: &mut TestAppContext) {
        let controller = cx.new(|_| ActivityController::new());
        controller.update(cx, |controller, cx| {
                      controller.record("ok", Status::Complete, cx);
                      controller.record("bad", Status::Failed("boom".into()), cx);
                      controller.start("running", cx);
                      controller.clear_alerts(cx);
                  });

        let alerts = controller.read_with(cx, |c, _| c.alert_history_snapshot());
        let activity = controller.read_with(cx, |c, _| c.activity_snapshot());
        assert!(alerts.entries.is_empty() && !alerts.has_unread);
        let labels: Vec<_> = activity.entries.iter().map(|e| e.label.as_str()).collect();
        assert_eq!(labels, ["running", "ok"]);
    }

    #[gpui_kit::test]
    fn start_counts_in_progress_until_finished(cx: &mut TestAppContext) {
        let controller = cx.new(|_| ActivityController::new());
        let id = controller.update(cx, |controller, cx| controller.start("fetch", cx));
        assert_eq!(controller.read_with(cx, |c, _| c.activity_snapshot().in_progress_count),
                   1);

        controller.update(cx, |controller, cx| {
                      controller.finish(id, Status::Complete, cx)
                  });

        let snapshot = controller.read_with(cx, |c, _| c.activity_snapshot());
        assert_eq!(snapshot.in_progress_count, 0);
        assert_eq!(snapshot.entries.len(), 1);
        assert_eq!(snapshot.entries[0].status, Status::Complete);
    }

    #[gpui_kit::test]
    fn finishing_as_failed_marks_alerts_unread(cx: &mut TestAppContext) {
        let controller = cx.new(|_| ActivityController::new());
        controller.update(cx, |controller, cx| {
                      let id = controller.start("fetch", cx);
                      controller.finish(id, Status::Failed("boom".into()), cx);
                  });

        let snapshot = controller.read_with(cx, |c, _| c.alert_history_snapshot());
        assert!(snapshot.has_unread);
        assert_eq!(snapshot.entries.len(), 1);
    }

    #[gpui_kit::test]
    fn finishing_an_evicted_entry_does_nothing(cx: &mut TestAppContext) {
        let controller = cx.new(|_| ActivityController::new());
        controller.update(cx, |controller, cx| {
                      let id = controller.start("fetch", cx);
                      for i in 0..ACTIVITY_LOG_CAP {
                          controller.record(format!("entry-{i}"), Status::Complete, cx);
                      }
                      controller.finish(id, Status::Failed("late".into()), cx);
                  });

        assert!(!controller.read_with(cx, |c, _| c.alert_history_snapshot().has_unread));
    }
}
