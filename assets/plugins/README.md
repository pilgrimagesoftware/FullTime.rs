# Bundled first-party plugins

Each first-party data-provider plugin ships here as its own subdirectory,
embedded into the `FullTime` binary at compile time (see
`crates/fulltime-core/src/plugin_host/bundled.rs`):

```
assets/plugins/<plugin-id>/manifest.toml
assets/plugins/<plugin-id>/plugin.wasm
```

Nothing here is committed: run `make vendor-plugin` (`scripts/vendor-bundesliga-plugin.sh`)
to build the Bundesliga reference plugin (`plugins/bundesliga`) into this directory.
