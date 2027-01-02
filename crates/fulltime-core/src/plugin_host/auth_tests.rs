//! Credential injection, scrubbing, and storage tests.

use std::error::Error;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use fulltime_plugin_api::{AuthKind, AuthSpec};
use reqwest::Url;

use super::PluginHost;
use super::auth::{Auth, DefaultCredentialStore, MemoryCredentialStore, scrub_secret};
use super::bindings::fulltime::plugin_api::host::Host;
use super::host_impl::{HostState, authenticated_client};
use super::test_support::build_fixture;
use super::verification_tests::{
    TestResult, assert_untouched, denial, redirect_to, untouched_listener,
};

const SECRET: &str = "s3cr3t/key+1";
const OK: &str = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";

fn header_spec(required: bool) -> AuthSpec {
    AuthSpec { kind: AuthKind::Header { header: "X-API-Key".to_owned(), },
               required,
               label: None }
}

fn url_spec(default: Option<&str>) -> AuthSpec {
    AuthSpec { kind:     AuthKind::UrlPlaceholder { placeholder: "{key}".to_owned(),
                                                    default:     default.map(str::to_owned), },
               required: true,
               label:    None, }
}

fn auth(spec: &AuthSpec, secret: Option<&str>) -> Auth {
    let store = secret.map_or_else(MemoryCredentialStore::default, |secret| {
                          MemoryCredentialStore::default().with("p", secret)
                      });
    Auth::resolve(Some(spec), "p", &store)
}

/// The request a [`capture`] server received.
type Captured = JoinHandle<std::io::Result<String>>;

/// Answers one request with `response` and returns what was received.
fn capture(response: String) -> Result<(u16, Captured), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept()?;
        let mut request = Vec::new();
        let mut chunk = [0; 1024];
        while !request.windows(4).any(|end| end == b"\r\n\r\n") {
            match stream.read(&mut chunk)? {
                0 => break,
                read => request.extend_from_slice(&chunk[..read]),
            }
        }
        stream.write_all(response.as_bytes())?;
        Ok(String::from_utf8_lossy(&request).into_owned())
    });
    Ok((port, server))
}

fn received(server: Captured) -> Result<String, Box<dyn Error>> {
    Ok(server.join().map_err(|_| "server thread panicked")??)
}

/// Fetches `url` from loopback with `auth`, returning the failure message.
fn fetch(auth: Auth, url: &str) -> Result<Result<(), String>, Box<dyn Error>> {
    let hosts = vec!["127.0.0.1".to_owned()];
    let client = authenticated_client(Duration::from_secs(5))?;
    let mut state = HostState::new(hosts, client).with_auth(auth);
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all()
                                                               .build()?;
    Ok(runtime.block_on(state.fetch(url.to_owned()))
              .map(drop)
              .map_err(|failure| failure.message))
}

#[test]
fn header_credential_reaches_the_server() -> TestResult {
    let (port, server) = capture(OK.to_owned())?;

    fetch(auth(&header_spec(true), Some(SECRET)),
          &format!("http://127.0.0.1:{port}/"))??;

    let request = received(server)?.to_ascii_lowercase();
    assert!(request.contains(&format!("x-api-key: {SECRET}")),
            "{request}");
    Ok(())
}

#[test]
fn authenticated_requests_refuse_redirects() -> TestResult {
    let (listener, other) = untouched_listener()?;
    let (port, server) = capture(redirect_to(&format!("http://127.0.0.1:{other}/")))?;

    let outcome = fetch(auth(&header_spec(true), Some(SECRET)),
                        &format!("http://127.0.0.1:{port}/"))?;

    received(server)?;
    assert!(matches!(outcome, Err(ref message) if message.contains("302")),
            "{outcome:?}");
    assert_untouched(&listener);
    Ok(())
}

#[test]
fn missing_required_credential_sends_nothing() -> TestResult {
    let (listener, port) = untouched_listener()?;

    let outcome = fetch(auth(&header_spec(true), None),
                        &format!("http://127.0.0.1:{port}/"))?;

    assert!(matches!(outcome, Err(ref message) if message.contains("requires a credential")));
    assert_untouched(&listener);
    Ok(())
}

#[test]
fn missing_optional_credential_proceeds_unauthenticated() -> TestResult {
    let (port, server) = capture(OK.to_owned())?;

    fetch(auth(&header_spec(false), None),
          &format!("http://127.0.0.1:{port}/"))??;

    assert!(!received(server)?.to_ascii_lowercase().contains("x-api-key"));
    Ok(())
}

#[test]
fn placeholder_is_substituted_in_path_and_query() -> TestResult {
    for (secret, default, expected) in [(Some(SECRET), Some("123"), "s3cr3t%2Fkey%2B1"),
                                        (None, Some("123"), "123")]
    {
        let (port, server) = capture(OK.to_owned())?;

        fetch(auth(&url_spec(default), secret),
              &format!("http://127.0.0.1:{port}/v1/{{key}}/x?k={{key}}"))??;

        let request = received(server)?;
        let line = format!("GET /v1/{expected}/x?k={expected} ");
        assert!(request.starts_with(&line), "{request}");
    }
    Ok(())
}

#[test]
fn placeholder_never_changes_the_authority() -> TestResult {
    let spec = AuthSpec { kind: AuthKind::UrlPlaceholder { placeholder: "token".to_owned(),
                                                           default:     None, },
                          ..url_spec(None) };
    let mut url = Url::parse("https://token@token.invalid:8443/token?token=1")?;

    auth(&spec, Some("evil.example/@")).apply(&mut url)?;

    assert_eq!(url.as_str(),
               "https://token@token.invalid:8443/evil.example%2F%40?evil.example%2F%40=1");
    Ok(())
}

#[test]
fn secrets_are_scrubbed_from_failures() -> TestResult {
    // Nothing listens once the listener drops; the transport error names the
    // URL.
    let (listener, port) = untouched_listener()?;
    drop(listener);

    let outcome = fetch(auth(&url_spec(None), Some(SECRET)),
                        &format!("http://127.0.0.1:{port}/{{key}}"))?;

    let message = outcome.err().ok_or("the fetch succeeded")?;
    assert!(message.contains("[REDACTED]"), "{message}");
    assert!(!message.contains("s3cr3t"), "{message}");
    Ok(())
}

#[test]
fn scrubbing_keeps_the_secret_case_in_lowercase_escapes() {
    let scrubbed = scrub_secret("MyKey%2f1 MyKey%2F1 MyKey/1", "MyKey/1");

    assert_eq!(scrubbed, "[REDACTED] [REDACTED] [REDACTED]");
    assert_eq!(scrub_secret("/a and a", "/a"), "[REDACTED] and a");
}

fn placeholder_url(placeholder: &str, secret: &str, url: &str)
                   -> Result<Result<String, String>, Box<dyn Error>> {
    let spec = AuthSpec { kind: AuthKind::UrlPlaceholder { placeholder: placeholder.to_owned(),
                                                           default:     None, },
                          ..url_spec(None) };
    let mut url = Url::parse(url)?;
    Ok(auth(&spec, Some(secret)).apply(&mut url)
                                .map(|_| url.to_string()))
}

#[test]
fn inserted_secret_is_not_substituted_again() -> TestResult {
    let url = placeholder_url("token", "my-token-123", "https://a.invalid/token?k=token")?;

    assert_eq!(url.as_deref(),
               Ok("https://a.invalid/my-token-123?k=my-token-123"));
    Ok(())
}

#[test]
fn dot_and_slash_placeholders_never_splice_between_characters() -> TestResult {
    for placeholder in ["/", ".", ".."] {
        let outcome = placeholder_url(placeholder, "KEY", "https://a.invalid/ab/c?q=d")?;

        assert!(outcome.as_ref()
                       .map_or(true, |url| url == "https://a.invalid/ab/c?q=d"),
                "{placeholder}: {outcome:?}");
    }
    Ok(())
}

#[test]
fn a_secret_that_would_be_a_dot_segment_is_refused() -> TestResult {
    let outcome = placeholder_url("KEY", "..", "https://a.invalid/v1/KEY/x")?;

    assert!(outcome.is_err(), "{outcome:?}");
    Ok(())
}

#[test]
fn unsendable_header_credentials_fail_without_echoing_the_secret() -> TestResult {
    for (header, secret) in [("Host", SECRET),
                             ("Cookie", SECRET),
                             ("X-API-Key", "s3cr3t\r\nX: 1")]
    {
        let spec = AuthSpec { kind: AuthKind::Header { header: header.to_owned(), },
                              ..header_spec(true) };
        let mut url = Url::parse("https://a.invalid/")?;

        let outcome = auth(&spec, Some(secret)).apply(&mut url);

        let message = outcome.err().ok_or("the credential was accepted")?;
        assert!(!message.contains("s3cr3t"), "{message}");
    }
    Ok(())
}

#[test]
fn malformed_credentials_file_yields_no_secret() -> TestResult {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("credentials.json");
    std::fs::write(&path, "{\"p\": 5")?;

    assert_eq!(DefaultCredentialStore::new(Some(path)).lookup("p", |_| None),
               None);
    Ok(())
}

#[cfg(unix)]
#[test]
fn credentials_file_must_not_be_a_symlink() -> TestResult {
    let dir = tempfile::tempdir()?;
    let target = dir.path().join("target.json");
    let link = dir.path().join("credentials.json");
    std::fs::write(&target, r#"{"p": "key"}"#)?;
    std::os::unix::fs::symlink(&target, &link)?;

    assert_eq!(DefaultCredentialStore::new(Some(link)).lookup("p", |_| None),
               None);
    Ok(())
}

#[cfg(unix)]
#[test]
fn restricting_the_credentials_file_adds_no_permissions() -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("credentials.json");
    std::fs::write(&path, r#"{"p": "key"}"#)?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o444))?;

    let secret = DefaultCredentialStore::new(Some(path.clone())).lookup("p", |_| None);

    assert_eq!(secret.as_deref(), Some("key"));
    assert_eq!(std::fs::metadata(&path)?.permissions().mode() & 0o777,
               0o400);
    Ok(())
}

#[test]
fn scrubbing_covers_raw_and_encoded_forms() {
    let message = "a s3cr3t/key+1 b s3cr3t%2Fkey%2B1 c s3cr3t%2fkey%2b1";

    let scrubbed = scrub_secret(message, SECRET);

    assert_eq!(scrubbed, "a [REDACTED] b [REDACTED] c [REDACTED]");
    assert_eq!(scrub_secret(message, ""), message);
}

#[test]
fn environment_overrides_the_credentials_file() -> TestResult {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("credentials.json");
    std::fs::write(&path, r#"{"la-liga": " from-file ", "blank": ""}"#)?;
    let store = DefaultCredentialStore::new(Some(path.clone()));
    let env = |name: &str| (name == "FULLTIME_PLUGIN_KEY_LA_LIGA").then(|| "from-env".to_owned());

    assert_eq!(store.lookup("la-liga", env).as_deref(), Some("from-env"));
    assert_eq!(store.lookup("la-liga", |_| None).as_deref(),
               Some("from-file"));
    assert_eq!(store.lookup("blank", |_| None), None);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&path)?.permissions().mode() & 0o777,
                   0o600);
    }
    Ok(())
}

#[test]
fn loaded_plugin_auth_is_resolved_from_the_host_store() -> TestResult {
    let (_, wasm_path) = build_fixture()?;
    let manifest = "id = \"fixture\"\nname = \"Fixture\"\nversion = \"0.1.0\"\n\
                    schema_version = \"2.0\"\ninterface_version = \"2.0\"\n\
                    network_hosts = [\"127.0.0.1\"]\n\
                    [auth]\nkind = \"header\"\nheader = \"X-API-Key\"\n";
    let (port, server) = capture(OK.to_owned())?;
    let url = format!("fetch:http://127.0.0.1:{port}/");
    let mut host = PluginHost::new()?;
    host.load_from_source("fixture", manifest, std::fs::read(wasm_path)?)?;

    let message = denial(&mut host, &url)?;
    assert!(message.contains("requires a credential"), "{message}");

    let store = MemoryCredentialStore::default().with("fixture", SECRET);
    let mut host = host.with_credentials(Arc::new(store));
    host.fetch_metadata("fixture", &url)?;

    assert!(received(server)?.contains(SECRET));
    Ok(())
}
