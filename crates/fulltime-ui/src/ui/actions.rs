//! App-level and window-level gpui actions for FullTime.

use gpui_kit::{App, KeyBinding, actions};

// App-level actions
actions!(fulltime,
         [Quit, HideApplication, HideOthers, ShowAll, About]);

// Window-level actions
actions!(fulltime, [Minimize, Zoom, ToggleFullscreen]);

/// Keystroke for [`RefreshCompetition`].
pub const REFRESH_KEY: &str = if cfg!(target_os = "macos") {
    "cmd-r"
}
else {
    "ctrl-r"
};

// Main view actions
actions!(fulltime, [RefreshCompetition]);

/// Binds [`RefreshCompetition`] to [`REFRESH_KEY`].
pub fn bind_refresh_key(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(REFRESH_KEY, RefreshCompetition, None)]);
}
