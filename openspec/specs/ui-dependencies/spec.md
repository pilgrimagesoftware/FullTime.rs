# ui-dependencies Specification

## Purpose

Defines where the workspace gets GPUI and its component library.

## Requirements

### Requirement: GPUI comes from crates.io through gpui-kit

The workspace SHALL obtain GPUI, its platform layer, the component library and the default assets from the
crates.io `gpui-kit` crate, and SHALL NOT declare git dependencies on `zed-industries` or `longbridge` repositories.

#### Scenario: Manifest inspection

- **WHEN** the workspace manifests are inspected
- **THEN** `gpui-kit` is the only GPUI dependency and it has a crates.io version requirement
