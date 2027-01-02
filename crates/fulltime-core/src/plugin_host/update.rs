//! Checks each plugin's declared update source for a newer release.
//!
//! Every failure (offline, rate limited, no release, odd tag) is logged and
//! leaves that plugin without an update indicator.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use fulltime_plugin_api::UpdateSource;
use reqwest::Url;
use reqwest::redirect::Policy;
use semver::Version;
use serde::Deserialize;

use super::host_impl::read_capped;
use crate::constants::{MAX_REDIRECTS, MAX_RELEASE_BYTES, UPDATE_USER_AGENT};

/// Newer versions found so far, by plugin id. Shared with the check task, so
/// reading it never waits on the network.
#[derive(Debug, Clone, Default)]
pub struct AvailableUpdates(Arc<Mutex<HashMap<String, Version>>>);

impl AvailableUpdates {
    /// The newer version found for `plugin_id`, if any.
    #[must_use]
    pub fn get(&self, plugin_id: &str) -> Option<Version> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(plugin_id)
            .cloned()
    }

    fn insert(&self, plugin_id: String, latest: Version) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(plugin_id, latest);
    }
}

/// An installed plugin that declares where its releases are published.
#[derive(Debug, Clone)]
pub struct UpdateCandidate {
    /// The plugin's manifest id.
    pub id:        String,
    /// The installed release.
    pub installed: Version,
    /// Where newer releases appear.
    pub source:    UpdateSource,
}

/// Why one plugin's latest release couldn't be determined.
#[derive(Debug, thiserror::Error)]
enum UpdateError {
    #[error(transparent)]
    Request(#[from] reqwest::Error),
    #[error("release tag {0:?} is not a semantic version")]
    InvalidTag(String),
    #[error("unsupported update source {0}")]
    Unsupported(UpdateSource),
    #[error("invalid API base URL {0:?}")]
    ApiBase(String),
    #[error("{0}")]
    Body(String),
    #[error("release description is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// Parses a version or release tag, with or without a leading `v`.
///
/// `parse_version("v1.2.3")` and `parse_version("1.2.3")` are both `1.2.3`.
#[must_use]
pub fn parse_version(tag: &str) -> Option<Version> {
    Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()
}

/// Whether `latest` should be offered over `installed`. A prerelease is only
/// offered to someone already running one.
fn is_newer(latest: &Version, installed: &Version) -> bool {
    latest.cmp_precedence(installed).is_gt() && (latest.pre.is_empty() || !installed.pre.is_empty())
}

/// The HTTP client update checks use. It follows redirects (a renamed
/// repository) only within the origin first asked, and sends no `Referer`.
///
/// # Errors
/// Returns an error if the TLS backend can't be initialized.
pub fn update_client(timeout: Duration) -> reqwest::Result<reqwest::Client> {
    let same_origin = Policy::custom(|attempt| {
        let origin = attempt.previous().first().map(Url::origin);
        if attempt.previous().len() > MAX_REDIRECTS {
            attempt.error("too many redirects")
        }
        else if origin == Some(attempt.url().origin()) {
            attempt.follow()
        }
        else {
            attempt.error("redirect leaves the origin")
        }
    });
    reqwest::Client::builder().user_agent(UPDATE_USER_AGENT)
                              .redirect(same_origin)
                              .referer(false)
                              .timeout(timeout)
                              .build()
}

/// `<api_base>/repos/<owner>/<repo>/releases/latest`, each part escaped.
fn release_url(api_base: &str, owner: &str, repo: &str) -> Result<Url, UpdateError> {
    let invalid = || UpdateError::ApiBase(api_base.to_owned());
    let mut url = Url::parse(api_base).map_err(|_| invalid())?;
    url.path_segments_mut()
       .map_err(|()| invalid())?
       .pop_if_empty()
       .extend(["repos", owner, repo, "releases", "latest"]);
    Ok(url)
}

async fn latest_release(client: &reqwest::Client, api_base: &str, source: &UpdateSource)
                        -> Result<Version, UpdateError> {
    let UpdateSource::GitHub { owner, repo } = source
    else {
        return Err(UpdateError::Unsupported(source.clone()));
    };
    let response = client.get(release_url(api_base, owner, repo)?)
                         .send()
                         .await?
                         .error_for_status()?;
    let body = read_capped(response, MAX_RELEASE_BYTES).await
                                                       .map_err(UpdateError::Body)?;
    let release: Release = serde_json::from_slice(&body)?;
    parse_version(&release.tag_name).ok_or(UpdateError::InvalidTag(release.tag_name))
}

/// Checks `candidates` one at a time, recording the newer releases in `found`.
pub async fn check_for_updates(client: reqwest::Client, api_base: String,
                               candidates: Vec<UpdateCandidate>, found: AvailableUpdates) {
    for candidate in candidates {
        match latest_release(&client, &api_base, &candidate.source).await {
            Ok(latest) if is_newer(&latest, &candidate.installed) => {
                found.insert(candidate.id, latest);
            }
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(plugin_id = %candidate.id, %error, "plugin update check failed");
            }
        }
    }
}
