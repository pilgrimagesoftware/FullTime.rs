use gpui_kit::TestAppContext;

use crate::data::theme::FullTimeTheme;
use crate::ui::activity;
use crate::ui::plugin_manager::{
    CompetitionSummary, FixtureSnapshot, LeagueSummary, PluginManager, PluginManagerHandle,
    PluginSummary, StandingsSnapshot,
};
use crate::ui::views::root_view::RootView;

/// Lists one outdated plugin and one that failed to load; serves no data.
struct TwoPlugins;

impl PluginManager for TwoPlugins {
    fn list(&self) -> Vec<PluginSummary> {
        [("outdated", Some("1.1.0")), ("current", None)]
            .into_iter()
            .map(|(id, latest)| PluginSummary { id:             id.into(),
                                                version:        "1.0.0".into(),
                                                enabled:        true,
                                                latest_version: latest.map(Into::into),
                                                load_error:     (id == "current").then(|| {
                                                    "incompatible schema".into()
                                                }), })
            .collect()
    }

    fn set_enabled(&mut self, _id: &str, _enabled: bool) -> Result<(), String> {
        Ok(())
    }

    fn available_leagues(&self) -> Vec<LeagueSummary> {
        Vec::new()
    }

    fn competitions(&mut self, _plugin_id: &str) -> Vec<CompetitionSummary> {
        Vec::new()
    }

    fn fetch_standings(&mut self, _plugin_id: &str, _competition_id: &str)
                       -> Result<StandingsSnapshot, String> {
        Err("unused".into())
    }

    fn fetch_fixtures(&mut self, _plugin_id: &str, _competition_id: &str)
                      -> Result<Vec<FixtureSnapshot>, String> {
        Err("unused".into())
    }

    fn fetch_results(&mut self, _plugin_id: &str, _competition_id: &str)
                     -> Result<Vec<FixtureSnapshot>, String> {
        Err("unused".into())
    }
}

#[gpui_kit::test]
fn update_tag_shows_only_for_a_plugin_with_a_newer_release(cx: &mut TestAppContext) {
    cx.update(|cx| {
          gpui_kit::component::init(cx);
          cx.set_global(FullTimeTheme::default_theme());
          cx.set_global(PluginManagerHandle::new(TwoPlugins));
          activity::install(cx);
      });
    let (view, cx) = cx.add_window_view(RootView::new);
    view.update(cx, |view, cx| view.toggle_plugins_screen(cx));
    cx.run_until_parked();

    assert!(cx.debug_bounds("plugin-update-outdated").is_some());
    assert!(cx.debug_bounds("plugin-update-current").is_none());
}

#[gpui_kit::test]
fn failed_tag_and_error_show_only_for_a_plugin_that_failed_to_load(cx: &mut TestAppContext) {
    cx.update(|cx| {
          gpui_kit::component::init(cx);
          cx.set_global(FullTimeTheme::default_theme());
          cx.set_global(PluginManagerHandle::new(TwoPlugins));
          activity::install(cx);
      });
    let (view, cx) = cx.add_window_view(RootView::new);
    view.update(cx, |view, cx| view.toggle_plugins_screen(cx));
    cx.run_until_parked();

    assert!(cx.debug_bounds("plugin-failed-current").is_some());
    assert!(cx.debug_bounds("plugin-error-current").is_some());
    assert!(cx.debug_bounds("plugin-failed-outdated").is_none());
    assert!(cx.debug_bounds("plugin-error-outdated").is_none());
}
