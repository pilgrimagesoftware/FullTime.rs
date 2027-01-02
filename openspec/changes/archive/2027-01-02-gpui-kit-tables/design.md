## Context

An earlier `DataTable` standings table painted empty on first launch and was replaced by a CSS grid (commit `5a2477d`).

## Decisions

- **One delegate, two column lists.** The form table's columns are a subset of the standings columns.
- **Explicit table height** (header plus rows). The table body is virtualized and fills its parent; inside the page's
  scroll container an automatic height leaves it no viewport. Removing the height makes the first-paint test fail.
  The page scrolls vertically, the table only horizontally.
- **`RootView` owns both `TableState`s** and reloads rows when competition data changes. The delegate holds the sort
  order and resized widths, because `TableState::refresh` rebuilds columns from it.
- **Navigation on click and Enter, not on `TableEvent::SelectRow`**, which arrow keys also emit.
- **Focus returns to `RootView`** when a focused table leaves the screen, or the refresh shortcut stops working.

## Risks / Trade-offs

- Every row is laid out, so virtualization saves nothing. A league has about 20 rows.
- A data change clears the row selection.
- Sort order and column widths last for the session only.
