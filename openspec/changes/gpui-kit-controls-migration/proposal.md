## Why

ADR 0004 requires `gpui-kit` controls. Six screens still hand-roll controls that `gpui-kit` ships.

## What Changes

- History matchday rows become an `Accordion`.
- The fetch error banner becomes an `Alert` with a retry `Button` beside it.
- The theme toggle becomes an icon `Button` with a tooltip and accessibility label.
- Loading bars become `Skeleton`s.
- The season picker list becomes a searchable, virtualized `List` with an `Empty` state.
- Stats cards become `GroupBox`es and its empty states `Empty`.
- Map the component theme's accordion, skeleton, list and group box colors for both palettes.

## Capabilities

### New Capabilities

### Modified Capabilities

- `shared-ui-components`: these controls render through `gpui-kit`.

## Impact

`fulltime-ui` only. No new dependencies.
