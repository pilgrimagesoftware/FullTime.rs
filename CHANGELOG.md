# Changelog

## [0.2.0] - 2027-01-02

### Added

- Use Zilla Slab as the body font
- Bound plugin execution and block non-public fetches
- Cut over match, history and team views to plugin data
- Remove the plugin-host feature flag
- Fetch competition data off the UI thread
- Add standings matchday stepper and loading states
- Add manual refresh, live plugin toggle and fetch retry
- Persist theme and league/competition selection
- Add competition stats engine and team season statistics
- Add League Stats screen and drop placeholder nav and scorers

### Changed

- Move registry tests into their own file

### Fixed

- Resolve Cargo 1.100.1 manifest warnings
- Stop status bar clipping and center macOS traffic lights
- Honor CARGO_TARGET_DIR in fixture harness and vendor script
- Keep view state and data across same-competition refresh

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

