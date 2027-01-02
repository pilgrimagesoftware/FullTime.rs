## Context

`fulltime-plugin-api` 0.4.0 provides `Manifest.update_source`; GitHub is its only variant.

## Decisions

- The installed version is the manifest's `version`. A value that isn't semver is not checked.
- One pass at startup over every discovered plugin, enabled or not, on the plugin host's Tokio
  runtime. Dropping the host cancels it.
- The latest version is GitHub's `releases/latest` tag, with an optional leading `v`.
  A prerelease is offered only to a plugin already on a prerelease.
- Failures are logged and show no indicator. Nothing is retried or cached.

## Non-Goals

- Downloading or installing updates.
- Rechecking while the app runs.
