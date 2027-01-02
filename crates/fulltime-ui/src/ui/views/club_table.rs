//! The club tables (Standings and last-five Form), both drawn by
//! `gpui_kit::component::table::DataTable` over one [`ClubTableDelegate`].
//!
//! `RootView` owns each `TableState` and replaces its rows only when the
//! competition data changes, so user sorting and column widths survive
//! re-renders and refreshes.

use std::cmp::Ordering;

use gpui_kit::component::table::{
    Column, ColumnSort, DataTable, TableDelegate, TableEvent, TableState,
};
use gpui_kit::component::{Sizable as _, Size};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Div, Entity, KeyDownEvent, Pixels, SharedString, Stateful, TextRun, WeakEntity,
    Window, div, font, px,
};
use rust_i18n::t;

use crate::data::theme::{FullTimeTheme, zone_colors};
use crate::ui::plugin_manager::{FixtureSnapshot, StandingsRowSnapshot};
use crate::ui::views::competition_data::team_recent_form;
use crate::ui::views::competition_stats::FormTableRow;
use crate::ui::views::components::fixture::team_avatar;
use crate::ui::views::components::form_dots::{FormResult, render_form_dots};
use crate::ui::views::root_view::RootView;

const AVATAR_SIZE: f32 = 20.0;
const CELL_GAP: f32 = 6.0;
const CELL_TEXT_SIZE: f32 = 13.0;
/// Five 8px form dots with 4px gaps.
const FORM_DOTS_WIDTH: f32 = 56.0;
/// Room a header needs beside its label for the sort control.
const SORT_CONTROL_WIDTH: f32 = 24.0;

pub type ClubTableState = TableState<ClubTableDelegate>;

/// A column of a club table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClubColumn {
    Position,
    Club,
    Played,
    Won,
    Drawn,
    Lost,
    GoalsFor,
    GoalsAgainst,
    GoalDifference,
    Points,
    Form,
}

const STANDINGS_COLUMNS: &[ClubColumn] = &[ClubColumn::Position,
                                           ClubColumn::Club,
                                           ClubColumn::Played,
                                           ClubColumn::Won,
                                           ClubColumn::Drawn,
                                           ClubColumn::Lost,
                                           ClubColumn::GoalsFor,
                                           ClubColumn::GoalsAgainst,
                                           ClubColumn::GoalDifference,
                                           ClubColumn::Points,
                                           ClubColumn::Form];

const FORM_COLUMNS: &[ClubColumn] = &[ClubColumn::Position,
                                      ClubColumn::Club,
                                      ClubColumn::Form,
                                      ClubColumn::GoalDifference,
                                      ClubColumn::Points];

impl ClubColumn {
    fn key(self) -> &'static str {
        match self {
            Self::Position => "position",
            Self::Club => "club",
            Self::Played => "played",
            Self::Won => "won",
            Self::Drawn => "drawn",
            Self::Lost => "lost",
            Self::GoalsFor => "goals_for",
            Self::GoalsAgainst => "goals_against",
            Self::GoalDifference => "goal_difference",
            Self::Points => "points",
            Self::Form => "form",
        }
    }

    fn label(self) -> SharedString {
        t!(format!("table.{}", self.key())).to_string().into()
    }

    fn width(self) -> Pixels {
        px(match self {
            Self::Club => 160.0,
            Self::Form => 84.0,
            Self::Position | Self::Points => 60.0,
            _ => 56.0,
        })
    }
}

/// One club's row, from a plugin or from the placeholder table.
#[derive(Debug, Clone)]
pub struct ClubRow {
    /// `None` for placeholder rows, which can't be opened.
    pub team_id:       Option<String>,
    /// Rank in the default order.
    pub position:      u16,
    pub club:          String,
    pub badge:         String,
    pub played:        u16,
    pub won:           u16,
    pub drawn:         u16,
    pub lost:          u16,
    pub goals_for:     u16,
    pub goals_against: u16,
    pub points:        u16,
    pub form:          Vec<FormResult>,
}

impl ClubRow {
    pub fn standing(row: &StandingsRowSnapshot, matches: &[FixtureSnapshot]) -> Self {
        Self { team_id:       Some(row.team_id.clone()),
               position:      row.rank,
               club:          row.team_name.clone(),
               badge:         row.team_short_name.clone(),
               played:        row.played,
               won:           row.won,
               drawn:         row.drawn,
               lost:          row.lost,
               goals_for:     row.goals_for,
               goals_against: row.goals_against,
               points:        row.points,
               form:          team_recent_form(matches, &row.team_id), }
    }

    /// `position` is the 1-based place in the form table.
    pub fn form(position: u16, row: &FormTableRow) -> Self {
        Self { team_id: Some(row.team_id.clone()),
               position,
               club: row.team_name.clone(),
               badge: row.team_short_name.clone(),
               played: 0,
               won: 0,
               drawn: 0,
               lost: 0,
               goals_for: row.goals_for,
               goals_against: row.goals_against,
               points: row.points,
               form: row.form.clone() }
    }

    fn goal_difference(&self) -> i32 {
        i32::from(self.goals_for) - i32::from(self.goals_against)
    }

    /// League points earned by the recent-form run, for sorting that column.
    fn form_points(&self) -> i32 {
        self.form
            .iter()
            .map(|result| match result {
                FormResult::Win => 3,
                FormResult::Draw => 1,
                FormResult::Loss => 0,
            })
            .sum()
    }

    fn number(&self, column: ClubColumn) -> i32 {
        match column {
            ClubColumn::Position | ClubColumn::Club => i32::from(self.position),
            ClubColumn::Played => self.played.into(),
            ClubColumn::Won => self.won.into(),
            ClubColumn::Drawn => self.drawn.into(),
            ClubColumn::Lost => self.lost.into(),
            ClubColumn::GoalsFor => self.goals_for.into(),
            ClubColumn::GoalsAgainst => self.goals_against.into(),
            ClubColumn::GoalDifference => self.goal_difference(),
            ClubColumn::Points => self.points.into(),
            ClubColumn::Form => self.form_points(),
        }
    }

    fn compare(&self, other: &Self, column: ClubColumn) -> Ordering {
        match column {
            ClubColumn::Club => self.club.to_lowercase().cmp(&other.club.to_lowercase()),
            _ => self.number(column).cmp(&other.number(column)),
        }
    }

    fn text(&self, column: ClubColumn) -> String {
        match column {
            ClubColumn::Club => self.club.clone(),
            ClubColumn::GoalDifference => format!("{:+}", self.goal_difference()),
            ClubColumn::Form => self.form
                                    .iter()
                                    .map(|result| match result {
                                        FormResult::Win => "W",
                                        FormResult::Draw => "D",
                                        FormResult::Loss => "L",
                                    })
                                    .collect(),
            _ => self.number(column).to_string(),
        }
    }
}

/// Rows, columns, sort order and user column widths of one club table.
pub struct ClubTableDelegate {
    columns: &'static [ClubColumn],
    rows:    Vec<ClubRow>,
    sort:    (ClubColumn, ColumnSort),
    /// Widths the user chose; empty until a column is resized.
    widths:  Vec<Pixels>,
    /// Tints rows by qualification zone.
    zones:   bool,
    /// Scopes test selectors.
    name:    &'static str,
    view:    WeakEntity<RootView>,
}

impl ClubTableDelegate {
    fn new(name: &'static str, columns: &'static [ClubColumn], zones: bool,
           view: WeakEntity<RootView>)
           -> Self {
        Self { columns,
               rows: Vec::new(),
               sort: (ClubColumn::Position, ColumnSort::Ascending),
               widths: Vec::new(),
               zones,
               name,
               view }
    }

    /// Replaces the rows, keeping the user's sort order. Call
    /// `TableState::refresh` afterwards.
    pub fn set_rows(&mut self, rows: Vec<ClubRow>) {
        self.rows = rows;
        self.apply_sort();
    }

    pub fn rows(&self) -> &[ClubRow] {
        &self.rows
    }

    fn apply_sort(&mut self) {
        let (column, sort) = self.sort;
        self.rows.sort_by(|a, b| {
                     let order = match sort {
                         ColumnSort::Ascending => a.compare(b, column),
                         ColumnSort::Descending => b.compare(a, column),
                         ColumnSort::Default => Ordering::Equal,
                     };
                     order.then(a.position.cmp(&b.position))
                 });
    }

    fn team_id(&self, row_ix: usize) -> Option<String> {
        self.rows.get(row_ix).and_then(|row| row.team_id.clone())
    }
}

impl TableDelegate for ClubTableDelegate {
    fn columns_count(&self, _cx: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _cx: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _cx: &App) -> Column {
        let column = self.columns
                         .get(col_ix)
                         .copied()
                         .unwrap_or(ClubColumn::Club);
        let sort = if self.sort.0 == column {
            self.sort.1
        }
        else {
            ColumnSort::Default
        };
        let width = self.widths
                        .get(col_ix)
                        .copied()
                        .unwrap_or_else(|| column.width());

        Column::new(column.key(), column.label()).width(width)
                                                 .movable(false)
                                                 .sort(sort)
    }

    fn fill_column(&self, col_ix: usize, _cx: &App) -> bool {
        self.widths.is_empty() && self.columns.get(col_ix) == Some(&ClubColumn::Club)
    }

    fn perform_sort(&mut self, col_ix: usize, sort: ColumnSort, _window: &mut Window,
                    cx: &mut Context<ClubTableState>) {
        if let Some(column) = self.columns.get(col_ix) {
            self.sort = (*column, sort);
            self.apply_sort();
            cx.notify();
        }
    }

    fn fit_column(&mut self, col_ix: usize, window: &mut Window,
                  cx: &mut Context<ClubTableState>)
                  -> Option<Pixels> {
        let column = *self.columns.get(col_ix)?;
        let family = cx.global::<FullTimeTheme>().fonts.body_font.clone();
        let text_width = |text: SharedString| {
            let run = TextRun { len:              text.len(),
                                font:             font(family.clone()),
                                color:            gpui_kit::black(),
                                background_color: None,
                                underline:        None,
                                strikethrough:    None, };
            window.text_system()
                  .shape_line(text, px(CELL_TEXT_SIZE), &[run], None)
                  .width
        };
        let header = text_width(column.label()) + px(SORT_CONTROL_WIDTH);
        let content = self.rows
                          .iter()
                          .map(|row| match column {
                              ClubColumn::Form => px(FORM_DOTS_WIDTH),
                              ClubColumn::Club => {
                                  text_width(row.text(column).into()) + px(AVATAR_SIZE + CELL_GAP)
                              }
                              _ => text_width(row.text(column).into()),
                          })
                          .fold(header, Pixels::max);

        Some(content)
    }

    fn render_tr(&mut self, row_ix: usize, _window: &mut Window,
                 cx: &mut Context<ClubTableState>)
                 -> Stateful<Div> {
        let theme = cx.global::<FullTimeTheme>();
        let zones = zone_colors(theme.key);
        let zone =
            self.rows
                .get(row_ix)
                .filter(|_| self.zones)
                .and_then(|row| match row.position {
                    1..=4 => Some(zones.ucl),
                    5 => Some(zones.uel),
                    16..=20 => Some(zones.relegation),
                    _ => None,
                });
        let view = self.view.clone();

        div().id(("row", row_ix))
             .when_some(zone, |this, zone| this.bg(zone))
             .when_some(self.team_id(row_ix), |this, team_id| {
                 this.cursor_pointer().on_click(move |_event, _window, cx| {
                                          // Fails only if the window is
                                          // closing.
                                          let _ = view.update(cx, |view, cx| {
                                                          view.open_team(team_id.clone(), cx)
                                                      });
                                      })
             })
    }

    fn render_td(&mut self, row_ix: usize, col_ix: usize, _window: &mut Window,
                 cx: &mut Context<ClubTableState>)
                 -> impl IntoElement {
        let colors = cx.global::<FullTimeTheme>().colors.clone();
        let (Some(row), Some(column)) = (self.rows.get(row_ix), self.columns.get(col_ix).copied())
        else {
            return div().into_any_element();
        };
        let name = self.name;
        let cell = div().text_size(px(CELL_TEXT_SIZE))
                        .text_color(colors.text_primary);

        match column {
            ClubColumn::Club => cell.flex()
                                    .items_center()
                                    .gap(px(CELL_GAP))
                                    .debug_selector(move || format!("{name}-club-{row_ix}"))
                                    .child(team_avatar(&colors, &row.badge, AVATAR_SIZE))
                                    .child(row.club.clone())
                                    .into_any_element(),
            ClubColumn::Form => cell.child(render_form_dots(&row.form)).into_any_element(),
            _ => cell.child(row.text(column)).into_any_element(),
        }
    }

    fn cell_text(&self, row_ix: usize, col_ix: usize, _cx: &App) -> String {
        match (self.rows.get(row_ix), self.columns.get(col_ix)) {
            (Some(row), Some(column)) => row.text(*column),
            _ => String::new(),
        }
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, cx: &App) -> Option<SharedString> {
        Some(self.cell_text(row_ix, col_ix, cx).into())
    }
}

/// Creates the persisted table state and remembers resized column widths.
fn new_table(delegate: ClubTableDelegate, window: &mut Window, cx: &mut Context<RootView>)
             -> Entity<ClubTableState> {
    let table = cx.new(|cx| {
                      TableState::new(delegate, window, cx).col_movable(false)
                                                           .col_selectable(false)
                  });
    cx.subscribe(&table, |_view, table, event: &TableEvent, cx| {
          if let TableEvent::ColumnWidthsChanged(widths) = event {
              table.update(cx, |table, _| table.delegate_mut().widths = widths.clone());
          }
      })
      .detach();
    table
}

pub fn new_standings_table(window: &mut Window, cx: &mut Context<RootView>)
                           -> Entity<ClubTableState> {
    let view = cx.entity().downgrade();
    new_table(ClubTableDelegate::new("standings", STANDINGS_COLUMNS, true, view),
              window,
              cx)
}

pub fn new_form_table(window: &mut Window, cx: &mut Context<RootView>) -> Entity<ClubTableState> {
    let view = cx.entity().downgrade();
    new_table(ClubTableDelegate::new("form", FORM_COLUMNS, false, view),
              window,
              cx)
}

/// Draws `table` at the full height of its rows. The explicit height matters:
/// the body is virtualized, and inside the page's scroll container an
/// automatic height gives it no viewport, so it paints empty.
///
/// Enter opens the club of the selected row.
pub fn render_club_table(table: &Entity<ClubTableState>, cx: &mut Context<RootView>)
                         -> impl IntoElement + use<> {
    let size = Size::Medium;
    let rows = table.read(cx).delegate().rows().len().max(1);
    // Header row, body rows and the 1px border above and below.
    let height = size.table_row_height() * (rows + 1) as f32 + px(2.0);
    let selected = table.clone();

    div().w_full()
         .h(height)
         .flex_none()
         .on_key_down(cx.listener(move |view, event: &KeyDownEvent, _window, cx| {
                            if event.keystroke.key != "enter" {
                                return;
                            }
                            let table = selected.read(cx);
                            if let Some(team_id) = table.selected_row()
                                                        .and_then(|ix| table.delegate().team_id(ix))
                            {
                                view.open_team(team_id, cx);
                            }
                        }))
         .child(DataTable::new(table).with_size(size))
}
