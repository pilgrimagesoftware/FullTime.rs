//! Verification tasks 6.1-6.3 of `openspec/changes/plugin-host-runtime`:
//! fetch latency, sandbox enforcement, and fault isolation.

use std::error::Error;
use std::hint::black_box;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::test_support::build_fixture;
use super::{PluginHost, PluginHostError, ProviderError};

type TestResult = Result<(), Box<dyn Error>>;
type Server = JoinHandle<std::io::Result<()>>;

/// Loads the fixture component under `id`, allowed to reach only `hosts`.
fn load_fixture(host: &mut PluginHost, id: &str, hosts: &[&str]) -> TestResult {
    let (_, wasm_path) = build_fixture()?;
    let manifest = format!(
                           "id = {id:?}\nname = \"Fixture\"\nversion = \"0.1.0\"\n\
         schema_version = \"1.0\"\ninterface_version = \"2.0\"\nnetwork_hosts = {hosts:?}\n"
    );
    host.load_from_source(id, &manifest, std::fs::read(wasm_path)?)?;
    Ok(())
}

/// Runs a fixture sandbox probe and returns the message it failed with.
fn denial(host: &mut PluginHost, probe: &str) -> Result<String, Box<dyn Error>> {
    match host.fetch_metadata("fixture", probe) {
        Err(PluginHostError::ProviderError { source, .. }) => Ok(match source {
            ProviderError::NetworkFailure(failure) => failure.message,
            ProviderError::SchemaMappingFailure(failure) => failure.message,
            ProviderError::RateLimited(_) => "rate limited".to_owned(),
        }),
        other => Err(format!("{probe} was not denied: {other:?}").into()),
    }
}

/// Serves one canned HTTP response on a loopback port.
fn serve_once(response: String) -> Result<(u16, Server), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = std::thread::spawn(move || {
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
        stream.write_all(response.as_bytes())
    });
    Ok((port, server))
}

/// A loopback listener that must never be connected to.
fn untouched_listener() -> Result<(TcpListener, u16), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    Ok((listener, port))
}

fn assert_untouched(listener: &TcpListener) {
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
    let (port, server) = serve_once(format!(
        "HTTP/1.1 302 Found\r\nLocation: http://localhost:{undeclared_port}/\r\n\
         Content-Length: 0\r\nConnection: close\r\n\r\n"
    ))?;
    let mut host = PluginHost::new()?;
    load_fixture(&mut host, "fixture", &["127.0.0.1"])?;

    // The redirect target never answers, so a followed redirect would hang.
    let waiting = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(5));
        listener.accept().map(drop).map_err(|err| err.kind())
    });
    denial(&mut host, &format!("fetch:http://127.0.0.1:{port}/"))?;

    assert_eq!(waiting.join().map_err(|_| "watcher panicked")?,
               Err(ErrorKind::WouldBlock),
               "the redirect reached an undeclared host");
    server.join().map_err(|_| "server panicked")??;
    Ok(())
}

#[test]
fn declared_host_is_reachable() -> TestResult {
    let (port, server) = serve_once(
        "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_owned(),
    )?;
    let mut host = PluginHost::new()?;
    load_fixture(&mut host, "fixture", &["127.0.0.1"])?;

    host.fetch_metadata("fixture", &format!("fetch:http://127.0.0.1:{port}/"))?;

    server.join().map_err(|_| "server panicked")??;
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
