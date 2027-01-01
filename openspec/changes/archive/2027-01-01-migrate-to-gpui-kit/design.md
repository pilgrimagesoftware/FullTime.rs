## Context

The decision to use upstream `gpui-kit` is recorded in ADR 0002 (root repo).

## Decisions

- **One dependency.** Only `gpui-kit` is listed. A direct `gpui` dependency could drift from the version the kit
  selects.
- **Import as `gpui_kit`, no crate rename.** Aliasing the package back to `gpui` would shrink the diff but hide where
  the API comes from.
- **Default features.** They include `component`, `assets`, `font-kit` and `runtime_shaders`.
- **Upstream backend.** The `gpui-fast` feature stays off.

## Risks

- Theme fields or widget defaults may differ in `gpui-component` 1.2.0, which compiles but looks different.
- `gpui` is still maintained by Zed.
