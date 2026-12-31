# Proposal

## Why

`FullTime.rs` (`Apps/rust`) still triggers `semantic-release` automatically on every push to `master` with unprefixed semver tags, no reviewable release PR or `CHANGELOG.md`, and no automatic merge-back to `develop`. This diverges from the `Prepare Release -> Tag Release -> Release` flow used by all FullTime Rust libraries and plugins and makes merging into `master` hazardous.

## What Changes

- Add `.github/workflows/prepare-release.yaml` and `.github/workflows/tag-release.yaml` wrapping `pilgrimagesoftware/github-actions` reusable workflows (pinned to commit SHA `81ec97e9cfea91553587c0fe3839d11b0e00050c`).
- Replace `.github/workflows/release.yaml` so releases trigger only on `v*` tag pushes (or manual `workflow_dispatch` with a `tag` input), call `pilgrimagesoftware/github-actions` `rust-release.yaml` with `publish-to-crates-io: false` and `merge-back-branch: develop`, and then run `./.github/workflows/package.yaml` to build and attach macOS/Linux/Windows installers and register the release with Sentry.
- Update `.github/workflows/package.yaml` so non-prerelease release runs attach artifacts to the existing GitHub Release created by `rust-release.yaml` without overwriting its `git-cliff` release notes, and install the `wasm32-wasip2` target needed by `scripts/vendor-bundesliga-plugin.sh`.
- Switch app release tags to the `v`-prefixed scheme (`v*`, e.g. `v0.1.0`), confirmed safe because no in-app updater exists, no semver tags exist yet (`nightly` is the only tag), `cargo-packager` reads `Cargo.toml` version rather than git tags, and Sentry release IDs use `inputs.tag` consistently across build and registration.
- Add `cliff.toml` (filtering release tags to `v[0-9].*` so `nightly` is ignored), initial `CHANGELOG.md`, and `RELEASING.md` (merge commits only, never squash).
- Remove obsolete `.github/workflows/bump-version.yaml`.
- Ensure the `release` label exists on `pilgrimagesoftware/FullTime.rs`.

## Capabilities

### New Capabilities

- `release-workflow`: Three-stage tag-driven release and cross-platform packaging pipeline for `FullTime.rs` (`Prepare Release -> Tag Release -> Release + Package`) using `v`-prefixed tags without publishing to crates.io.

### Modified Capabilities

None.

## Impact

- `.github/workflows/`: `prepare-release.yaml` (new), `tag-release.yaml` (new), `release.yaml` (replaced), `package.yaml` (updated), `bump-version.yaml` (removed).
- Repo root of `FullTime.rs`: `cliff.toml` (new), `CHANGELOG.md` (new), `RELEASING.md` (new).
- GitHub repo metadata: `release` label on `pilgrimagesoftware/FullTime.rs`.
- `nightly.yaml` rolling prerelease workflow continues working unchanged.
