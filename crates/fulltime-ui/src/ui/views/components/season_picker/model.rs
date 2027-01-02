//! The picker's pure model: year parsing, search, filtering and sorting.

use std::cmp::Ordering;

use chrono::{Datelike as _, NaiveDate};
use gpui_kit::SharedString;

use crate::ui::plugin_manager::CompetitionSummary;

const YEARS: std::ops::RangeInclusive<i32> = 1850..=2199;
/// Longest span read from an abbreviated range; anything wider is taken as a
/// date such as `2026-06`.
const MAX_SHORT_SPAN: i32 = 5;
/// Month in which a new season starts.
const SEASON_START_MONTH: u32 = 7;

/// One competition as the picker lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonOption {
    /// The plugin's competition ID.
    pub id:         String,
    /// The competition's display name.
    pub label:      SharedString,
    /// Years named by the label, ascending; empty if it names none.
    pub sort_years: Vec<i32>,
}

impl From<CompetitionSummary> for SeasonOption {
    fn from(competition: CompetitionSummary) -> Self {
        Self { sort_years: parse_years(&competition.name),
               id:         competition.id,
               label:      competition.name.into(), }
    }
}

/// Order of the visible list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SeasonSort {
    /// Newest season first.
    #[default]
    YearDesc,
    /// Oldest season first.
    YearAsc,
    /// Case-insensitive by label.
    NameAsc,
}

/// Which years the visible list covers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SeasonFilter {
    /// Every competition.
    #[default]
    All,
    /// The calendar decade containing today.
    CurrentDecade,
    /// The running season and the four before it.
    Last5Seasons,
    /// An inclusive range; an absent bound is open.
    CustomRange {
        /// First year shown.
        from: Option<i32>,
        /// Last year shown.
        to:   Option<i32>,
    },
}

impl SeasonFilter {
    fn allows(self, years: &[i32], today: NaiveDate) -> bool {
        let (from, to) = match self {
            Self::All => return true,
            Self::CurrentDecade => {
                let start = today.year() - today.year().rem_euclid(10);
                (Some(start), Some(start + 9))
            }
            Self::Last5Seasons => {
                let end = today.year() + i32::from(today.month() >= SEASON_START_MONTH);
                // A season is counted by the year it ends in.
                return years.last().is_some_and(|last| *last >= end - 4);
            }
            Self::CustomRange { from: None,
                                to: None, } => return true,
            Self::CustomRange { from, to } => (from, to),
        };
        let (Some(first), Some(last)) = (years.first(), years.last())
        else {
            return false;
        };
        from.is_none_or(|from| *last >= from) && to.is_none_or(|to| *first <= to)
    }
}

/// Years named in `label`: four-digit years, plus the second half of ranges
/// written like `2025-26` or `2025/26`.
pub fn parse_years(label: &str) -> Vec<i32> {
    let mut years = Vec::new();
    // The preceding four-digit year and the text between it and this number.
    let mut previous: Option<(i32, usize)> = None;
    let mut rest = 0;
    while let Some(found) = label[rest..].find(|c: char| c.is_ascii_digit()) {
        let start = rest + found;
        let end = label[start..].find(|c: char| !c.is_ascii_digit())
                                .map_or(label.len(), |len| start + len);
        let number = label[start..end].parse::<i32>().ok();
        let mut current = None;
        match (end - start, number) {
            (4, Some(year)) if YEARS.contains(&year) => {
                years.push(year);
                current = Some((year, end));
            }
            (2, Some(short)) => {
                if let Some((first, first_end)) = previous
                   && matches!(label[first_end..start].trim(), "-" | "/" | "–")
                {
                    let mut year = first - first % 100 + short;
                    if year < first {
                        year += 100;
                    }
                    if year - first <= MAX_SHORT_SPAN {
                        years.push(year);
                    }
                }
            }
            _ => {}
        }
        previous = current;
        rest = end;
    }
    years.sort_unstable();
    years.dedup();
    years
}

// ponytail: lowercase code-point order, so umlauts sort after `z`; use ICU
// collation if a plugin's names need locale order.
fn by_label(a: &SeasonOption, b: &SeasonOption) -> Ordering {
    a.label.to_lowercase().cmp(&b.label.to_lowercase())
}

/// Orders by year. Labels without a year follow the dated ones, by label, which
/// keeps the ordering total.
fn by_year(a: &SeasonOption, b: &SeasonOption, newest_first: bool) -> Ordering {
    let key = |option: &SeasonOption| {
        option.sort_years
              .last()
              .copied()
              .zip(option.sort_years.first().copied())
    };
    match (key(a), key(b)) {
        (Some(a_years), Some(b_years)) => {
            let years = a_years.cmp(&b_years);
            let years = if newest_first { years.reverse() } else { years };
            years.then_with(|| by_label(a, b))
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => by_label(a, b),
    }
}

/// The options matching `query` and `filter`, in `sort` order.
pub fn filter_and_sort<'a>(options: &'a [SeasonOption], query: &str, filter: SeasonFilter,
                           sort: SeasonSort, today: NaiveDate)
                           -> Vec<&'a SeasonOption> {
    let query = query.trim().to_lowercase();
    let mut visible: Vec<&SeasonOption> =
        options.iter()
               .filter(|option| option.label.to_lowercase().contains(&query))
               .filter(|option| filter.allows(&option.sort_years, today))
               .collect();
    visible.sort_by(|a, b| match sort {
               SeasonSort::YearDesc => by_year(a, b, true),
               SeasonSort::YearAsc => by_year(a, b, false),
               SeasonSort::NameAsc => by_label(a, b),
           });
    visible
}
