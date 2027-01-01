//! Verification tasks 6.1-6.3 of `openspec/changes/plugin-host-runtime`:
//! fetch latency, sandbox enforcement, and fault isolation.

use std::error::Error;
use std::hint::black_box;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::bindings::fulltime::plugin_api::host::Host;
use super::host_impl::{HostState, scoped_client};
use super::test_support::build_fixture;
use super::{PluginHost, PluginHostError, ProviderError};
use crate::constants::{MAX_REDIRECTS, MAX_RESPONSE_BYTES};

pub(super) type TestResult = Result<(), Box<dyn Error>>;
type Server = JoinHandle<std::io::Result<()>>;

/// Loads the fixture component under `id`, allowed to reach only `hosts`.
pub(super) fn load_fixture(host: &mut PluginHost, id: &str, hosts: &[&str]) -> TestResult {
    let (_, wasm_path) = build_fixture()?;
    let manifest = format!(
                           "id = {id:?}\nname = \"Fixture\"\nversion = \"0.1.0\"\n\
         schema_version = \"1.0\"\ninterface_version = \"2.0\"\nnetwork_hosts = {hosts:?}\n"
    );
    host.load_from_source(id, &manifest, std::fs::read(wasm_path)?)?;
    Ok(())
}

/// Runs a fixture sandbox probe and returns the message it failed with.
pub(super) fn denial(host: &mut PluginHost, probe: &str) -> Result<String, Box<dyn Error>> {
    match host.fetch_metadata("fixture", probe) {
        Err(PluginHostError::ProviderError { source, .. }) => Ok(match source {
            ProviderError::NetworkFailure(failure) => failure.message,
            ProviderError::SchemaMappingFailure(failure) => failure.message,
            ProviderError::RateLimited(_) => "rate limited".to_owned(),
        }),
        other => Err(format!("{probe} was not denied: {other:?}").into()),
    }
}

/// Serves canned HTTP responses, one per connection, on a loopback port.
fn serve(responses: Vec<String>) -> Result<(u16, Server), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = std::thread::spawn(move || {
        for response in responses {
            let (mut stream, _) = listener.accept()?;
            // Closing with unread request bytes resets the connection.
            let mut request = Vec::new();
            let mut chunk = [0; 1024];
            while !request.windows(4).any(|end| end == b"\r\n\r\n") {
                match stream.read(&mut chunk)? {
                    0 => break,
                    read => request.extend_from_slice(&chunk[..read]),
                }
            }
            stream.write_all(response.as_bytes())?;
        }
        Ok(())
    });
    Ok((port, server))
}

fn serve_once(response: String) -> Result<(u16, Server), Box<dyn Error>> {
    serve(vec![response])
}

fn ok_response() -> String {
    "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_owned()
}

fn redirect_to(location: &str) -> String {
    format!("HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\n\
             Connection: close\r\n\r\n")
}

/// Loads the fixture and fetches `url` through it, with `hosts` declared.
fn fixture_fetch(hosts: &[&str], url: &str) -> Result<Result<(), PluginHostError>, Box<dyn Error>> {
    let mut host = PluginHost::new()?;
    load_fixture(&mut host, "fixture", hosts)?;
    Ok(host.fetch_metadata("fixture", &format!("fetch:{url}"))
           .map(drop))
}

/// Like [`fixture_fetch`] for loopback, expecting a failure message.
fn loopback_denial(url: &str) -> Result<String, Box<dyn Error>> {
    let mut host = PluginHost::new()?;
    load_fixture(&mut host, "fixture", &["127.0.0.1", "declared.invalid"])?;
    denial(&mut host, &format!("fetch:{url}"))
}

/// A loopback listener that must never be connected to.
pub(super) fn untouched_listener() -> Result<(TcpListener, u16), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    Ok((listener, port))
}

pub(super) fn assert_untouched(listener: &TcpListener) {
    assert!(matches!(listener.accept(), Err(err) if err.kind() == ErrorKind::WouldBlock),
            "the undeclared host received a connection");
}

#[test]
fn plugin_cannot_read_or_write_host_files() -> TestResult {
    let dir = tempfile::tempdir()?;
    let secret = dir.path().join("secret.txt");
    std::fs::write(&secret, "host secret")?;
    let target = dir.path().join("planted.txt");

    let mut host = PluginHost::new()?;
    load_fixture(&mut host, "fixture", &[])?;

    for probe in [format!("read-file:{}", secret.display()),
                  "read-file:/etc/hosts".to_owned(),
                  format!("write-file:{}", target.display())]
    {
        let message = denial(&mut host, &probe)?;
        // WASI reports ENOENT: with no preopens, even existing host files are
        // invisible.
        assert!(message.contains("os error 44"), "{probe}: {message}");
    }
    assert!(!target.exists());
    Ok(())
}

#[test]
fn plugin_cannot_fetch_an_undeclared_host() -> TestResult {
    let (listener, port) = untouched_listener()?;
    let mut host = PluginHost::new()?;
    load_fixture(&mut host, "fixture", &["declared.invalid"])?;

    let message = denial(&mut host, &format!("fetch:http://127.0.0.1:{port}/"))?;

    assert!(message.contains("not declared"), "{message}");
    assert_untouched(&listener);
    Ok(())
}

#[test]
fn redirect_to_an_undeclared_host_is_not_followed() -> TestResult {
    let (listener, undeclared_port) = untouched_listener()?;
    let (port, server) = serve_once(redirect_to(&format!("http://localhost:{undeclared_port}/")))?;

    let message = loopback_denial(&format!("http://127.0.0.1:{port}/"))?;

    assert!(message.contains("not declared"), "{message}");
    assert_untouched(&listener);
    server.join().map_err(|_| "server panicked")??;
    Ok(())
}

#[test]
fn declared_host_is_reachable() -> TestResult {
    let (port, server) = serve_once(ok_response())?;

    fixture_fetch(&["127.0.0.1"], &format!("http://127.0.0.1:{port}/"))??;

    server.join().map_err(|_| "server panicked")??;
    Ok(())
}

#[test]
fn plaintext_url_is_rejected() -> TestResult {
    let message = loopback_denial("http://declared.invalid/")?;

    assert!(message.contains("is not https"), "{message}");
    Ok(())
}

#[test]
fn redirect_to_plaintext_is_not_followed() -> TestResult {
    let (port, server) = serve_once(redirect_to("http://declared.invalid/"))?;

    let message = loopback_denial(&format!("http://127.0.0.1:{port}/"))?;

    assert!(message.contains("is not https"), "{message}");
    server.join().map_err(|_| "server panicked")??;
    Ok(())
}

#[test]
fn max_redirects_are_followed() -> TestResult {
    let mut responses = vec![redirect_to("/next"); MAX_REDIRECTS];
    responses.push(ok_response());
    let (port, server) = serve(responses)?;

    fixture_fetch(&["127.0.0.1"], &format!("http://127.0.0.1:{port}/"))??;

    server.join().map_err(|_| "server panicked")??;
    Ok(())
}

#[test]
fn one_redirect_too_many_fails() -> TestResult {
    let (port, server) = serve(vec![redirect_to("/next"); MAX_REDIRECTS + 1])?;

    let message = loopback_denial(&format!("http://127.0.0.1:{port}/"))?;

    assert!(message.contains("too many redirects"), "{message}");
    server.join().map_err(|_| "server panicked")??;
    Ok(())
}

#[test]
fn oversized_response_is_rejected() -> TestResult {
    let declared = format!("Content-Length: {}\r\n", MAX_RESPONSE_BYTES + 1);
    // Without a length the cap has to trip while streaming.
    let streamed = "x".repeat(MAX_RESPONSE_BYTES + 1);
    for (header, body) in [(declared.as_str(), ""), ("", streamed.as_str())] {
        // The host hangs up early, so the server's write may fail.
        let (port, _server) =
            serve_once(format!("HTTP/1.1 200 OK\r\n{header}Connection: close\r\n\r\n{body}"))?;

        let message = loopback_denial(&format!("http://127.0.0.1:{port}/"))?;

        assert!(message.contains("exceeds"), "{message}");
    }
    Ok(())
}

#[test]
fn stalled_response_times_out() -> TestResult {
    // Accepted by the kernel backlog, never answered.
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/", listener.local_addr()?);
    let hosts = vec!["127.0.0.1".to_owned()];
    let client = scoped_client(hosts.clone(), Duration::from_millis(200))?;
    let mut state = HostState::new(hosts, client);
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all()
                                                               .build()?;

    let outcome = runtime.block_on(state.fetch(url));

    let message = outcome.err().ok_or("the stalled fetch succeeded")?.message;
    assert!(message.contains("timed out"), "{message}");
    Ok(())
}

#[test]
fn panicking_plugin_leaves_host_and_other_plugins_working() -> TestResult {
    let mut host = PluginHost::new()?;
    load_fixture(&mut host, "fixture", &[])?;
    load_fixture(&mut host, "second", &[])?;

    for _ in 0..3 {
        let panicked = host.fetch_standings("fixture", "panic");
        assert!(matches!(panicked, Err(PluginHostError::Call { ref plugin_id, .. }) if plugin_id == "fixture"));
        assert_eq!(host.fetch_standings("second", "any")?.groups.len(), 1);
        assert_eq!(host.fetch_standings("fixture", "any")?.groups.len(), 1);
    }
    Ok(())
}

fn median_and_p95(iterations: usize, mut call: impl FnMut() -> TestResult)
                  -> Result<(Duration, Duration), Box<dyn Error>> {
    let mut samples = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let start = Instant::now();
        call()?;
        samples.push(start.elapsed());
    }
    samples.sort();
    Ok((samples[iterations / 2], samples[iterations * 95 / 100]))
}

/// Run with `cargo test --release --features fulltime-core/plugin-host \
/// -p fulltime-core fetch_latency -- --ignored --nocapture`.
#[test]
#[ignore = "timing report, run explicitly in release"]
fn fetch_latency_plugin_vs_in_process() -> TestResult {
    const ITERATIONS: usize = 500;
    let mut host = PluginHost::new()?;
    let start = Instant::now();
    load_fixture(&mut host, "fixture", &[])?;
    println!("build + load (once): {:?}", start.elapsed());

    let standings = host.fetch_standings("fixture", "any")?;
    let baseline = median_and_p95(ITERATIONS, || {
        black_box(black_box(&standings).clone());
        Ok(())
    })?;
    let plugin = median_and_p95(ITERATIONS, || {
        black_box(host.fetch_standings("fixture", "any")?);
        Ok(())
    })?;

    println!("in-process: median {:?}, p95 {:?}", baseline.0, baseline.1);
    println!("plugin:     median {:?}, p95 {:?}", plugin.0, plugin.1);
    Ok(())
}
