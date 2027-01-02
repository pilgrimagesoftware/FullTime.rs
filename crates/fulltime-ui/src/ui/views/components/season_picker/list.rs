//! The virtualized, keyboard-navigable competition list inside the picker.

use chrono::{Local, NaiveDate};
use gpui_kit::component::IndexPath;
use gpui_kit::component::empty::{Empty, EmptyDescription};
use gpui_kit::component::list::{ListDelegate, ListItem, ListState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Task, Window, div, px};
use rust_i18n::t;

use super::{SeasonFilter, SeasonOption, SeasonSort, filter_and_sort};

/// Height of one competition row.
pub(super) const ROW_HEIGHT: f32 = 32.0;

/// Rows are `items` narrowed by the search query and filter, in sort order.
pub(super) struct SeasonList {
    items:       Vec<SeasonOption>,
    rows:        Vec<SeasonOption>,
    selected_id: Option<String>,
    query:       String,
    filter:      SeasonFilter,
    sort:        SeasonSort,
    today:       NaiveDate,
    cursor:      Option<IndexPath>,
}

impl Default for SeasonList {
    fn default() -> Self {
        Self { items:       Vec::new(),
               rows:        Vec::new(),
               selected_id: None,
               query:       String::new(),
               filter:      SeasonFilter::default(),
               sort:        SeasonSort::default(),
               today:       Local::now().date_naive(),
               cursor:      None, }
    }
}

impl SeasonList {
    pub(super) fn set_source(&mut self, items: Vec<SeasonOption>, selected_id: Option<String>,
                             filter: SeasonFilter, sort: SeasonSort, today: NaiveDate) {
        self.items = items;
        self.selected_id = selected_id;
        self.filter = filter;
        self.sort = sort;
        self.today = today;
        self.refresh();
    }

    pub(super) fn len(&self) -> usize {
        self.rows.len()
    }

    /// The competition ID shown at `row`.
    pub(super) fn id_at(&self, row: usize) -> Option<String> {
        self.rows.get(row).map(|option| option.id.clone())
    }

    fn refresh(&mut self) {
        self.rows =
            filter_and_sort(&self.items, &self.query, self.filter, self.sort, self.today)
                .into_iter()
                .cloned()
                .collect();
    }
}

impl ListDelegate for SeasonList {
    type Item = ListItem;

    fn perform_search(&mut self, query: &str, _window: &mut Window,
                      cx: &mut Context<ListState<Self>>)
                      -> Task<()> {
        query.clone_into(&mut self.query);
        self.refresh();
        cx.notify();
        Task::ready(())
    }

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.rows.len()
    }

    fn render_item(&mut self, ix: IndexPath, _window: &mut Window,
                   _cx: &mut Context<ListState<Self>>)
                   -> Option<ListItem> {
        let option = self.rows.get(ix.row)?;
        Some(ListItem::new(ix).h(px(ROW_HEIGHT))
                              .confirmed(self.selected_id.as_ref() == Some(&option.id))
                              .accessibility_label(option.label.clone())
                              .child(div().debug_selector({
                                              let row = ix.row;
                                              move || format!("season-row-{row}")
                                          })
                                          .child(option.label.clone())))
    }

    fn render_empty(&mut self, _window: &mut Window, _cx: &mut Context<ListState<Self>>)
                    -> impl IntoElement {
        let text = t!("season_picker.empty").to_string();

        div().debug_selector(|| "season-empty".into())
             .child(Empty::new().p(px(8.0))
                                .child(EmptyDescription::new().child(text)))
    }

    fn set_selected_index(&mut self, ix: Option<IndexPath>, _window: &mut Window,
                          cx: &mut Context<ListState<Self>>) {
        self.cursor = ix;
        cx.notify();
    }
}
