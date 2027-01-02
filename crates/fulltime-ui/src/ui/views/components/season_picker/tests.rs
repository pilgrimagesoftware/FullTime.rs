use chrono::NaiveDate;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use pretty_assertions::assert_eq;

use super::*;

fn option(name: &str) -> SeasonOption {
    SeasonOption::from(CompetitionSummary { id:   name.into(),
                                            name: name.into(), })
}

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, 2).unwrap_or_default()
}

fn labels(names: &[&str], query: &str, filter: SeasonFilter, sort: SeasonSort) -> Vec<String> {
    let options: Vec<SeasonOption> = names.iter().map(|name| option(name)).collect();
    filter_and_sort(&options, query, filter, sort, today()).into_iter()
                                                           .map(|option| option.label.to_string())
                                                           .collect()
}

#[test]
fn years_are_parsed_from_labels() {
    let cases: [(&str, &[i32]); 9] = [("World Cup 2026", &[2026]),
                                      ("1. Bundesliga 2025/2026", &[2025, 2026]),
                                      ("2025-2026", &[2025, 2026]),
                                      ("Liga 2025-26", &[2025, 2026]),
                                      ("Liga 2025/26", &[2025, 2026]),
                                      ("Liga 1999/00", &[1999, 2000]),
                                      ("Cup 2026-06", &[2026]),
                                      ("3. Liga", &[]),
                                      ("Code 123456", &[])];
    for (label, years) in cases {
        assert_eq!(parse_years(label), years, "{label}");
    }
}

#[test]
fn name_sort_ignores_case() {
    assert_eq!(labels(&["beta", "Alpha", "gamma"],
                      "",
                      SeasonFilter::All,
                      SeasonSort::NameAsc),
               ["Alpha", "beta", "gamma"]);
}

#[test]
fn year_sorts_put_undated_labels_last_in_label_order() {
    let names = ["zeta", "Cup 2024", "Alpha", "Liga 2025/26"];
    for (sort, expected) in [(SeasonSort::YearDesc, ["Liga 2025/26", "Cup 2024", "Alpha", "zeta"]),
                             (SeasonSort::YearAsc, ["Cup 2024", "Liga 2025/26", "Alpha", "zeta"])]
    {
        assert_eq!(labels(&names, "", SeasonFilter::All, sort), expected);
    }
}

#[test]
fn search_and_filters_narrow_the_list() {
    let names = ["Liga 2018/19",
                 "Liga 2021/22",
                 "Liga 2022/23",
                 "Liga 2026/27",
                 "Open"];
    let range = |from, to| SeasonFilter::CustomRange { from, to };
    let cases: [(&str, SeasonFilter, &[&str]); 7] =
        [("open", SeasonFilter::All, &["Open"]),
         ("none", SeasonFilter::All, &[]),
         ("", SeasonFilter::CurrentDecade, &["Liga 2026/27", "Liga 2022/23", "Liga 2021/22"]),
         ("", SeasonFilter::Last5Seasons, &["Liga 2026/27", "Liga 2022/23"]),
         ("", range(Some(2019), Some(2021)), &["Liga 2021/22", "Liga 2018/19"]),
         ("", range(None, Some(2018)), &["Liga 2018/19"]),
         ("",
          range(None, None),
          &["Liga 2026/27",
            "Liga 2022/23",
            "Liga 2021/22",
            "Liga 2018/19",
            "Open"])];
    for (query, filter, expected) in cases {
        assert_eq!(labels(&names, query, filter, SeasonSort::YearDesc),
                   expected,
                   "{query:?} {filter:?}");
    }
}

#[test]
fn long_lists_are_ordered_completely() {
    let options: Vec<SeasonOption> = (1900..2100).map(|year| option(&format!("Liga {year}")))
                                                 .collect();
    let visible = filter_and_sort(&options,
                                  "",
                                  SeasonFilter::All,
                                  SeasonSort::YearDesc,
                                  today());
    assert_eq!((visible.len(), visible[0].label.as_ref()),
               (200, "Liga 2099"));
}

fn picker(cx: &mut TestAppContext) -> (Entity<SeasonPickerState>, &mut VisualTestContext) {
    cx.update(gpui_kit::component::init);
    let (picker, cx) = cx.add_window_view(SeasonPickerState::new);
    cx.update(|window, cx| {
          picker.update(cx, |picker, cx| {
                    let competitions =
                      ["Liga 2025/26", "Liga 2026/27"].map(|name| {
                                                          CompetitionSummary { id:   name.into(),
                                                                               name: name.into(), }
                                                      });
                    picker.set_competitions(competitions.into(),
                                            Some("Liga 2025/26".into()),
                                            window,
                                            cx);
                });
      });
    (picker, cx)
}

#[gpui_kit::test]
fn a_filtered_out_selection_stays_selected(cx: &mut TestAppContext) {
    let (picker, cx) = picker(cx);
    cx.update(|window, cx| {
          picker.update(cx, |picker, cx| {
                    picker.options_expanded = true;
                    picker.set_open(true, window, cx);
                    picker.set_filter(SeasonFilter::CustomRange { from: Some(2027),
                                                                  to:   None, },
                                      window,
                                      cx);
                });
      });
    cx.run_until_parked();

    picker.read_with(cx, |picker, cx| {
              assert_eq!(picker.list.read(cx).delegate().len(), 1);
              assert_eq!(picker.selected_id(), Some("Liga 2025/26"));
          });
}

#[gpui_kit::test]
fn typing_years_sets_and_clearing_resets_the_range(cx: &mut TestAppContext) {
    let (picker, cx) = picker(cx);
    cx.update(|window, cx| {
          picker.update(cx, |picker, cx| {
                    picker.from_year
                          .update(cx, |input, cx| input.set_value("2027", window, cx));
                    picker.apply_custom_range(cx);
                    assert_eq!(picker.filter,
                               SeasonFilter::CustomRange { from: Some(2027),
                                                           to:   None, });
                    picker.set_filter(SeasonFilter::All, window, cx);
                    assert_eq!(picker.from_year.read(cx).value(), "");
                });
      });
}

#[gpui_kit::test]
fn choosing_closes_the_popover_and_emits_the_id(cx: &mut TestAppContext) {
    let (picker, cx) = picker(cx);
    let chosen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = std::rc::Rc::clone(&chosen);
    let _subscription = cx.update(|window, cx| {
                              picker.update(cx, |picker, cx| picker.set_open(true, window, cx));
                              cx.subscribe(&picker, move |_, event: &SeasonSelected, _| {
                                    sink.borrow_mut().push(event.0.clone());
                                })
                          });
    cx.run_until_parked();

    picker.update(cx, |picker, cx| picker.choose("Liga 2026/27".into(), cx));
    cx.run_until_parked();

    assert_eq!(*chosen.borrow(), ["Liga 2026/27"]);
    assert!(!picker.read_with(cx, |picker, _| picker.open));
}

#[gpui_kit::test]
fn keyboard_opens_into_search_and_choosing_returns_to_the_trigger(cx: &mut TestAppContext) {
    let (picker, cx) = picker(cx);
    let is_open = |cx: &mut VisualTestContext| picker.read_with(cx, |picker, _| picker.open);
    cx.run_until_parked();
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();

    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(is_open(cx));
    cx.simulate_input("26/27");
    cx.run_until_parked();
    assert_eq!(picker.read_with(cx, |picker, cx| picker.list.read(cx).delegate().len()),
               1);

    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    assert_eq!(picker.read_with(cx, |picker, _| picker.selected_id.clone())
                     .as_deref(),
               Some("Liga 2026/27"));
    assert!(!is_open(cx));

    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(is_open(cx), "focus did not return to the trigger");
}

#[gpui_kit::test]
fn the_list_follows_the_filter_and_restores_on_clear(cx: &mut TestAppContext) {
    let (picker, cx) = picker(cx);
    let shown = |cx: &mut VisualTestContext| {
        picker.read_with(cx, |picker, cx| picker.list.read(cx).delegate().len())
    };
    assert_eq!(shown(cx), 2);

    for (from, expected) in [(2027, 1), (2090, 0)] {
        cx.update(|window, cx| {
              picker.update(cx, |picker, cx| {
                        picker.set_filter(SeasonFilter::CustomRange { from: Some(from),
                                                                      to:   None, },
                                          window,
                                          cx);
                        picker.set_open(true, window, cx);
                    });
          });
        cx.run_until_parked();
        assert_eq!(shown(cx), expected, "from {from}");
        let painted = if expected == 0 {
            "season-empty"
        }
        else {
            "season-row-0"
        };
        assert!(cx.debug_bounds(painted).is_some(), "{painted}");
    }

    cx.update(|window, cx| {
          picker.update(cx, |picker, cx| {
                    picker.set_filter(SeasonFilter::All, window, cx)
                });
      });
    assert_eq!(shown(cx), 2);
}
