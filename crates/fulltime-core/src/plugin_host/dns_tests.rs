//! Execution limits and public-address enforcement.

use std::error::Error;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use wasmtime::{Instance, Module};

use super::bindings::fulltime::plugin_api::host::Host;
use super::dns::{PublicDnsResolver, is_public_ip};
use super::host_impl::{HostState, scoped_client_with_resolver};
use super::verification_tests::{
    TestResult, assert_untouched, denial, load_fixture, redirect_to, serve_once, untouched_listener,
};
use super::{PluginHost, PluginHostError};
use crate::constants::{MAX_PLUGIN_RESOURCES, MAX_PLUGIN_TABLE_ELEMENTS};

/// Answers every name with the same fixed addresses.
struct FixedResolver(Vec<IpAddr>);

impl Resolve for FixedResolver {
    fn resolve(&self, _name: Name) -> Resolving {
        let addresses: Vec<_> = self.0.iter().map(|ip| SocketAddr::new(*ip, 0)).collect();
        Box::pin(async move { Ok(Box::new(addresses.into_iter()) as Addrs) })
    }
}

#[test]
fn only_globally_routable_addresses_are_public() -> TestResult {
    let public = ["1.1.1.1",
                  "8.8.8.8",
                  "100.63.255.255",
                  "100.128.0.0",
                  "172.15.0.1",
                  "172.32.0.1",
                  "192.169.0.1",
                  "223.255.255.255",
                  "2606:4700:4700::1111",
                  "2001:4860:4860::8888",
                  "::ffff:8.8.8.8",
                  "64:ff9b::808:808"];
    let private = ["0.0.0.0",
                   "10.0.0.1",
                   "100.64.0.1",
                   "127.0.0.1",
                   "169.254.169.254",
                   "172.16.0.1",
                   "172.31.255.255",
                   "192.0.0.1",
                   "192.0.2.1",
                   "192.88.99.1",
                   "192.168.1.1",
                   "198.18.0.1",
                   "198.51.100.1",
                   "203.0.113.1",
                   "224.0.0.1",
                   "240.0.0.1",
                   "255.255.255.255",
                   "::",
                   "::1",
                   "fc00::1",
                   "fd12::1",
                   "fe80::1",
                   "ff02::1",
                   "2001::1",
                   "2001:2::1",
                   "2001:db8::1",
                   "2002:7f00:1::",
                   "3fff::1",
                   "64:ff9b::7f00:1",
                   "::ffff:127.0.0.1",
                   "::ffff:10.0.0.1"];
    for (addresses, expected) in [(&public[..], true), (&private[..], false)] {
        for address in addresses {
            assert_eq!(is_public_ip(address.parse()?), expected, "{address}");
        }
    }
    Ok(())
}

#[test]
fn non_public_ip_literals_are_rejected() -> TestResult {
    let (listener, port) = untouched_listener()?;
    let mut host = PluginHost::new()?;
    load_fixture(&mut host,
                 "fixture",
                 &["127.0.0.1", "10.0.0.1", "169.254.169.254", "[::1]"])?;

    for url in [format!("https://127.0.0.1:{port}/"),
                "https://10.0.0.1/".to_owned(),
                "https://169.254.169.254/latest/meta-data/".to_owned(),
                format!("https://[::1]:{port}/")]
    {
        let message = denial(&mut host, &format!("fetch:{url}"))?;
        assert!(message.contains("non-public address"), "{url}: {message}");
    }
    assert_untouched(&listener);
    Ok(())
}

#[test]
fn rebound_dns_answers_are_rejected() -> TestResult {
    let (listener, port) = untouched_listener()?;
    let hosts = vec!["rebind.invalid".to_owned()];
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all()
                                                               .build()?;

    for address in ["127.0.0.1", "169.254.169.254"] {
        let resolver = Arc::new(FixedResolver(vec![address.parse()?]));
        let client = scoped_client_with_resolver(hosts.clone(), Duration::from_secs(5), resolver)?;
        let mut state = HostState::new(hosts.clone(), client);

        let outcome = runtime.block_on(state.fetch(format!("https://rebind.invalid:{port}/")));

        let message = outcome.err().ok_or("the rebound fetch succeeded")?.message;
        assert!(message.contains("non-public address"), "{message}");
    }
    assert_untouched(&listener);
    Ok(())
}

#[test]
fn name_resolving_to_loopback_is_rejected() -> TestResult {
    let mut host = PluginHost::new()?;
    load_fixture(&mut host, "fixture", &["localhost"])?;

    let message = denial(&mut host, "fetch:https://localhost/")?;

    assert!(message.contains("non-public address"), "{message}");
    Ok(())
}

#[test]
fn redirect_to_a_non_public_target_is_not_followed() -> TestResult {
    let mut host = PluginHost::new()?;
    load_fixture(&mut host,
                 "fixture",
                 &["127.0.0.1",
                   "10.0.0.1",
                   "169.254.169.254",
                   "[::1]",
                   "localhost"])?;

    for target in ["https://10.0.0.1/",
                   "https://169.254.169.254/latest/meta-data/",
                   "https://[::1]/",
                   "https://localhost/"]
    {
        let (port, server) = serve_once(redirect_to(target))?;

        let message = denial(&mut host, &format!("fetch:http://127.0.0.1:{port}/"))?;

        assert!(message.contains("non-public address"),
                "{target}: {message}");
        server.join().map_err(|_| "server panicked")??;
    }
    Ok(())
}

#[test]
fn mixed_dns_answer_fails_closed() -> TestResult {
    let runtime = tokio::runtime::Builder::new_current_thread().build()?;
    let resolve = |addresses: &[&str]| -> Result<_, Box<dyn Error>> {
        let addresses = addresses.iter()
                                 .map(|address| address.parse())
                                 .collect::<Result<_, _>>()?;
        let resolver = PublicDnsResolver::new(Arc::new(FixedResolver(addresses)));
        Ok(runtime.block_on(resolver.resolve("mixed.invalid".parse()?)))
    };

    assert_eq!(resolve(&["1.1.1.1", "8.8.8.8"])?.map_err(|err| err.to_string())?
                                                .count(),
               2);
    for mixed in [["1.1.1.1", "10.0.0.1"], ["10.0.0.1", "1.1.1.1"]] {
        let message = resolve(&mixed)?.err()
                                      .ok_or("the mixed answer was accepted")?
                                      .to_string();
        assert!(message.contains("non-public address 10.0.0.1"), "{message}");
    }
    Ok(())
}

/// Instantiates `wat` `copies` times in one store built as for a plugin call.
fn instantiate_in_plugin_store(wat: &str, copies: usize) -> TestResult {
    let mut host = PluginHost::new()?;
    load_fixture(&mut host, "fixture", &[])?;
    let (mut store, ..) = host.prepare("fixture")?;
    let module = Module::new(&host.engine, wat)?;
    for _ in 0..copies {
        Instance::new(&mut store, &module, &[])?;
    }
    Ok(())
}

#[test]
fn store_limits_cap_tables_and_instances() -> TestResult {
    let table = |elements: usize| format!("(module (table {elements} funcref))");
    let tables = |count: usize| format!("(module {})", "(table 1 funcref)".repeat(count));

    instantiate_in_plugin_store(&table(MAX_PLUGIN_TABLE_ELEMENTS), 1)?;
    instantiate_in_plugin_store(&tables(MAX_PLUGIN_RESOURCES), 1)?;
    instantiate_in_plugin_store("(module)", MAX_PLUGIN_RESOURCES)?;

    for (wat, copies, expected) in
        [(table(MAX_PLUGIN_TABLE_ELEMENTS + 1), 1, "table minimum size"),
         (tables(MAX_PLUGIN_RESOURCES + 1), 1, "table count"),
         ("(module)".to_owned(), MAX_PLUGIN_RESOURCES + 1, "instance count")]
    {
        let error = instantiate_in_plugin_store(&wat, copies).err()
                                                             .ok_or(expected)?;
        assert!(error.to_string().contains(expected), "{expected}: {error}");
    }
    Ok(())
}

/// Runs a probe that must exceed a limit, then checks the host still works.
/// The duration covers only the probe call, not building or loading the
/// fixture.
fn limit_failure(probe: &str, timeout: Duration) -> Result<(String, Duration), Box<dyn Error>> {
    let mut host = PluginHost::new()?.with_call_timeout(timeout);
    load_fixture(&mut host, "fixture", &[])?;

    let start = Instant::now();
    let outcome = host.fetch_metadata("fixture", probe);
    let elapsed = start.elapsed();
    let message = match outcome {
        Err(PluginHostError::Call { source, .. }) => format!("{source:#}"),
        other => return Err(format!("{probe} was not stopped: {other:?}").into()),
    };

    host.fetch_metadata("fixture", "any")?;
    Ok((message, elapsed))
}

#[test]
fn infinite_loop_is_interrupted() -> TestResult {
    let (message, elapsed) = limit_failure("infinite-loop", Duration::from_millis(500))?;

    assert!(message.contains("interrupt"), "{message}");
    assert!(elapsed < Duration::from_secs(30), "{elapsed:?}");
    Ok(())
}

#[test]
fn plugin_blocked_in_a_host_call_times_out() -> TestResult {
    let (message, _) = limit_failure("sleep-forever", Duration::from_millis(500))?;

    assert!(message.contains("elapsed"), "{message}");
    Ok(())
}

#[test]
fn memory_cap_stops_a_hungry_plugin() -> TestResult {
    let (message, _) = limit_failure("oom-alloc", Duration::from_secs(30))?;

    assert!(message.contains("unreachable"), "{message}");
    Ok(())
}
