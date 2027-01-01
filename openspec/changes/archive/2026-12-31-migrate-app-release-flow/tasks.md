# Tasks

## 1. Changelog Configuration and Repo Label

- [x] 1.1 Add `cliff.toml` (`tag_pattern = "v[0-9].*"`, `initial_tag = "v0.1.0"`, org commit parsers) and initial `CHANGELOG.md`; verify valid TOML syntax.
- [x] 1.2 Create the `release` label on `pilgrimagesoftware/FullTime.rs` if missing; verify `gh label list -R pilgrimagesoftware/FullTime.rs` includes `release`.

## 2. Three-Stage Release and Packaging Workflows

- [x] 2.1 Add `.github/workflows/prepare-release.yaml` calling `pilgrimagesoftware/github-actions/.github/workflows/rust-prepare-release.yaml@81ec97e9cfea91553587c0fe3839d11b0e00050c` with `project-number: 9` and `commit-files: "Cargo.toml Cargo.lock CHANGELOG.md"`; verify YAML syntax.
- [x] 2.2 Add `.github/workflows/tag-release.yaml` triggered on `push: branches: [master]` calling `pilgrimagesoftware/github-actions/.github/workflows/rust-tag-release.yaml@81ec97e9cfea91553587c0fe3839d11b0e00050c`; verify YAML syntax.
- [x] 2.3 Replace `.github/workflows/release.yaml` with `push: tags: ["v*"]` and `workflow_dispatch` (`tag` input) calling pinned `rust-release.yaml` (`publish-to-crates-io: false`, `test-args: "--features fulltime-core/sentry"`, `linux-packages`, `merge-back-branch: develop`) followed by `package` (`needs: release`) calling `./.github/workflows/package.yaml`; verify YAML syntax and confirm `push: branches: [master]` and `semantic-release` are removed.
- [x] 2.4 Update `.github/workflows/package.yaml` to set `allowUpdates: true`, `omitBodyDuringUpdate: ${{ inputs.release_notes == '' && !inputs.prerelease }}`, `omitNameDuringUpdate: ${{ !inputs.prerelease }}`, and include `wasm32-wasip2` in `dtolnay/rust-toolchain` targets; verify `nightly.yaml` inputs remain compatible.
- [x] 2.5 Remove obsolete `.github/workflows/bump-version.yaml`; verify no remaining references to `bump-version.yaml` or `semantic-release` in `.github/workflows/`.

## 3. Documentation and Verification

- [x] 3.1 Add `RELEASING.md` documenting the `Prepare Release -> Tag Release -> Release + Package` flow, `v`-prefix tags, no crates.io publish, and merge-commits-only policy (never squash).
- [ ] 3.2 Run `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --features fulltime-core/sentry`, and Python YAML validation across `.github/workflows/*.yaml` to confirm all local gates pass.
  - Clippy and tests pass locally with `gpui_platform/runtime_shaders`; YAML and actionlint pass. `cargo fmt --check` fails on stable and nightly with diffs already on `develop`; no Rust files changed.

## Workflow follow-up

- Archive the change after the PR is reviewed and merged into `develop`.
- Bump submodule pointers (`Apps` -> `FullTime`) after merge.
