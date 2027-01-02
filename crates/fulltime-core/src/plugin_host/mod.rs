//! WASM plugin host runtime.
//!
//! Loads `fulltime-plugin-api`-conformant data-provider plugins into a
//! `wasmtime` Component Model sandbox, with no ambient filesystem or network
//! access — the only capability a plugin has is the `host.fetch` import,
//! scoped to the hostnames its manifest declares. See
//! `openspec/changes/plugin-host-runtime/design.md` for the design decisions
//! behind the instance-per-call model this module uses.
//!
//! `app::plugin_manager` (in `fulltime-core`) wires loading, discovery,
//! enable/disable, and data fetching into the UI.

pub mod auth;
#[cfg(test)]
mod auth_tests;
mod bindings;
mod bundled;
mod dns;
#[cfg(test)]
mod dns_tests;
mod error;
mod host_impl;
pub mod registry;
#[cfg(test)]
mod registry_tests;
#[cfg(test)]
pub(crate) mod test_support;
#[cfg(test)]
mod tests;
pub mod update;
#[cfg(test)]
mod update_tests;
#[cfg(test)]
mod verification_tests;

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use auth::{Auth, CredentialStore, MemoryCredentialStore};
use bindings::Plugin;
pub use bindings::fulltime::plugin_api::errors::ProviderError;
pub use bindings::fulltime::plugin_api::types::{Competition, Fixture, FixtureStatus, Standings};
pub use error::PluginHostError;
use fulltime_plugin_api::{INTERFACE_VERSION, Manifest, SCHEMA_VERSION};
use host_impl::{HostState, authenticated_client, scoped_client};
use tokio::task::AbortHandle;
use tokio::time::MissedTickBehavior;
use wasmtime::component::{Component, HasSelf, Linker};
use wasmtime::{Config, Engine, Store};

use crate::constants::{PLUGIN_CALL_TIMEOUT, PLUGIN_EPOCH_TICK, REQUEST_TIMEOUT};

/// A plugin whose manifest has been validated and whose component bytes have
/// been compiled, ready to instantiate on demand.
struct LoadedPlugin {
    component: Component,
    manifest:  Manifest,
    /// Shared by every call, so connections are pooled per plugin.
    client:    reqwest::Client,
}

/// Loads and invokes data-provider plugins.
///
/// Each data-provider call creates a fresh [`Store`] and instantiates a new
/// component instance (see the design doc's instance-per-call rationale):
/// a trap in one call cannot corrupt state a later call on the same plugin
/// depends on, and cannot affect any other loaded plugin, since every
/// instance is independent.
pub struct PluginHost {
    engine:       Engine,
    linker:       Linker<HostState>,
    runtime:      tokio::runtime::Runtime,
    plugins:      HashMap<String, LoadedPlugin>,
    /// Advances the engine's epoch, which is what interrupts a looping plugin.
    ticker:       AbortHandle,
    call_timeout: Duration,
    /// Where `[auth]` secrets come from. Plugins never see this.
    credentials:  Arc<dyn CredentialStore>,
}

impl Drop for PluginHost {
    fn drop(&mut self) {
        self.ticker.abort();
    }
}

impl PluginHost {
    /// Creates a new, empty plugin host with no credentials configured; see
    /// [`with_credentials`](Self::with_credentials).
    ///
    /// # Errors
    /// Returns an error if the underlying `wasmtime` engine or the async
    /// runtime used to drive plugin calls fails to initialize.
    pub fn new() -> anyhow::Result<Self> {
        let engine = Engine::new(Config::new().epoch_interruption(true))?;

        let mut linker = Linker::<HostState>::new(&engine);
        wasmtime_wasi::p2::add_to_linker_async(&mut linker)?;
        bindings::fulltime::plugin_api::host::add_to_linker::<HostState, HasSelf<HostState>>(
            &mut linker,
            |state| state,
        )?;

        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all()
                                                                 .build()?;
        let ticker = Self::start_ticker(&runtime, engine.clone());

        Ok(Self { engine,
                  linker,
                  runtime,
                  plugins: HashMap::new(),
                  ticker,
                  call_timeout: PLUGIN_CALL_TIMEOUT,
                  credentials: Arc::new(MemoryCredentialStore::default()) })
    }

    /// Sets the store that plugins' `[auth]` credentials are read from.
    #[must_use]
    pub fn with_credentials(mut self, credentials: Arc<dyn CredentialStore>) -> Self {
        self.credentials = credentials;
        self
    }

    /// Runs `task` in the background on the host's runtime. It is cancelled
    /// when the host is dropped.
    pub fn spawn<F>(&self, task: F) -> tokio::task::JoinHandle<F::Output>
        where F: Future + Send + 'static,
              F::Output: Send + 'static {
        self.runtime.spawn(task)
    }

    fn start_ticker(runtime: &tokio::runtime::Runtime, engine: Engine) -> AbortHandle {
        runtime.spawn(async move {
                   let mut interval = tokio::time::interval(PLUGIN_EPOCH_TICK);
                   // Bursting after a system sleep would expire calls early.
                   interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
                   loop {
                       interval.tick().await;
                       engine.increment_epoch();
                   }
               })
               .abort_handle()
    }

    /// Shortens the per-call deadline so tests don't wait for the real one.
    #[cfg(test)]
    fn with_call_timeout(mut self, timeout: Duration) -> Self {
        self.call_timeout = timeout;
        self
    }

    /// Drives one call to completion within the deadline. The epoch trap stops
    /// looping WASM, which never yields; the timeout stops a plugin waiting
    /// inside a host call, where no epoch check runs.
    fn run<T>(&self, plugin_id: &str, call: impl Future<Output = Result<T, PluginHostError>>)
              -> Result<T, PluginHostError> {
        self.runtime
            .block_on(async { tokio::time::timeout(self.call_timeout, call).await })
            .map_err(|elapsed| PluginHostError::Call { plugin_id: plugin_id.to_owned(),
                                                       source:    elapsed.into(), })?
    }

    /// Loads (or reloads) a plugin from its manifest and component files on
    /// disk — the path a user-installed plugin discovered by
    /// [`registry`](super::registry) is loaded through.
    ///
    /// Reloading an already-loaded plugin (same `id`) replaces the compiled
    /// component in place; the next call to that plugin uses the new bytes.
    /// No app restart is required in either case.
    ///
    /// # Errors
    /// Returns [`PluginHostError::ManifestIo`] if the manifest cannot be
    /// read, [`PluginHostError::ComponentIo`] if the component bytes cannot
    /// be read, or any error [`Self::load_from_source`] returns.
    pub fn load(&mut self, manifest_path: &Path, component_path: &Path)
                -> Result<(), PluginHostError> {
        let manifest_source = std::fs::read_to_string(manifest_path).map_err(|source| {
                                  PluginHostError::ManifestIo { location:
                                                                    manifest_path.display()
                                                                                 .to_string(),
                                                                source }
                              })?;
        let component_bytes = std::fs::read(component_path).map_err(|source| {
                                                               PluginHostError::ComponentIo {
                                              location: component_path.display().to_string(),
                                              source,
                                          }
                                                           })?;

        self.load_from_source(&manifest_path.display().to_string(),
                              &manifest_source,
                              component_bytes)
    }

    /// Loads (or reloads) a plugin from an already-read manifest source and
    /// component bytes — the path a bundled plugin discovered by
    /// [`registry`](super::registry), embedded into the binary rather than
    /// present as a real file, is loaded through.
    ///
    /// `location` is a human-readable identifier used only in error
    /// messages (a filesystem path for [`Self::load`], or a descriptive
    /// label like `"bundled:<id>"` for an embedded plugin).
    ///
    /// # Errors
    /// Returns [`PluginHostError::InvalidManifest`] if the manifest doesn't
    /// parse, [`PluginHostError::IncompatibleVersion`] if the plugin targets
    /// a schema/interface version this host does not support, or
    /// [`PluginHostError::Compile`] if the component bytes don't compile as
    /// a valid component, or [`PluginHostError::HttpClient`] if the plugin's
    /// HTTP client cannot be built.
    pub fn load_from_source(&mut self, location: &str, manifest_source: &str,
                            component_bytes: Vec<u8>)
                            -> Result<(), PluginHostError> {
        let manifest = Manifest::parse(manifest_source).map_err(|source| {
                                                           PluginHostError::InvalidManifest {
                                                 location: location.to_owned(),
                                                 source,
                                             }
                                                       })?;

        if !SCHEMA_VERSION.accepts(manifest.schema_version)
           || !INTERFACE_VERSION.accepts(manifest.interface_version)
        {
            return Err(PluginHostError::IncompatibleVersion { plugin_id:        manifest.id,
                                                              plugin_schema:
                                                                  manifest.schema_version,
                                                              plugin_interface:
                                                                  manifest.interface_version,
                                                              host_schema:      SCHEMA_VERSION,
                                                              host_interface:   INTERFACE_VERSION, });
        }

        let component = Component::new(&self.engine, component_bytes).map_err(|source| {
                                                                         PluginHostError::Compile {
                plugin_id: manifest.id.clone(),
                source: source.into(),
            }
                                                                     })?;

        let client = match manifest.auth {
                         Some(_) => authenticated_client(REQUEST_TIMEOUT),
                         None => scoped_client(manifest.network_hosts.clone(), REQUEST_TIMEOUT),
                     }.map_err(|source| PluginHostError::HttpClient { plugin_id:
                                                                          manifest.id.clone(),
                                                                      source })?;

        self.plugins.insert(manifest.id.clone(),
                            LoadedPlugin { component,
                                           manifest,
                                           client });
        Ok(())
    }

    /// Unloads a plugin, dropping its compiled component. A later call for
    /// this `id` fails with [`PluginHostError::NotLoaded`] until it is
    /// [`load`](Self::load)ed again.
    ///
    /// # Errors
    /// Returns [`PluginHostError::NotLoaded`] if no plugin with this `id` is
    /// loaded.
    pub fn unload(&mut self, plugin_id: &str) -> Result<(), PluginHostError> {
        self.plugins.remove(plugin_id).map(|_| ()).ok_or_else(|| {
                                                      PluginHostError::NotLoaded {
                plugin_id: plugin_id.to_owned(),
            }
                                                  })
    }

    /// Returns whether a plugin with this `id` is currently loaded.
    #[must_use]
    pub fn is_loaded(&self, plugin_id: &str) -> bool {
        self.plugins.contains_key(plugin_id)
    }

    /// Lists the competitions a plugin can supply data for.
    ///
    /// # Errors
    /// Returns [`PluginHostError::NotLoaded`] if the plugin isn't loaded,
    /// [`PluginHostError::Call`] if instantiation or the call itself fails
    /// (including a caught plugin trap), or [`PluginHostError::ProviderError`]
    /// if the plugin's call completed but reported a structured failure.
    pub fn list_competitions(&mut self, plugin_id: &str)
                             -> Result<Vec<Competition>, PluginHostError> {
        let (mut store, component, linker) = self.prepare(plugin_id)?;
        self.run(plugin_id, async move {
                let instance = Self::instantiate(plugin_id, &mut store, &component, &linker).await?;
                let result = instance.fulltime_plugin_api_data_provider()
                                     .call_list_competitions(&mut store)
                                     .await;
                Self::fold(plugin_id, result)
            })
    }

    /// Fetches upcoming and in-progress fixtures for a competition.
    ///
    /// # Errors
    /// See [`Self::list_competitions`].
    pub fn fetch_fixtures(&mut self, plugin_id: &str, competition_id: &str)
                          -> Result<Vec<Fixture>, PluginHostError> {
        let (mut store, component, linker) = self.prepare(plugin_id)?;
        let competition_id = competition_id.to_owned();
        self.run(plugin_id, async move {
                let instance = Self::instantiate(plugin_id, &mut store, &component, &linker).await?;
                let result = instance.fulltime_plugin_api_data_provider()
                                     .call_fetch_fixtures(&mut store, &competition_id)
                                     .await;
                Self::fold(plugin_id, result)
            })
    }

    /// Fetches completed fixtures (results) for a competition.
    ///
    /// # Errors
    /// See [`Self::list_competitions`].
    pub fn fetch_results(&mut self, plugin_id: &str, competition_id: &str)
                         -> Result<Vec<Fixture>, PluginHostError> {
        let (mut store, component, linker) = self.prepare(plugin_id)?;
        let competition_id = competition_id.to_owned();
        self.run(plugin_id, async move {
                let instance = Self::instantiate(plugin_id, &mut store, &component, &linker).await?;
                let result = instance.fulltime_plugin_api_data_provider()
                                     .call_fetch_results(&mut store, &competition_id)
                                     .await;
                Self::fold(plugin_id, result)
            })
    }

    /// Fetches standings for a competition.
    ///
    /// # Errors
    /// See [`Self::list_competitions`].
    pub fn fetch_standings(&mut self, plugin_id: &str, competition_id: &str)
                           -> Result<Standings, PluginHostError> {
        let (mut store, component, linker) = self.prepare(plugin_id)?;
        let competition_id = competition_id.to_owned();
        self.run(plugin_id, async move {
                let instance = Self::instantiate(plugin_id, &mut store, &component, &linker).await?;
                let result = instance.fulltime_plugin_api_data_provider()
                                     .call_fetch_standings(&mut store, &competition_id)
                                     .await;
                Self::fold(plugin_id, result)
            })
    }

    /// Fetches metadata for a single competition.
    ///
    /// # Errors
    /// See [`Self::list_competitions`].
    #[allow(dead_code,
            reason = "part of the data-provider interface; no screen calls it yet")]
    pub fn fetch_metadata(&mut self, plugin_id: &str, competition_id: &str)
                          -> Result<Competition, PluginHostError> {
        let (mut store, component, linker) = self.prepare(plugin_id)?;
        let competition_id = competition_id.to_owned();
        self.run(plugin_id, async move {
                let instance = Self::instantiate(plugin_id, &mut store, &component, &linker).await?;
                let result = instance.fulltime_plugin_api_data_provider()
                                     .call_fetch_metadata(&mut store, &competition_id)
                                     .await;
                Self::fold(plugin_id, result)
            })
    }

    /// Looks up `plugin_id` and builds the fresh, independent [`Store`] and
    /// cloned [`Component`]/[`Linker`] handles the instance-per-call model
    /// needs for one call (see the module doc's fault-isolation rationale).
    ///
    /// [`Component`] and [`Linker`] are cheap to clone (both are `Arc`-backed
    /// handles into data owned by [`Engine`]); the [`Store`] is the only part
    /// actually created fresh per call.
    fn prepare(&self, plugin_id: &str)
               -> Result<(Store<HostState>, Component, Linker<HostState>), PluginHostError> {
        let plugin = self.plugins
                         .get(plugin_id)
                         .ok_or_else(|| PluginHostError::NotLoaded { plugin_id:
                                                                         plugin_id.to_owned(), })?;

        // Resolved per call, so a newly configured key needs no reload.
        let auth = Auth::resolve(plugin.manifest.auth.as_ref(),
                                 plugin_id,
                                 self.credentials.as_ref());
        let host_state = HostState::new(plugin.manifest.network_hosts.clone(),
                                        plugin.client.clone()).with_auth(auth);
        let mut store = Store::new(&self.engine, host_state);
        store.limiter(|state| &mut state.limits);
        store.set_epoch_deadline(epoch_ticks(self.call_timeout));
        store.epoch_deadline_trap();
        Ok((store, plugin.component.clone(), self.linker.clone()))
    }

    /// Instantiates a freshly-prepared component. The caller reaches its
    /// `data-provider` export via `.fulltime_plugin_api_data_provider()` on
    /// the returned instance, which borrows from it — so the instance must
    /// stay alive for as long as that accessor's result is in use.
    async fn instantiate(plugin_id: &str, store: &mut Store<HostState>, component: &Component,
                         linker: &Linker<HostState>)
                         -> Result<Plugin, PluginHostError> {
        Plugin::instantiate_async(store, component, linker).await
                                                           .map_err(|source| {
                                                               PluginHostError::Call {
                plugin_id: plugin_id.to_owned(),
                source: source.into(),
            }
                                                           })
    }

    /// Folds a raw call result — an outer [`wasmtime::Result`] (instantiation
    /// or a caught trap) around an inner `result<T, provider-error>` (the
    /// plugin's own reported outcome) — into [`PluginHostError`] uniformly.
    fn fold<T>(plugin_id: &str, result: wasmtime::Result<Result<T, ProviderError>>)
               -> Result<T, PluginHostError> {
        match result {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(provider_error)) => {
                Err(PluginHostError::ProviderError { plugin_id: plugin_id.to_owned(),
                                                     source:    provider_error, })
            }
            Err(source) => Err(PluginHostError::Call { plugin_id: plugin_id.to_owned(),
                                                       source:    source.into(), }),
        }
    }
}

/// Epoch ticks covering `timeout`, rounded up.
fn epoch_ticks(timeout: Duration) -> u64 {
    let ticks = timeout.as_millis().div_ceil(PLUGIN_EPOCH_TICK.as_millis());
    u64::try_from(ticks).unwrap_or(u64::MAX)
}
