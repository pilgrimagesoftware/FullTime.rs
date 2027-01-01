# release-workflow Specification

## Purpose

Defines the three-stage, tag-driven release and cross-platform packaging pipeline for the `FullTime.rs` desktop application, aligning it with the organization's `Prepare Release -> Tag Release -> Release` workflow while publishing desktop installers to GitHub Releases without publishing to crates.io.

## Requirements

### Requirement: Three-stage release workflow
The repository SHALL implement releases through three workflows — Prepare Release (`workflow_dispatch` on `develop`), Tag Release (triggered by a `release/*` merge into `master`), and Release (triggered by pushing a `v*` tag or manual `workflow_dispatch` with an explicit tag) — backed by pinned `pilgrimagesoftware/github-actions` reusable workflows.

#### Scenario: Preparing a release from develop
- **WHEN** a maintainer triggers Prepare Release on `develop`
- **THEN** the workflow computes the next version via `git-cliff`, updates workspace `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md`, and opens or updates a `release/<version>` pull request targeting `master` with the `release` label

#### Scenario: Tagging after merging a release pull request
- **WHEN** a `release/<version>` pull request is merged into `master`
- **THEN** Tag Release creates and pushes an annotated `v<version>` tag on the merged `master` commit

#### Scenario: Publishing desktop packages without crates.io publish
- **WHEN** a `v*` tag is pushed (or Release is manually dispatched for an existing `v*` tag)
- **THEN** Release runs the test suite on Linux, skips publishing to crates.io, creates the GitHub Release with `git-cliff` release notes, merges `master` back into `develop`, and then runs `package.yaml` to build macOS, Linux, and Windows installers, attach them to that GitHub Release without overwriting its release notes, and register the release with Sentry when `SENTRY_AUTH_TOKEN` is configured

### Requirement: v-prefixed release tags
The repository SHALL use `v`-prefixed semantic version tags (`vX.Y.Z`) for releases while isolating the rolling `nightly` prerelease tag from changelog and version calculation.

#### Scenario: Rolling nightly tag is ignored by git-cliff
- **WHEN** `git-cliff` computes the next version or changelog section for a release
- **THEN** `cliff.toml` restricts tag matching to `v[0-9].*` so the `nightly` tag is ignored

#### Scenario: Nightly prerelease workflow remains operational
- **WHEN** Nightly triggers `package.yaml` with `tag: nightly` and `prerelease: true`
- **THEN** `package.yaml` updates the rolling `nightly` prerelease and replaces its artifacts as before

### Requirement: No release on non-release master pushes
Pushing or merging a commit to `master` that did not originate from a `release/*` pull request SHALL NOT create a version tag or publish a GitHub Release.

#### Scenario: Direct or non-release commit reaches master
- **WHEN** a non-`release/*` commit is pushed to `master`
- **THEN** Tag Release detects no `release/*` pull request and exits without tagging, and Release does not run because it triggers only on `v*` tags or manual dispatch
