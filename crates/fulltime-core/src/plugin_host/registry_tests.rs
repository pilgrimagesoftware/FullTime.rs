//! Tests for [`registry`](super::registry).

use std::path::Path;

use super::PluginHost;
use super::registry::{PluginRegistry, PluginSource};
use super::test_support::build_fixture;

/// Copies the built fixture plugin into `<dir>/fixture/` in the layout
/// [`PluginRegistry::discover_user_installed`] expects.
fn install_fixture_into(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let (manifest_path, wasm_path) = build_fixture()?;
    let plugin_dir = dir.join("fixture");
    std::fs::create_dir_all(&plugin_dir)?;
    std::fs::copy(manifest_path, plugin_dir.join("manifest.toml"))?;
    std::fs::copy(wasm_path, plugin_dir.join("plugin.wasm"))?;
    Ok(())
}

/// Discovers and loads the real Bundesliga plugin, vendored into
/// `assets/plugins/bundesliga/` by `scripts/vendor-bundesliga-plugin.sh`
/// (see that script and `plugins/bundesliga`, a git submodule). Only
/// compiles and instantiates the component — it does not call any
/// data-provider operation, since every one of them makes a live
/// request to `api.openligadb.de` (see
/// `discover_and_call_bundled_bundesliga_plugin_live` for that, ignored
/// by default the same way `plugins/bundesliga`'s own live tests are).
///
/// Run `./scripts/vendor-bundesliga-plugin.sh` first if this fails with
/// zero discovered plugins.
#[test]
fn discover_bundled_finds_and_loads_the_real_bundesliga_plugin(
    )
    -> Result<(), Box<dyn std::error::Error>>
{
    let state_dir = tempfile::tempdir()?;
    let mut registry = PluginRegistry::new(state_dir.path().join("state.json"))?;

    registry.discover_bundled();
    assert_eq!(registry.discovered().count(), 1);
    let (id, plugin) = registry.discovered()
                               .next()
                               .ok_or("expected one discovered plugin")?;
    assert_eq!(id, "bundesliga");
    assert_eq!(plugin.source, PluginSource::Bundled);

    let mut host = PluginHost::new()?;
    let failures = registry.load_enabled(&mut host);
    assert!(failures.is_empty(),
            "unexpected load failures: {failures:?}");
    assert!(host.is_loaded("bundesliga"));

    Ok(())
}

/// Calls the real Bundesliga plugin's `list_competitions` through the
/// full discovery -> load -> call path, against the live
/// `api.openligadb.de` API. Ignored by default (live network call, not
/// suitable for routine `cargo test` runs); run explicitly with
/// `cargo test -p fulltime-core -- --ignored`.
#[test]
#[ignore = "makes a live request to api.openligadb.de"]
fn discover_and_call_bundled_bundesliga_plugin_live() -> Result<(), Box<dyn std::error::Error>> {
    let state_dir = tempfile::tempdir()?;
    let mut registry = PluginRegistry::new(state_dir.path().join("state.json"))?;
    registry.discover_bundled();

    let mut host = PluginHost::new()?;
    registry.load_enabled(&mut host);

    let competitions = host.list_competitions("bundesliga")?;
    assert!(!competitions.is_empty());

    Ok(())
}

#[test]
fn discover_user_installed_finds_and_loads_a_copied_fixture(
    )
    -> Result<(), Box<dyn std::error::Error>>
{
    let plugin_dir = tempfile::tempdir()?;
    let state_dir = tempfile::tempdir()?;
    install_fixture_into(plugin_dir.path())?;

    let mut registry = PluginRegistry::new(state_dir.path().join("state.json"))?;
    registry.discover_user_installed(plugin_dir.path());
    assert_eq!(registry.discovered().count(), 1);
    assert!(registry.is_enabled("fixture"));

    let mut host = PluginHost::new()?;
    let failures = registry.load_enabled(&mut host);
    assert!(failures.is_empty(),
            "unexpected load failures: {failures:?}");
    assert!(host.is_loaded("fixture"));
    assert_eq!(host.list_competitions("fixture")?.len(), 1);

    Ok(())
}

#[test]
fn discover_user_installed_treats_a_missing_directory_as_no_plugins(
    )
    -> Result<(), Box<dyn std::error::Error>>
{
    let state_dir = tempfile::tempdir()?;
    let mut registry = PluginRegistry::new(state_dir.path().join("state.json"))?;

    registry.discover_user_installed(&state_dir.path().join("does-not-exist"));

    assert_eq!(registry.discovered().count(), 0);
    Ok(())
}

#[test]
fn enabled_state_persists_across_registry_instances() -> Result<(), Box<dyn std::error::Error>> {
    let state_dir = tempfile::tempdir()?;
    let state_path = state_dir.path().join("state.json");

    let mut registry = PluginRegistry::new(state_path.clone())?;
    assert!(registry.is_enabled("never-toggled"),
            "absent id should default to enabled");
    registry.set_enabled("fixture", false)?;

    let reloaded = PluginRegistry::new(state_path)?;
    assert!(!reloaded.is_enabled("fixture"));
    assert!(reloaded.is_enabled("never-toggled"));

    Ok(())
}

#[test]
fn disable_then_enable_take_effect_without_a_restart() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_dir = tempfile::tempdir()?;
    let state_dir = tempfile::tempdir()?;
    install_fixture_into(plugin_dir.path())?;

    let mut registry = PluginRegistry::new(state_dir.path().join("state.json"))?;
    registry.discover_user_installed(plugin_dir.path());

    let mut host = PluginHost::new()?;
    registry.load_enabled(&mut host);
    assert!(host.is_loaded("fixture"));

    registry.disable(&mut host, "fixture")?;
    assert!(!host.is_loaded("fixture"));
    assert!(!registry.is_enabled("fixture"));

    registry.enable(&mut host, "fixture")?;
    assert!(host.is_loaded("fixture"));
    assert!(registry.is_enabled("fixture"));

    Ok(())
}

#[test]
fn only_plugins_with_a_source_and_semantic_version_are_update_candidates(
    )
    -> Result<(), Box<dyn std::error::Error>>
{
    let plugin_dir = tempfile::tempdir()?;
    let state_dir = tempfile::tempdir()?;
    let cases = [("tracked", "1.2.0", "update_source = \"github:acme/demo\""),
                 ("unversioned", "spring", "update_source = \"github:acme/demo\""),
                 ("sourceless", "1.2.0", "")];
    for (id, version, source) in cases {
        let dir = plugin_dir.path().join(id);
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("manifest.toml"),
                       format!("id = \"{id}\"\nname = \"{id}\"\nversion = \"{version}\"\n\
                                schema_version = \"2.0\"\ninterface_version = \"1.0\"\n\
                                network_hosts = [\"example.com\"]\n{source}\n"))?;
    }

    let mut registry = PluginRegistry::new(state_dir.path().join("state.json"))?;
    registry.discover_user_installed(plugin_dir.path());

    let candidates = registry.update_candidates();
    assert_eq!(registry.discovered().count(), 3);
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].id, "tracked");
    assert_eq!(candidates[0].installed.to_string(), "1.2.0");
    Ok(())
}
