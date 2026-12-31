# Design

## Context

See `proposal.md` for motivation and `specs/release-workflow/spec.md` for requirements. `FullTime.rs` is a virtual Cargo workspace (`crates/fulltime-core`, `crates/fulltime-ui`, `crates/fulltime-plugin-fixture`) whose crates inherit `version.workspace = true` (currently `0.1.0`). No semver tags exist yet — only `nightly`. No in-app updater exists, `cargo-packager` reads `Cargo.toml`'s version directly, and Sentry release IDs flow from `inputs.tag` in `package.yaml`, so adopting `v`-prefixed tags has no compatibility regressions. `dtrpg-app.rs` in the same org already runs this exact pattern with `pilgrimagesoftware/github-actions`.

## Goals / Non-Goals

**Goals:**
- Align `FullTime.rs` with the org's `Prepare Release -> Tag Release -> Release` reusable workflows, pinned by full commit SHA (`81ec97e9cfea91553587c0fe3839d11b0e00050c`).
- Keep `package.yaml` for macOS/Linux/Windows builds and Sentry release registration, chained after `rust-release.yaml` without clobbering `git-cliff` release notes.
- Disable crates.io publishing (`publish-to-crates-io: false`) while keeping `id-token: write` permission required by `rust-release.yaml`.
- Ignore `nightly` in `cliff.toml` and support the initial `v0.1.0` release cleanly.

**Non-Goals:**
- Cutting a release during this change (releases require explicit user approval).
- Migrating `pr.yaml` or `build.yaml` to `rust-ci.yaml` (out of scope for this change).
- Fixing Windows `gpui` compilation issues (`continue-on-error` stays on the Windows matrix leg in `package.yaml`).

## Decisions

1. **Workspace `commit-files` in `prepare-release.yaml`**: Pass `commit-files: "Cargo.toml Cargo.lock CHANGELOG.md"` (with `project-number: 9`, `base-branch: master`, `release-label: release`, and default `PSW_CI_APP_ID`/`PSW_CI_PRIVATE_KEY` org secrets). All workspace members inherit `version.workspace = true`, so `cargo set-version` updates root `Cargo.toml` and `Cargo.lock`.
2. **`push: branches: [master]` trigger in `tag-release.yaml`**: Matches `dtrpg-app.rs` and `rust-tag-release`'s `release-version.sh`, which inspects the pushed commit's associated `release/*` PR (falling back to merge subject) and cleanly skips any non-`release/*` push. Works reliably regardless of merge mechanism.
3. **`test-args: "--features fulltime-core/sentry"` in `release.yaml`**: Matches `build.yaml` and avoids `plugin-host` tests (which invoke `cargo build --target wasm32-wasip2`, a target not installed by `rust-release.yaml`'s bare toolchain). `linux-packages` installs the same 12 GUI/system dev packages as `build.yaml`/`package.yaml`.
4. **Chaining `package.yaml` via `needs: release`**: `rust-release.yaml` runs tests, creates the `vX.Y.Z` GitHub Release with `git-cliff` notes, and merges `master` back into `develop`. Then `package.yaml` builds macOS/Linux/Windows installers and updates that GitHub Release via `ncipollo/release-action@v1` with `allowUpdates: true`, `omitBodyDuringUpdate: ${{ inputs.release_notes == '' && !inputs.prerelease }}`, and `omitNameDuringUpdate: ${{ !inputs.prerelease }}` so the `git-cliff` body and title are preserved while artifacts are attached. Also adds `wasm32-wasip2` to `dtolnay/rust-toolchain`'s `targets` in `package.yaml` so `scripts/vendor-bundesliga-plugin.sh --release` can compile the bundled Bundesliga plugin.
5. **`cliff.toml` tag filtering**: Sets `tag_pattern = "v[0-9].*"` under `[git]` so `nightly` is never picked up as a release tag, and `initial_tag = "v0.1.0"` under `[bump]` for the first tagged release.
6. **Remove `bump-version.yaml`**: Obsoleted by `Prepare Release` + `Tag Release`.

## Risks / Trade-offs

- [`cargo set-version` on virtual workspace] → `cargo-edit` 0.13+ updates `[workspace.package] version` in root `Cargo.toml` and `Cargo.lock`; verify `commit-files` matches modified files on the first Prepare Release dry run.
- [`rust-release` runs before `package`] → If `package.yaml` fails on a platform after `rust-release` creates the GitHub Release, re-running Release via `workflow_dispatch` with `tag: vX.Y.Z` is idempotent (`softprops/action-gh-release` and `ncipollo/release-action` with `allowUpdates: true` + `replacesArtifacts: true` safely re-attach artifacts).
