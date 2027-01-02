//! Application shell modules for the Rust desktop frontend.

mod assets;
mod plugin_manager;

use fulltime_ui::data::preferences::PreferencesStore;
use fulltime_ui::ui::app::setup;
use gpui_kit::*;

/// Boots the GPUI application shell. No service factories are wired up
/// yet — this is the scaffolding pass only; league/match/team data fetching
/// gets wired in once the OpenLigaDB/TheSportsDB port lands. The plugin
/// host is the exception (see `plugin_manager`): it's built and installed
/// as a global before `setup` opens the main window, so the Plugins screen
/// has real data on first render.
pub fn run() {
    application().with_assets(assets::Assets::new("assets/icons"))
                 .with_quit_mode(QuitMode::LastWindowClosed)
                 .run(|cx| {
                     // Installed ahead of `plugin_manager::build`, so its
                     // startup load outcomes have somewhere to record into
                     // (see `plugin_manager::build`'s doc comment).
                     fulltime_ui::ui::activity::install(cx);

                     match plugin_manager::build(cx) {
                         Ok(handle) => cx.set_global(handle),
                         Err(error) => {
                             tracing::error!(%error, "failed to initialize plugin host")
                         }
                     }

                     // Before `setup`, which reads the saved theme.
                     let preferences = plugin_manager::app_data_dir().join("preferences.json");
                     cx.set_global(PreferencesStore::load_from_file(preferences));

                     setup(cx);
                 });
}
