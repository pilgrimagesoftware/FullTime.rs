//! Host-managed plugin credentials (ADR 0003).
//!
//! A plugin declares `[auth]` in its manifest; the host looks the secret up,
//! adds it to outbound `host.fetch` requests, and removes it from any failure
//! message, so the sandboxed plugin never holds it.

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use fulltime_plugin_api::{AuthKind, AuthSpec};
use reqwest::Url;
use reqwest::header::{HeaderName, HeaderValue};

use crate::constants::{
    APP_IDENTIFIER, CREDENTIALS_FILE, FORBIDDEN_AUTH_HEADERS, PLUGIN_KEY_ENV_PREFIX, REDACTED,
};

/// Source of the secrets users configured for their plugins.
pub trait CredentialStore: Send + Sync {
    /// The user's secret for `plugin_id`, if one is configured.
    fn get(&self, plugin_id: &str) -> Option<String>;
}

/// Credentials held in memory; empty by default.
#[derive(Default)]
pub struct MemoryCredentialStore(HashMap<String, String>);

impl MemoryCredentialStore {
    /// Adds `secret` for `plugin_id`.
    #[cfg(test)]
    pub(super) fn with(mut self, plugin_id: &str, secret: &str) -> Self {
        self.0.insert(plugin_id.to_owned(), secret.to_owned());
        self
    }
}

impl CredentialStore for MemoryCredentialStore {
    fn get(&self, plugin_id: &str) -> Option<String> {
        self.0.get(plugin_id).cloned()
    }
}

/// `FULLTIME_PLUGIN_KEY_<ID>` from the environment, else the entry in the
/// credentials file. On Unix the file must be a regular file, not a symlink,
/// and is restricted to its owner when read.
pub struct DefaultCredentialStore {
    path: Option<PathBuf>,
}

impl DefaultCredentialStore {
    /// A store over the credentials file at `path`; `None` reads only the
    /// environment.
    #[must_use]
    pub const fn new(path: Option<PathBuf>) -> Self {
        Self { path }
    }

    /// The credentials file in the platform's per-user config directory.
    #[must_use]
    pub fn default_path() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join(APP_IDENTIFIER).join(CREDENTIALS_FILE))
    }

    /// [`CredentialStore::get`] over a given environment.
    pub(super) fn lookup(&self, plugin_id: &str, env: impl Fn(&str) -> Option<String>)
                         -> Option<String> {
        let variable = format!("{PLUGIN_KEY_ENV_PREFIX}{}",
                               plugin_id.replace('-', "_").to_ascii_uppercase());
        non_blank(env(&variable)).or_else(|| {
                                     let path = self.path.as_deref()?;
                                     non_blank(read_credentials(path).remove(plugin_id))
                                 })
    }
}

impl CredentialStore for DefaultCredentialStore {
    fn get(&self, plugin_id: &str) -> Option<String> {
        self.lookup(plugin_id, |name| std::env::var(name).ok())
    }
}

fn non_blank(secret: Option<String>) -> Option<String> {
    secret.map(|secret| secret.trim().to_owned())
          .filter(|secret| !secret.is_empty())
}

/// The credentials map, empty when the file is absent or unusable.
fn read_credentials(path: &Path) -> HashMap<String, String> {
    let source = match read_private(path) {
        Ok(source) => source,
        Err(error) => {
            if error.kind() != ErrorKind::NotFound {
                tracing::warn!(path = %path.display(), %error, "cannot read plugin credentials");
            }
            return HashMap::new();
        }
    };
    serde_json::from_str(&source).unwrap_or_else(|error| {
                                     // The error text can quote a value, so log
                                     // only where.
                                     tracing::warn!(path = %path.display(),
                                                    line = error.line(),
                                                    column = error.column(),
                                                    "plugin credentials are not valid");
                                     HashMap::new()
                                 })
}

/// Reads `path` through one handle, so what was checked is what is read.
fn read_private(path: &Path) -> std::io::Result<String> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Non-blocking, so a FIFO is rejected below instead of hanging here.
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let mut file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::other("not a regular file"));
    }
    restrict_to_owner(&file)?;
    let mut source = String::new();
    file.read_to_string(&mut source)?;
    Ok(source)
}

/// Drops group and other access. Elsewhere the user profile's ACLs apply.
fn restrict_to_owner(file: &File) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = file.metadata()?.permissions().mode();
        if mode & 0o077 != 0 {
            file.set_permissions(std::fs::Permissions::from_mode(mode & 0o600))?;
        }
    }
    #[cfg(not(unix))]
    let _ = file;
    Ok(())
}

/// One call's credential: the plugin's declaration and the user's secret.
#[derive(Default)]
pub(super) struct Auth {
    spec:   Option<AuthSpec>,
    secret: Option<String>,
}

impl Auth {
    /// Looks up the secret, only for a plugin that declares `[auth]`.
    pub(super) fn resolve(spec: Option<&AuthSpec>, plugin_id: &str, store: &dyn CredentialStore)
                          -> Self {
        Self { spec:   spec.cloned(),
               secret: spec.and_then(|_| non_blank(store.get(plugin_id))), }
    }

    /// Adds the credential to a request: rewrites `url` for a placeholder, or
    /// returns the header to send.
    ///
    /// # Errors
    /// Fails when a required credential is missing or can't be sent.
    pub(super) fn apply(&self, url: &mut Url) -> Result<Option<(HeaderName, HeaderValue)>, String> {
        let Some(spec) = &self.spec
        else {
            return Ok(None);
        };
        let secret = self.secret.as_deref();
        let default = match &spec.kind {
            AuthKind::UrlPlaceholder { default, .. } => default.as_deref(),
            AuthKind::Header { .. } => None,
        };
        let Some(value) = secret.or(default)
        else {
            return if spec.required {
                Err("this plugin requires a credential and none is configured".to_owned())
            }
            else {
                Ok(None)
            };
        };
        match &spec.kind {
            AuthKind::Header { header } => auth_header(header, value).map(Some),
            AuthKind::UrlPlaceholder { placeholder, .. } => {
                substitute(url, placeholder, value)?;
                Ok(None)
            }
        }
    }

    /// Removes the user's secret from `message`. A manifest default is public.
    pub(super) fn scrub(&self, message: &str) -> String {
        self.secret.as_deref().map_or_else(|| message.to_owned(),
                                           |secret| scrub_secret(message, secret))
    }
}

fn auth_header(name: &str, secret: &str) -> Result<(HeaderName, HeaderValue), String> {
    if FORBIDDEN_AUTH_HEADERS.iter()
                             .any(|forbidden| name.eq_ignore_ascii_case(forbidden))
    {
        return Err(format!("header {name:?} may not carry a credential"));
    }
    let name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| {
                   format!("{name:?} is not a valid header name")
               })?;
    let mut value = HeaderValue::from_str(secret).map_err(|_| {
                        "the configured credential is not a valid header value".to_owned()
                    })?;
    value.set_sensitive(true);
    Ok((name, value))
}

/// Replaces `placeholder` in the path and query only, so a credential can never
/// change which server receives the request.
fn substitute(url: &mut Url, placeholder: &str, value: &str) -> Result<(), String> {
    let value = percent_encode(value);
    let (in_path, in_query) = as_written_in_url(url, placeholder);

    let path = replace_once(url.path(), &[placeholder, &in_path], &value);
    url.set_path(&path);
    // `.` and `..` segments are resolved away, which would change the request.
    if url.path() != path {
        return Err("the credential cannot be placed in this URL path".to_owned());
    }
    if let Some(query) = url.query() {
        let query = replace_once(query, &[placeholder, &in_query], &value);
        url.set_query(Some(&query));
    }
    Ok(())
}

/// Replaces every needle in one pass, never rescanning what it inserted. The
/// longest needle wins where several match; empty ones are ignored.
fn replace_once(haystack: &str, needles: &[&str], replacement: &str) -> String {
    let mut output = String::new();
    let mut rest = haystack;
    while let Some((start, length)) =
        needles.iter()
               .filter(|needle| !needle.is_empty())
               .filter_map(|needle| rest.find(needle).map(|at| (at, needle.len())))
               .min_by_key(|&(at, length)| (at, std::cmp::Reverse(length)))
    {
        output.push_str(&rest[..start]);
        output.push_str(replacement);
        rest = &rest[start + length..];
    }
    output.push_str(rest);
    output
}

/// How `text` reads once parsed into a path and into a query: each escapes
/// different characters, e.g. `{` only in paths. Empty when it has no such
/// form.
fn as_written_in_url(url: &Url, text: &str) -> (String, String) {
    let mut scratch = url.clone();
    // The `x`s keep `.`, `..` and a leading `/` from being normalized away.
    scratch.set_path(&format!("x{text}x"));
    scratch.set_query(Some(text));
    let path = scratch.path()
                      .strip_prefix("/x")
                      .and_then(|path| path.strip_suffix('x'))
                      .unwrap_or_default()
                      .to_owned();
    (path, scratch.query().unwrap_or_default().to_owned())
}

/// Escapes everything but RFC 3986 unreserved characters.
fn percent_encode(value: &str) -> String {
    value.bytes()
         .map(|byte| {
             if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                 char::from(byte).to_string()
             }
             else {
                 format!("%{byte:02X}")
             }
         })
         .collect()
}

/// `encoded` with the hex digits of its escapes, and nothing else, lowercased.
fn lowercase_escapes(encoded: &str) -> String {
    let mut hex_left = 0_u8;
    encoded.chars()
           .map(|character| {
               if character == '%' {
                   hex_left = 2;
                   character
               }
               else if hex_left > 0 {
                   hex_left -= 1;
                   character.to_ascii_lowercase()
               }
               else {
                   character
               }
           })
           .collect()
}

/// Replaces `secret`, raw or percent-encoded, with [`REDACTED`].
pub(super) fn scrub_secret(message: &str, secret: &str) -> String {
    let mut forms = vec![percent_encode(secret)];
    if let Ok(url) = Url::parse("https://scrub.invalid/") {
        let (path, query) = as_written_in_url(&url, secret);
        forms.extend([path, query]);
    }
    let lowercase: Vec<String> = forms.iter().map(|form| lowercase_escapes(form)).collect();
    forms.extend(lowercase);
    forms.push(secret.to_owned());

    let needles: Vec<&str> = forms.iter().map(String::as_str).collect();
    replace_once(message, &needles, REDACTED)
}
