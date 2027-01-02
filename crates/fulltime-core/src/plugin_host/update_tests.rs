//! Tests for [`update`](super::update), against a loopback stand-in for GitHub.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use fulltime_plugin_api::UpdateSource;

use super::update::{
    AvailableUpdates, UpdateCandidate, check_for_updates, parse_version, update_client,
};
use crate::constants::MAX_RELEASE_BYTES;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// A complete HTTP response with a `content-length`.
fn reply(status: &str, body: &str) -> String {
    format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\
             connection: close\r\n\r\n{body}",
            body.len())
}

/// Answers one request with `status` and `body`, handing back the request head.
fn serve(status: &str, body: &str) -> Result<(String, Receiver<String>), std::io::Error> {
    serve_raw(vec![reply(status, body)])
}

/// Answers successive connections with `responses`, handing back each request
/// head.
fn serve_raw(responses: Vec<String>) -> Result<(String, Receiver<String>), std::io::Error> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let base = format!("http://{}", listener.local_addr()?);
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        for response in responses {
            let Ok((mut stream, _)) = listener.accept()
            else {
                return;
            };
            let mut buffer = [0; 4096];
            let read = stream.read(&mut buffer).unwrap_or(0);
            drop(sender.send(String::from_utf8_lossy(&buffer[..read]).into_owned()));
            // The client may hang up early on a body it refuses.
            drop(stream.write_all(response.as_bytes()));
        }
    });
    Ok((base, receiver))
}

fn check(base: String, installed: &str, timeout: Duration)
         -> Result<Option<String>, Box<dyn std::error::Error>> {
    let candidate = UpdateCandidate { id:        "demo".into(),
                                      installed:
                                          parse_version(installed).ok_or("bad installed version")?,
                                      source:    UpdateSource::GitHub { owner: "acme".into(),
                                                                        repo:  "demo".into(), }, };
    let found = AvailableUpdates::default();
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all()
                                                               .build()?;
    runtime.block_on(check_for_updates(update_client(timeout)?,
                                       base,
                                       vec![candidate],
                                       found.clone()));
    Ok(found.get("demo").map(|version| version.to_string()))
}

#[test]
fn parse_version_accepts_an_optional_v_and_rejects_other_tags() {
    let cases = [("1.2.3", Some("1.2.3")),
                 ("v1.2.3", Some("1.2.3")),
                 ("v2.0.0-rc.1", Some("2.0.0-rc.1")),
                 ("vv1.2.3", None),
                 ("1.2", None),
                 ("release-7", None),
                 ("", None)];
    for (tag, expected) in cases {
        assert_eq!(parse_version(tag).map(|version| version.to_string())
                                     .as_deref(),
                   expected,
                   "tag {tag:?}");
    }
}

#[test]
fn only_newer_releases_are_reported() -> TestResult {
    let cases = [("1.0.0", r#"{"tag_name":"v1.1.0"}"#, Some("1.1.0")),
                 ("1.9.0", r#"{"tag_name":"1.10.0"}"#, Some("1.10.0")),
                 ("1.1.0", r#"{"tag_name":"v1.1.0"}"#, None),
                 ("1.1.0", r#"{"tag_name":"v1.1.0+build.2"}"#, None),
                 ("2.0.0", r#"{"tag_name":"v1.1.0"}"#, None),
                 ("1.0.0", r#"{"tag_name":"v1.1.0-rc.1"}"#, None),
                 ("1.1.0-rc.1", r#"{"tag_name":"v1.1.0-rc.2"}"#, Some("1.1.0-rc.2"))];
    for (installed, body, expected) in cases {
        let (base, _request) = serve("200 OK", body)?;
        let latest = check(base, installed, Duration::from_secs(5))?;
        assert_eq!(latest.as_deref(), expected, "{installed} against {body}");
    }
    Ok(())
}

#[test]
fn asks_for_the_latest_release_with_a_user_agent() -> TestResult {
    let (base, request) = serve("200 OK", r#"{"tag_name":"v1.0.0"}"#)?;
    check(base, "1.0.0", Duration::from_secs(5))?;

    let head = request.recv()?.to_lowercase();
    assert!(head.starts_with("get /repos/acme/demo/releases/latest "),
            "{head}");
    assert!(head.contains("user-agent: fulltime/"), "{head}");
    Ok(())
}

#[test]
fn failed_checks_report_no_update() -> TestResult {
    let cases = [("404 Not Found", r#"{"message":"Not Found"}"#),
                 ("403 Forbidden", r#"{"message":"API rate limit exceeded"}"#),
                 ("429 Too Many Requests", ""),
                 ("200 OK", "not json"),
                 ("200 OK", r#"{"tag_name":"nightly"}"#)];
    for (status, body) in cases {
        let (base, _request) = serve(status, body)?;
        assert_eq!(check(base, "1.0.0", Duration::from_secs(5))?,
                   None,
                   "{status} {body}");
    }
    Ok(())
}

#[test]
fn an_unreachable_or_silent_server_reports_no_update() -> TestResult {
    // Bound but never accepting: the connection opens and no reply arrives.
    let silent = TcpListener::bind("127.0.0.1:0")?;
    let silent_base = format!("http://{}", silent.local_addr()?);
    assert_eq!(check(silent_base.clone(), "1.0.0", Duration::from_millis(200))?,
               None);

    drop(silent);
    assert_eq!(check(silent_base, "1.0.0", Duration::from_secs(5))?, None);
    Ok(())
}

#[test]
fn an_oversized_release_is_rejected_with_or_without_a_declared_length() -> TestResult {
    let body = format!(r#"{{"tag_name":"v9.0.0","body":"{}"}}"#,
                       "x".repeat(MAX_RELEASE_BYTES));
    let undeclared = format!("HTTP/1.1 200 OK\r\nconnection: close\r\n\r\n{body}");
    for response in [reply("200 OK", &body), undeclared] {
        let (base, _request) = serve_raw(vec![response])?;
        assert_eq!(check(base, "1.0.0", Duration::from_secs(5))?, None);
    }
    Ok(())
}

fn redirect_to(location: &str) -> String {
    format!("HTTP/1.1 301 Moved Permanently\r\nlocation: {location}\r\ncontent-length: 0\r\n\
             connection: close\r\n\r\n")
}

#[test]
fn a_redirect_within_the_origin_is_followed_without_a_referer() -> TestResult {
    let (base, requests) = serve_raw(vec![redirect_to("/repositories/1/releases/latest"),
                                          reply("200 OK", r#"{"tag_name":"v1.1.0"}"#)])?;

    let latest = check(base, "1.0.0", Duration::from_secs(5))?;

    assert_eq!(latest.as_deref(), Some("1.1.0"));
    requests.recv()?;
    let followed = requests.recv()?.to_lowercase();
    assert!(followed.starts_with("get /repositories/1/releases/latest "),
            "{followed}");
    assert!(!followed.contains("referer:"), "{followed}");
    Ok(())
}

#[test]
fn a_redirect_to_another_origin_is_refused() -> TestResult {
    let (elsewhere, reached) = serve("200 OK", r#"{"tag_name":"v9.0.0"}"#)?;
    let (base, _request) = serve_raw(vec![redirect_to(&elsewhere)])?;

    assert_eq!(check(base, "1.0.0", Duration::from_secs(5))?, None);
    assert!(reached.try_recv().is_err(),
            "the other origin was contacted");
    Ok(())
}
