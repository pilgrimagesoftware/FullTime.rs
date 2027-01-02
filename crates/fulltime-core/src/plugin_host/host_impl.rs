//! Implementation of the `host` interface's `fetch` import: the only network
//! access a plugin has, scoped to the hostnames declared in its manifest.
//!
//! A `wasm32-wasip2` component always imports the standard WASI Preview 2
//! interfaces (`wasi:io/poll`, `wasi:clocks/*`, `wasi:filesystem/*`, ...) as
//! part of the Rust runtime's own startup, whether or not the plugin's code
//! actually calls into them. [`HostState`] wires up `wasmtime-wasi`'s
//! standard implementations of those (see
//! [`PluginHost::new`](super::PluginHost::new)) so instantiation succeeds, but
//! with a [`wasmtime_wasi::WasiCtx`] built from
//! [`wasmtime_wasi::WasiCtxBuilder::new`]'s defaults — no preopened
//! directories, no inherited stdio/env/args/network — so none of it grants a
//! plugin any real capability. `host.fetch` is the only capability a plugin
//! actually has.

use std::error::Error;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use reqwest::Url;
use reqwest::dns::Resolve;
use reqwest::redirect::Policy;
use wasmtime::component::ResourceTable;
use wasmtime::{StoreLimits, StoreLimitsBuilder};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

use super::auth::Auth;
use super::bindings::fulltime::plugin_api::host::{Host, NetworkFailure};
use super::dns::{PublicDnsResolver, is_public_ip};
use crate::constants::{
    CONNECT_TIMEOUT, MAX_PLUGIN_MEMORY_BYTES, MAX_PLUGIN_RESOURCES, MAX_PLUGIN_TABLE_ELEMENTS,
    MAX_REDIRECTS, MAX_RESPONSE_BYTES,
};

/// Per-instantiation state for a single plugin call: the hosts that plugin's
/// manifest declared, the plugin's shared client, and the (deliberately
/// capability-less) WASI context every `wasm32-wasip2` component needs.
///
/// A fresh [`HostState`] is created for every call (see the instance-per-call
/// design decision in `openspec/changes/plugin-host-runtime/design.md`), so
/// there is no state here that needs to survive across calls.
pub(super) struct HostState {
    allowed_hosts:     Vec<String>,
    client:            reqwest::Client,
    auth:              Auth,
    wasi_ctx:          WasiCtx,
    wasi_table:        ResourceTable,
    /// Memory, table, and instance caps for this call's store.
    pub(super) limits: StoreLimits,
}

impl HostState {
    pub(super) fn new(allowed_hosts: Vec<String>, client: reqwest::Client) -> Self {
        Self { allowed_hosts,
               client,
               auth: Auth::default(),
               wasi_ctx: WasiCtxBuilder::new().build(),
               wasi_table: ResourceTable::new(),
               limits: StoreLimitsBuilder::new().memory_size(MAX_PLUGIN_MEMORY_BYTES)
                                                .table_elements(MAX_PLUGIN_TABLE_ELEMENTS)
                                                .instances(MAX_PLUGIN_RESOURCES)
                                                .memories(MAX_PLUGIN_RESOURCES)
                                                .tables(MAX_PLUGIN_RESOURCES)
                                                .build() }
    }

    /// Sets the credential this call's fetches carry.
    pub(super) fn with_auth(mut self, auth: Auth) -> Self {
        self.auth = auth;
        self
    }

    /// `host.fetch`, with failures not yet scrubbed of the credential.
    async fn get(&mut self, url: &str) -> Result<Vec<u8>, String> {
        let mut parsed = Url::parse(url).map_err(|err| format!("invalid URL {url:?}: {err}"))?;
        check_url(&parsed, &self.allowed_hosts)?;
        let header = self.auth.apply(&mut parsed)?;
        check_url(&parsed, &self.allowed_hosts)?;

        let mut request = self.client.get(parsed);
        if let Some((name, value)) = header {
            request = request.header(name, value);
        }
        let response =
            request.send()
                   .await
                   .map_err(|err| format!("request to {url:?} failed: {}", describe(&err)))?;

        if !response.status().is_success() {
            return Err(format!("request to {url:?} returned non-success status {}",
                               response.status()));
        }

        read_capped(response, MAX_RESPONSE_BYTES).await.map_err(|reason| {
                                       format!("reading response body from {url:?} failed: {reason}")
                                   })
    }
}

/// The client shared by every call to one loaded plugin. It applies
/// [`check_url`] to every redirect hop, not only the URL the plugin asked for.
pub(super) fn scoped_client(allowed_hosts: Vec<String>, request_timeout: Duration)
                            -> reqwest::Result<reqwest::Client> {
    scoped_client_with_resolver(allowed_hosts, request_timeout, PublicDnsResolver::system())
}

/// [`scoped_client`] over a given resolver, whose answers are still filtered.
pub(super) fn scoped_client_with_resolver(allowed_hosts: Vec<String>, request_timeout: Duration,
                                          resolver: Arc<dyn Resolve>)
                                          -> reqwest::Result<reqwest::Client> {
    let policy = Policy::custom(move |attempt| {
        // `previous` starts with the original URL, so it equals the hop number.
        if attempt.previous().len() > MAX_REDIRECTS {
            return attempt.error("too many redirects");
        }
        match check_url(attempt.url(), &allowed_hosts) {
            Ok(()) => attempt.follow(),
            Err(reason) => attempt.error(reason),
        }
    });
    client_builder(request_timeout, resolver).redirect(policy)
                                             .build()
}

/// The client for a plugin that declares `[auth]`: it follows no redirects, so
/// neither a header nor a key in the URL can be forwarded to another hop.
pub(super) fn authenticated_client(request_timeout: Duration) -> reqwest::Result<reqwest::Client> {
    client_builder(request_timeout, PublicDnsResolver::system()).redirect(Policy::none())
                                                                .build()
}

fn client_builder(request_timeout: Duration, resolver: Arc<dyn Resolve>) -> reqwest::ClientBuilder {
    // A proxy would resolve names itself, bypassing the address filter.
    reqwest::Client::builder().no_proxy()
                              .dns_resolver(Arc::new(PublicDnsResolver::new(resolver)))
                              .referer(false)
                              .connect_timeout(CONNECT_TIMEOUT)
                              .timeout(request_timeout)
}

/// Whether a plugin may request `url`: a declared host, over `https`, and not a
/// non-public IP literal (`reqwest` never resolves those).
fn check_url(url: &Url, allowed_hosts: &[String]) -> Result<(), String> {
    let host = url.host_str()
                  .ok_or_else(|| format!("URL {url} has no host"))?;
    if !allowed_hosts.iter().any(|allowed| allowed == host) {
        return Err(format!("host {host:?} is not declared in this plugin's manifest network_hosts"));
    }
    // Test builds serve plain HTTP on loopback; there is no TLS test server.
    let test_loopback = cfg!(test) && url.scheme() == "http" && host == "127.0.0.1";
    if url.scheme() != "https" && !test_loopback {
        return Err(format!("URL {url} is not https"));
    }
    let literal = host.trim_start_matches('[')
                      .trim_end_matches(']')
                      .parse::<IpAddr>();
    if !test_loopback && literal.is_ok_and(|ip| !is_public_ip(ip)) {
        return Err(format!("URL {url} targets a non-public address"));
    }
    Ok(())
}

/// Reads the body, giving up as soon as it passes `limit` bytes.
pub(super) async fn read_capped(mut response: reqwest::Response, limit: usize)
                                -> Result<Vec<u8>, String> {
    let too_large = || format!("response body exceeds {limit} bytes");
    if response.content_length()
               .is_some_and(|length| length > limit as u64)
    {
        return Err(too_large());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|err| describe(&err))? {
        if body.len() + chunk.len() > limit {
            return Err(too_large());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// `reqwest`'s `Display` omits the cause, e.g. why a redirect was refused.
fn describe(error: &dyn Error) -> String {
    std::iter::successors(Some(error), |err| (*err).source()).map(ToString::to_string)
                                                             .collect::<Vec<_>>()
                                                             .join(": ")
}

impl WasiView for HostState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView { ctx:   &mut self.wasi_ctx,
                      table: &mut self.wasi_table, }
    }
}

impl Host for HostState {
    async fn fetch(&mut self, url: String) -> Result<Vec<u8>, NetworkFailure> {
        match self.get(&url).await {
            Ok(body) => Ok(body),
            Err(message) => Err(NetworkFailure { message: self.auth.scrub(&message), }),
        }
    }
}
