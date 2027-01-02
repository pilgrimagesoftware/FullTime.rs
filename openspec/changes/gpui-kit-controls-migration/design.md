## Context

ADR 0002 and ADR 0004. The eight domain-specific components stay custom.

## Decisions

- **`Accordion` over `Collapsible`.** It supplies the header trigger, chevron and keyboard focus. `RootView` still owns
  the open set, fed by `on_toggle_click`.
- **The standings link is a link `Button` that stops propagation**, or its click would also toggle the row.
- **`Alert` has no action slot**, so the retry button sits beside it. This composes two controls; nothing custom.
- **The picker uses `List`'s own search field**, which gives up, down and Enter from the search box. The field moves
  below the Options disclosure.
- **The list wrapper has a computed height**, because a virtualized list paints no rows at automatic height.

## Risks / Trade-offs

- A closing matchday collapses without its fixtures animating out, as they are built only while open.
- Stats cards in a row no longer stretch their borders to equal height.
