# Releasing

Releases are driven by [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) on `develop` and [`git-cliff`](https://git-cliff.org).
Tags are `vX.Y.Z`. Nothing is published to crates.io.

Merge every pull request with a **merge commit**; never squash.
`git-cliff` reads each commit's type and breaking-change marker, and squashing loses them.

## 1. Prepare Release

Run **Prepare Release** from the Actions tab on `develop`.
It computes the next version, updates `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md`, and opens a `release/<version>` PR into `master` labeled `release`.

## 2. Tag Release

Review the version and changelog, then merge the PR.
**Tag Release** tags `master` as `v<version>`. Other pushes to `master` are not tagged.

**Hotfixes:** merging a `hotfix/*` PR into `master` doesn't trigger **Tag Release**, which only tags `release/*` merges.
Push the `vX.Y.Z` tag yourself to start **Release**.

## 3. Release and package

The tag starts **Release**, which:

1. Runs the tests.
2. Creates the GitHub Release with the `git-cliff` notes.
3. Merges `master` back into `develop`.
4. Runs `package.yaml`, which attaches the macOS, Linux and Windows installers and registers the release with Sentry.

Windows packaging is allowed to fail.

To re-run a release, dispatch **Release** with the existing `vX.Y.Z` tag. Don't push a new tag.
