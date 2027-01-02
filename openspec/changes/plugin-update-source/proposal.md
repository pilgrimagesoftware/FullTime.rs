## Why

`plugin-host-runtime` was archived with tasks 3.5 and 4.3 open. `fulltime-plugin-api`'s `Manifest` (0.1.1)
has no field for a plugin to declare an update source, so the app can't detect or show available updates.

## What Changes

- Track each plugin's installed version and detect newer versions from its declared update source.
- Show an update-available indicator on the plugin management screen.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `plugin-manifest-registry`: adds version tracking and update detection.
- `plugin-management-ui`: adds the update-available indicator.

## Impact

- Blocked on `fulltime-plugin-api` adding an optional `update_source` field to `Manifest`.
- `fulltime-core` plugin registry and `fulltime-ui` plugin management screen.
