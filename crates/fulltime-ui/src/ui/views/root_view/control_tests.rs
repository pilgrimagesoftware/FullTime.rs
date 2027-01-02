//! GPUI tests of the `gpui-kit` controls on the app's screens.

use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext};

use super::RootView;
use super::tests::setup;
use crate::data::theme::{FullTimeTheme, ThemeKey, apply_theme_colors};
use crate::ui::app_state::AppScreen;
use crate::ui::plugin_manager::ScoreSnapshot;

fn painted(selector: &'static str, cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds(selector).is_some()
}

fn click(selector: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(selector);
    assert!(bounds.is_some(), "{selector} is not painted");
    if let Some(bounds) = bounds {
        cx.simulate_click(bounds.center(), Modifiers::default());
        cx.run_until_parked();
    }
}

fn show(view: &Entity<RootView>, screen: AppScreen, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| view.set_screen(screen, cx));
    cx.run_until_parked();
}

fn open_rows(view: &Entity<RootView>, cx: &mut VisualTestContext) -> Vec<usize> {
    view.read_with(cx, |view, _| {
            let mut rows: Vec<usize> = view.history_open_rows.iter().copied().collect();
            rows.sort_unstable();
            rows
        })
}

#[gpui_kit::test]
fn matchdays_expand_and_collapse_independently(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    cx.run_until_parked();
    show(&view, AppScreen::History, cx);
    assert!(!painted("history-body-0", cx));

    click("history-label-0", cx);
    click("history-label-1", cx);
    assert_eq!(open_rows(&view, cx), [0, 1]);
    assert!(painted("history-body-0", cx));

    click("history-label-0", cx);
    assert_eq!(open_rows(&view, cx), [1]);
}

#[gpui_kit::test]
fn the_standings_link_navigates_without_toggling_its_matchday(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    cx.run_until_parked();
    show(&view, AppScreen::History, cx);

    click("history-link-0", cx);

    assert_eq!(view.read_with(cx, |view, _| view.active_screen),
               AppScreen::Standings);
    assert!(open_rows(&view, cx).is_empty());
}

#[gpui_kit::test]
fn a_failed_fetch_shows_an_alert_whose_retry_refetches(cx: &mut TestAppContext) {
    let (view, cx, fetched) = setup(cx);
    view.update(cx, |view, cx| view.select_competition("broken".into(), cx));
    cx.run_until_parked();
    assert!(painted("fetch-error-alert", cx));

    click("fetch-error-retry", cx);

    assert_eq!(fetched.lock().map(|fetched| fetched.len()).ok(), Some(3));
}

#[gpui_kit::test]
fn the_theme_button_switches_between_light_and_dark(cx: &mut TestAppContext) {
    let (_view, cx, _) = setup(cx);
    cx.run_until_parked();

    for expected in [ThemeKey::PitchNight, ThemeKey::Pitch] {
        click("theme-toggle", cx);
        assert_eq!(cx.update(|_, cx| cx.global::<FullTimeTheme>().key),
                   expected);
    }
}

#[gpui_kit::test]
fn skeletons_paint_while_the_first_fetch_is_in_flight(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    view.update(cx, |view, cx| {
            view.is_loading = true;
            view.competition_data = Default::default();
            cx.notify();
        });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    assert!(painted("loading-skeleton-0", cx));
    assert!(painted("loading-skeleton-5", cx));
}

#[gpui_kit::test]
fn stats_show_an_empty_state_then_cards(cx: &mut TestAppContext) {
    let (view, cx, _) = setup(cx);
    cx.run_until_parked();
    show(&view, AppScreen::Stats, cx);
    // The fake's finished match has no score, so nothing counts as completed.
    assert!(painted("stats-empty", cx));

    view.update(cx, |view, cx| {
            let mut data = (*view.competition_data).clone();
            data.matches[0].score = Some(ScoreSnapshot { home: 0, away: 0 });
            view.competition_data = data.into();
            cx.notify();
        });
    cx.run_until_parked();
    assert!(painted("stats-form-card", cx));
    // A goalless draw puts nobody in the biggest wins.
    assert!(painted("stats-none-yet", cx));

    view.update(cx, |view, cx| {
            view.competition_data = Default::default();
            cx.notify();
        });
    cx.run_until_parked();

    assert!(painted("stats-empty", cx));
    assert!(!painted("stats-form-card", cx));
}

#[test]
fn both_palettes_reach_the_new_control_colors() {
    for key in [ThemeKey::Pitch, ThemeKey::PitchNight] {
        let colors = FullTimeTheme::for_key(key).colors;
        let mut theme = gpui_kit::component::Theme::default();
        apply_theme_colors(&mut theme, &colors);

        assert_eq!(theme.colors.skeleton, colors.surface_alt, "{key:?}");
        assert_eq!(theme.colors.accordion, colors.surface_alt, "{key:?}");
        assert_eq!(theme.colors.list_active, colors.accent_soft, "{key:?}");
        assert_eq!(theme.colors.list_hover, colors.hover, "{key:?}");
        assert_eq!(theme.colors.group_box_foreground, colors.text_primary,
                   "{key:?}");
    }
}
