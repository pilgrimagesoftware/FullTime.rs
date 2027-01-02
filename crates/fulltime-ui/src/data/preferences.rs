//! User preferences persisted between launches as a small JSON file.

use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::data::theme::ThemeKey;

/// What the app remembers between launches.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UserPreferences {
    /// Active theme.
    pub theme:                   ThemeKey,
    /// Plugin serving the selected league.
    pub selected_plugin_id:      Option<String>,
    /// Competition selected within that league.
    pub selected_competition_id: Option<String>,
}

/// GPUI global holding the preferences and the file they're saved to.
#[derive(Debug)]
pub struct PreferencesStore {
    path:        PathBuf,
    preferences: UserPreferences,
}

impl gpui_kit::Global for PreferencesStore {}

impl PreferencesStore {
    /// Loads `path`, falling back to the defaults if it's missing, unreadable
    /// or not valid preferences JSON.
    pub fn load_from_file(path: PathBuf) -> Self {
        let preferences = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|error| {
                             tracing::warn!(%error, "ignoring corrupt preferences file");
                             UserPreferences::default()
                         }),
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    tracing::warn!(%error, "could not read preferences file");
                }
                UserPreferences::default()
            }
        };
        Self { path, preferences }
    }

    /// The current preferences.
    pub fn preferences(&self) -> &UserPreferences {
        &self.preferences
    }

    /// Writes the preferences through a sibling temp file and a rename, so a
    /// crash can't leave a truncated file behind.
    ///
    /// # Errors
    /// Returns an error if the directory or file can't be written.
    pub fn save(&self) -> io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temp = self.path.with_extension("json.tmp");
        std::fs::write(&temp, serde_json::to_vec_pretty(&self.preferences)?)?;
        std::fs::rename(&temp, &self.path)
    }

    /// Applies `mutate` and saves if that changed anything. A failed save is
    /// logged; the change still applies for this run.
    pub fn update(&mut self, mutate: impl FnOnce(&mut UserPreferences)) {
        let mut next = self.preferences.clone();
        mutate(&mut next);
        if next == self.preferences {
            return;
        }
        self.preferences = next;
        if let Err(error) = self.save() {
            tracing::warn!(%error, "could not save preferences");
        }
    }
}

#[cfg(test)]
pub(crate) mod test_dir {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A temp directory of its own for one test, removed on drop.
    pub(crate) struct TestDir(PathBuf);

    impl TestDir {
        pub(crate) fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let name = format!("fulltime-prefs-{}-{}",
                               std::process::id(),
                               NEXT.fetch_add(1, Ordering::Relaxed));
            Self(std::env::temp_dir().join(name))
        }

        pub(crate) fn file(&self) -> PathBuf {
            self.0.join("preferences.json")
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::test_dir::TestDir;
    use super::{PreferencesStore, UserPreferences};
    use crate::data::theme::ThemeKey;

    fn write(dir: &TestDir, contents: &str) {
        let path = dir.file();
        assert!(path.parent()
                    .is_some_and(|parent| std::fs::create_dir_all(parent).is_ok()));
        assert!(std::fs::write(path, contents).is_ok());
    }

    fn load(dir: &TestDir) -> UserPreferences {
        PreferencesStore::load_from_file(dir.file()).preferences()
                                                    .clone()
    }

    #[test]
    fn update_round_trips_and_leaves_no_temp_file() {
        let dir = TestDir::new();
        let mut store = PreferencesStore::load_from_file(dir.file());
        store.update(|preferences| {
                 preferences.theme = ThemeKey::PitchNight;
                 preferences.selected_plugin_id = Some("p".into());
                 preferences.selected_competition_id = Some("c".into());
             });

        assert_eq!(&load(&dir), store.preferences());
        assert!(!dir.file().with_extension("json.tmp").exists());
    }

    #[test]
    fn unchanged_update_does_not_write() {
        let dir = TestDir::new();
        PreferencesStore::load_from_file(dir.file()).update(|_| {});

        assert!(!dir.file().exists());
    }

    #[test]
    fn missing_or_corrupt_file_gives_defaults() {
        let dir = TestDir::new();
        assert_eq!(load(&dir), UserPreferences::default());

        for contents in ["", "{not json", r#"{"theme":"neon"}"#] {
            write(&dir, contents);
            assert_eq!(load(&dir), UserPreferences::default(), "{contents:?}");
        }
    }

    #[test]
    fn partial_and_unknown_fields_are_tolerated() {
        let dir = TestDir::new();
        write(&dir, r#"{"theme":"pitch-night","from_the_future":1}"#);

        assert_eq!(load(&dir),
                   UserPreferences { theme: ThemeKey::PitchNight,
                                     ..UserPreferences::default() });
    }
}
