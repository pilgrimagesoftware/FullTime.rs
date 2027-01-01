//! Contract drift and end-to-end runtime tests.

use std::path::PathBuf;

/// Asserts the vendored `wit/data-provider.wit` in this crate stays
/// byte-identical to the copy shipped inside the `fulltime-plugin-api`
/// crate this workspace resolved, so the host-side bindings generated
/// here can't silently drift from the contract `fulltime-plugin-api`
/// itself was built against.
#[test]
fn vendored_wit_matches_fulltime_plugin_api() -> Result<(), Box<dyn std::error::Error>> {
    // `fulltime-plugin-api` is an optional dependency gated by the
    // `plugin-host` feature, so it's absent from `cargo metadata`'s
    // resolved package graph unless all features are requested.
    let metadata =
        cargo_metadata::MetadataCommand::new().features(cargo_metadata::CargoOpt::AllFeatures)
                                              .exec()?;

    let package = metadata.packages
                          .iter()
                          .find(|package| package.name.as_str() == "fulltime-plugin-api")
                          .ok_or("fulltime-plugin-api should be a resolved dependency")?;

    let upstream_wit = package.manifest_path
                              .parent()
                              .ok_or("manifest path should have a parent directory")?
                              .join("wit")
                              .join("data-provider.wit");

    let upstream = std::fs::read_to_string(&upstream_wit)?;
    let vendored = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("wit/data-provider.wit"),
    )?;

    assert_eq!(
               upstream, vendored,
               "wit/data-provider.wit has drifted from fulltime-plugin-api {}; \
         re-copy it from that crate's own wit/data-provider.wit",
               package.version
    );
    Ok(())
}

use super::test_support::build_fixture;

/// Loads the fixture plugin and drives every operation through it,
/// covering the whole of task group 2: loading with version validation,
/// the host `fetch` capability's scoping, fault isolation from a
/// deliberately panicking call, and unload/reload without a restart.
#[test]
fn plugin_host_runtime_end_to_end() -> Result<(), Box<dyn std::error::Error>> {
    let (manifest_path, wasm_path) = build_fixture()?;

    let mut host = super::PluginHost::new()?;
    host.load(&manifest_path, &wasm_path)?;
    assert!(host.is_loaded("fixture"));

    let competitions = host.list_competitions("fixture")?;
    assert_eq!(competitions.len(), 1);
    assert_eq!(competitions[0].id, "fixture-competition");

    assert_eq!(host.fetch_fixtures("fixture", "any")?.len(), 1);
    assert_eq!(host.fetch_results("fixture", "any")?.len(), 1);
    assert_eq!(host.fetch_standings("fixture", "any")?.groups.len(), 1);
    assert_eq!(host.fetch_metadata("fixture", "any")?.id,
               "fixture-competition");

    // Fault isolation: a panicking call comes back as an error, not a
    // host crash, and a later call on the same plugin still succeeds.
    let panicked = host.fetch_fixtures("fixture", "panic");
    assert!(matches!(panicked, Err(super::PluginHostError::Call { .. })));
    assert_eq!(host.list_competitions("fixture")?.len(), 1);

    // Network capability scoping: a fetch to a host this plugin's
    // manifest doesn't declare is rejected without making a network call.
    let undeclared_host = host.fetch_metadata("fixture", "undeclared-host");
    assert!(matches!(undeclared_host,
                     Err(super::PluginHostError::ProviderError { .. })));

    // Unload/reload without an app restart.
    host.unload("fixture")?;
    assert!(!host.is_loaded("fixture"));
    assert!(matches!(host.list_competitions("fixture"),
                     Err(super::PluginHostError::NotLoaded { .. })));

    host.load(&manifest_path, &wasm_path)?;
    assert!(host.is_loaded("fixture"));
    assert_eq!(host.list_competitions("fixture")?.len(), 1);

    Ok(())
}
