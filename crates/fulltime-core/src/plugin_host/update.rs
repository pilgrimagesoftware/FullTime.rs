//! Checks each plugin's declared update source for a newer release.
//!
//! Every failure (offline, rate limited, no release, odd tag) is logged and
//! leaves that plugin without an update indicator.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use fulltime_plugin_api::UpdateSource;
use semver::Version;
use serde::Deserialize;

use crate::constants::UPDATE_USER_AGENT;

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

/// The HTTP client update checks use.
///
/// # Errors
/// Returns an error if the TLS backend can't be initialized.
pub fn update_client(timeout: Duration) -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder().user_agent(UPDATE_USER_AGENT)
                              .timeout(timeout)
                              .build()
}

async fn latest_release(client: &reqwest::Client, api_base: &str, source: &UpdateSource)
                        -> Result<Version, UpdateError> {
    // `owner` and `repo` are validated by the manifest parser, so they can't
    // change the URL's path.
    let UpdateSource::GitHub { owner, repo } = source
    else {
        return Err(UpdateError::Unsupported(source.clone()));
    };
    let release: Release = client.get(format!("{api_base}/repos/{owner}/{repo}/releases/latest"))
                                 .send()
                                 .await?
                                 .error_for_status()?
                                 .json()
                                 .await?;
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
