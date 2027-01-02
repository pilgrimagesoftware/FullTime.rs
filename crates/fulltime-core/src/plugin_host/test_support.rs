//! Shared test-only helpers for `plugin_host`'s submodule tests.

use std::path::PathBuf;
use std::sync::LazyLock;

type Fixture = Result<(PathBuf, PathBuf), Box<dyn std::error::Error>>;

/// Compiles `fulltime-plugin-fixture` to `wasm32-wasip2` (a real component,
/// not just a core wasm module — see that crate's own doc comment) and
/// returns its manifest and component paths.
///
/// Built once per test process: a second `cargo build` replaces the `.wasm`
/// while a parallel test is reading it.
pub(crate) fn build_fixture() -> Fixture {
    static FIXTURE: LazyLock<Result<(PathBuf, PathBuf), String>> =
        LazyLock::new(|| compile_fixture().map_err(|err| err.to_string()));
    Ok(FIXTURE.clone()?)
}

fn compile_fixture() -> Fixture {
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
                                                                  .canonicalize()?;
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());

    let status = std::process::Command::new(cargo).args(["build",
                                                         "--target",
                                                         "wasm32-wasip2",
                                                         "--package",
                                                         "fulltime-plugin-fixture"])
                                                  .current_dir(&workspace_root)
                                                  .status()?;
    if !status.success() {
        return Err(format!("building fulltime-plugin-fixture failed: {status}").into());
    }

    // Relative values resolve against the directory cargo ran in; an absolute
    // one replaces `workspace_root` in the join.
    let target_dir =
        workspace_root.join(std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| {
                                                                    "target".into()
                                                                }));
    let manifest_path = workspace_root.join("crates/fulltime-plugin-fixture/manifest.toml");
    let wasm_path = target_dir.join("wasm32-wasip2/debug/fulltime_plugin_fixture.wasm");
    Ok((manifest_path, wasm_path))
}
