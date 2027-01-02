//! Searchable, filterable and sortable competition picker for the league
//! selector bar. The closed state is a compact trigger; search, sort and filter
//! controls live in its popover.

mod list;
mod model;
#[cfg(test)]
mod tests;

use chrono::Local;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::list::{List, ListEvent, ListState};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::{Selectable as _, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, EventEmitter, SharedString, Subscription, Window, div, px,
};
use list::{ROW_HEIGHT, SeasonList};
pub use model::{SeasonFilter, SeasonOption, SeasonSort, filter_and_sort, parse_years};
use rust_i18n::t;

use crate::ui::plugin_manager::CompetitionSummary;

const PANEL_WIDTH: f32 = 340.0;
const LIST_MAX_HEIGHT: f32 = 280.0;

/// The user picked a competition; carries its ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonSelected(pub String);

/// State and view of the competition picker.
pub struct SeasonPickerState {
    items:            Vec<SeasonOption>,
    selected_id:      Option<String>,
    open:             bool,
    options_expanded: bool,
    sort:             SeasonSort,
    filter:           SeasonFilter,
    list:             Entity<ListState<SeasonList>>,
    from_year:        Entity<InputState>,
    to_year:          Entity<InputState>,
    _subscriptions:   Vec<Subscription>,
}

impl EventEmitter<SeasonSelected> for SeasonPickerState {}

impl SeasonPickerState {
    /// An empty, closed picker.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut input = |placeholder: SharedString| {
            cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
        };
        let from_year = input(t!("season_picker.from_year").to_string().into());
        let to_year = input(t!("season_picker.to_year").to_string().into());
        let list = cx.new(|cx| ListState::new(SeasonList::default(), window, cx).searchable(true));

        let mut subscriptions = vec![cx.subscribe(&list, |this, list, event, cx| match event {
                                           ListEvent::Confirm(ix) => {
                                               let id = list.read(cx).delegate().id_at(ix.row);
                                               if let Some(id) = id {
                                                   this.choose(id, cx);
                                               }
                                           }
                                           ListEvent::Cancel => {
                                               this.open = false;
                                               cx.notify();
                                           }
                                           ListEvent::Select(_) => {}
                                       }),
                                     // The count follows the list's own search.
                                     cx.observe(&list, |_, _, cx| cx.notify())];
        for year in [&from_year, &to_year] {
            subscriptions.push(cx.subscribe(year, |this, _input, event, cx| {
                                     if matches!(event, InputEvent::Change) {
                                         this.apply_custom_range(cx);
                                     }
                                 }));
        }

        Self { items: Vec::new(),
               selected_id: None,
               open: false,
               options_expanded: false,
               sort: SeasonSort::default(),
               filter: SeasonFilter::default(),
               list,
               from_year,
               to_year,
               _subscriptions: subscriptions }
    }

    /// Replaces the list, as when the league changes. Search and filter are
    /// reset so they can't hide the new league's competitions.
    pub fn set_competitions(&mut self, competitions: Vec<CompetitionSummary>,
                            selected_id: Option<String>, window: &mut Window,
                            cx: &mut Context<Self>) {
        self.items = competitions.into_iter().map(SeasonOption::from).collect();
        self.selected_id = selected_id;
        self.list
            .update(cx, |list, cx| list.set_query("", window, cx));
        self.set_filter(SeasonFilter::All, window, cx);
    }

    /// Marks `id` as the current competition.
    pub fn set_selected(&mut self, id: String, cx: &mut Context<Self>) {
        self.selected_id = Some(id);
        self.sync_list(cx);
    }

    /// The current competition's ID.
    pub fn selected_id(&self) -> Option<&str> {
        self.selected_id.as_deref()
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open = open;
        if open {
            let list = self.list.clone();
            // Deferred so it wins over the popover focusing its own surface.
            window.defer(cx, move |window, cx| {
                      list.update(cx, |list, cx| list.focus(window, cx));
                  });
        }
        cx.notify();
    }

    /// Picks `id` and closes the popover, which hands focus back to where it
    /// was before opening.
    fn choose(&mut self, id: String, cx: &mut Context<Self>) {
        self.selected_id = Some(id.clone());
        self.open = false;
        cx.emit(SeasonSelected(id));
        self.sync_list(cx);
    }

    /// Sets a preset filter, emptying the custom range inputs.
    fn set_filter(&mut self, filter: SeasonFilter, window: &mut Window, cx: &mut Context<Self>) {
        self.filter = filter;
        for year in [&self.from_year, &self.to_year] {
            year.update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.sync_list(cx);
    }

    fn apply_custom_range(&mut self, cx: &mut Context<Self>) {
        // Only complete years count, so typing "20" doesn't empty the list.
        let year = |input: &Entity<InputState>| {
            let value = input.read(cx).value();
            value.trim()
                 .parse::<i32>()
                 .ok()
                 .filter(|_| value.trim().len() == 4)
        };
        let (from, to) = (year(&self.from_year), year(&self.to_year));
        self.filter = if from.is_none() && to.is_none() {
            SeasonFilter::All
        }
        else {
            SeasonFilter::CustomRange { from, to }
        };
        self.sync_list(cx);
    }

    /// Hands the items, filter, sort and selection to the list.
    fn sync_list(&mut self, cx: &mut Context<Self>) {
        self.list.update(cx, |list, cx| {
                     list.delegate_mut().set_source(self.items.clone(),
                                                    self.selected_id.clone(),
                                                    self.filter,
                                                    self.sort,
                                                    Local::now().date_naive());
                     cx.notify();
                 });
        cx.notify();
    }

    fn selected_label(&self) -> SharedString {
        self.items
            .iter()
            .find(|item| Some(item.id.as_str()) == self.selected_id())
            .map_or_else(|| t!("league_selector.select_competition").to_string().into(),
                         |item| item.label.clone())
    }

    fn render_sort(&self, cx: &mut Context<Self>) -> AnyElement {
        let choices = [("season-sort-newest", "season_picker.sort_newest", SeasonSort::YearDesc),
                       ("season-sort-oldest", "season_picker.sort_oldest", SeasonSort::YearAsc),
                       ("season-sort-name", "season_picker.sort_name", SeasonSort::NameAsc)];
        let buttons = choices.map(|(id, key, sort)| {
                                 Button::new(id).outline()
                                                .small()
                                                .label(t!(key).to_string())
                                                .selected(self.sort == sort)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                                this.sort = sort;
                                                                this.sync_list(cx);
                                                            }))
                             });
        labeled_row(t!("season_picker.sort").to_string(), buttons)
    }

    fn render_filters(&self, cx: &mut Context<Self>) -> AnyElement {
        let choices =
            [("season-filter-all", "season_picker.filter_all", SeasonFilter::All),
             ("season-filter-decade", "season_picker.filter_decade", SeasonFilter::CurrentDecade),
             ("season-filter-last5", "season_picker.filter_last5", SeasonFilter::Last5Seasons)];
        let buttons = choices.map(|(id, key, filter)| {
                                 Button::new(id).outline()
                                                .small()
                                                .label(t!(key).to_string())
                                                .selected(self.filter == filter)
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                                this.set_filter(filter, window, cx);
                                                            }))
                             });
        let clear =
            Button::new("season-filter-clear").ghost()
                                              .small()
                                              .label(t!("season_picker.clear").to_string())
                                              .on_click(cx.listener(|this, _, window, cx| {
                                                              this.set_filter(SeasonFilter::All,
                                                                              window,
                                                                              cx);
                                                          }));
        div().flex()
             .flex_col()
             .gap(px(6.0))
             .child(labeled_row(t!("season_picker.filter").to_string(), buttons))
             .child(div().flex()
                         .items_center()
                         .gap(px(6.0))
                         .child(Input::new(&self.from_year).small())
                         .child(Input::new(&self.to_year).small())
                         .child(clear))
             .into_any_element()
    }

    fn render_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let shown = self.list.read(cx).delegate().len();
        let count = t!("season_picker.count",
                       shown = shown,
                       total = self.items.len()).to_string();
        // The list is virtualized, so it needs a definite height: the search
        // field plus the rows, or room for the empty state.
        let height = (ROW_HEIGHT * shown.max(2) as f32).min(LIST_MAX_HEIGHT) + ROW_HEIGHT + 8.0;
        let toggle = Button::new("season-options").ghost()
                                                  .small()
                                                  .label(t!("season_picker.options").to_string())
                                                  .dropdown_caret(true)
                                                  .selected(self.options_expanded)
                                                  .on_click(cx.listener(|this, _, _, cx| {
                                                                  this.options_expanded =
                                                                      !this.options_expanded;
                                                                  cx.notify();
                                                              }));
        div().flex()
             .flex_col()
             .gap(px(8.0))
             .w(px(PANEL_WIDTH))
             .child(toggle)
             .when(self.options_expanded, |this| {
                 this.child(self.render_sort(cx))
                     .child(self.render_filters(cx))
             })
             .child(div().text_size(px(11.0)).child(count))
             .child(div().h(px(height))
                         .child(List::new(&self.list).search_placeholder(
                             t!("league_selector.search").to_string())))
             .into_any_element()
    }
}

/// A caption followed by a wrapping row of buttons.
fn labeled_row(caption: String, buttons: impl IntoIterator<Item = Button>) -> AnyElement {
    div().flex()
         .flex_wrap()
         .items_center()
         .gap(px(6.0))
         .child(div().w(px(44.0)).text_size(px(11.0)).child(caption))
         .children(buttons)
         .into_any_element()
}

impl Render for SeasonPickerState {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let on_open_change = entity.clone();
        let trigger = Button::new("season-picker-trigger").outline()
                                                          .w_full()
                                                          .label(self.selected_label())
                                                          .dropdown_caret(true);
        Popover::new("season-picker").open(self.open)
                                     .on_open_change(move |open, window, cx| {
                                         on_open_change.update(cx, |this, cx| {
                                                           this.set_open(*open, window, cx);
                                                       });
                                     })
                                     .trigger(trigger)
                                     .content(move |_, _, cx| {
                                         entity.update(cx, |this, cx| this.render_panel(cx))
                                     })
    }
}
