# Changelog

## [0.1.0] - 2027-01-01

### Added

- First pass at a better UI
- Scaffold GPUI app based on Libri template
- Implement GPUI UI skeleton from Claude Design mockup
- Add wasmtime component-model runtime behind a feature flag
- Add manifest registry with discovery and enable/disable state
- Vendor the real Bundesliga plugin for bundled discovery
- Add Plugins management screen with real data wiring
- Cut Standings screen over to real Bundesliga data
- Replace static league selector with plugin-driven dropdowns
- Make league/competition selectors searchable comboboxes
- Embed Sora/Manrope fonts instead of relying on system fonts
- Add activity and alerts status bar

### Changed

- Migrate hand-rolled components to gpui-component

### Documentation

- Add change for season picker UX
- Change for response errors UI
- Add spec for stats view
- Rebuild openspec changes for the GPUI rewrite, drop the rest
- Add ui-skeleton openspec change
- Archive ui-skeleton openspec change
- Propose plugin-host-runtime change (#48)

### Fixed

- Add close button and stateful toggle for Plugins screen
- Block redirects to undeclared hosts
- Require https and bound host.fetch
- Bump wasmtime and wasmtime-wasi to 48
- Send no Referer on plugin fetch redirects

