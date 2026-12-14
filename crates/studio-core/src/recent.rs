// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use std::fs;
use std::path::{Path, PathBuf};

use crate::Error;

/// File name of the recent-projects list.
pub const RECENT_FILE: &str = "studio-recent.toml";

/// Most entries kept in the recent-projects list.
pub const RECENT_MAX: usize = 10;

const KEY: &str = "projects";

/// One entry of the recent-projects list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentEntry {
    pub path: PathBuf,
    /// `false`: the path no longer exists. Shown greyed with "not found".
    pub found: bool,
}

/// Recently opened projects, newest first, at most `RECENT_MAX`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recent {
    paths: Vec<PathBuf>,
}

impl Recent {
    /// Reads the list. A missing, unreadable or broken file gives an empty
    /// list; the file is not touched.
    pub fn load(file: &Path) -> Self {
        let paths = read_config(file)
            .and_then(|text| text.parse::<toml::Table>().ok())
            .and_then(|table| match table.get(KEY) {
                Some(toml::Value::Array(items)) => Some(
                    items
                        .iter()
                        .filter_map(toml::Value::as_str)
                        .map(PathBuf::from)
                        .collect::<Vec<_>>(),
                ),
                _ => None,
            })
            .unwrap_or_default();
        let mut recent = Self::default();
        for path in paths.into_iter().rev() {
            recent.add(path);
        }
        recent
    }

    /// Writes the list, making the parent folder if needed.
    pub fn save(&self, file: &Path) -> Result<(), Error> {
        let items = self
            .paths
            .iter()
            .map(|path| toml::Value::String(path.to_string_lossy().into_owned()))
            .collect::<Vec<_>>();
        let mut table = toml::Table::new();
        table.insert(KEY.to_string(), toml::Value::Array(items));
        write_config(file, &table)
    }

    /// Puts `path` on top. An existing entry moves up; the oldest falls out
    /// after `RECENT_MAX`.
    pub fn add(&mut self, path: PathBuf) {
        self.paths.retain(|known| known != &path);
        self.paths.insert(0, path);
        self.paths.truncate(RECENT_MAX);
    }

    /// Removes `path` from the list only. Nothing is deleted from disk.
    pub fn remove(&mut self, path: &Path) {
        self.paths.retain(|known| known != path);
    }

    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }

    /// Entries with the current existence of each path.
    pub fn entries(&self) -> Vec<RecentEntry> {
        self.paths
            .iter()
            .map(|path| RecentEntry {
                path: path.clone(),
                found: path.exists(),
            })
            .collect()
    }
}

/// `<OS per-user config folder>/lohuwika-studio/studio-recent.toml`, or `None`
/// if the folder is unknown.
pub fn recent_file() -> Option<PathBuf> {
    config_file(RECENT_FILE)
}

/// `<OS per-user config folder>/lohuwika-studio/<name>`, or `None` if the
/// folder is unknown.
pub(crate) fn config_file(name: &str) -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("lohuwika-studio").join(name))
}

/// Name of the config folder before the rename to LoHuWiKa.
const OLD_CONFIG_FOLDER: &str = "mspice-studio"; // alter-name-fallback

/// Reads a config file. If `file` is missing, the same file in the config
/// folder of the old app name is read (never written).
pub(crate) fn read_config(file: &Path) -> Option<String> {
    fs::read_to_string(file).ok().or_else(|| {
        let folder = file.parent()?;
        let old = folder
            .with_file_name(OLD_CONFIG_FOLDER)
            .join(file.file_name()?);
        fs::read_to_string(old).ok()
    })
}

/// Writes `table` to `file`, making the parent folder if needed.
pub(crate) fn write_config(file: &Path, table: &toml::Table) -> Result<(), Error> {
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|error| Error::cannot_write(parent, &error))?;
    }
    fs::write(file, table.to_string()).map_err(|error| Error::cannot_write(file, &error))
}

fn config_dir() -> Option<PathBuf> {
    let absolute = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    if cfg!(windows) {
        absolute("APPDATA")
    } else if cfg!(target_os = "macos") {
        absolute("HOME").map(|home| home.join("Library").join("Application Support"))
    } else {
        absolute("XDG_CONFIG_HOME").or_else(|| absolute("HOME").map(|home| home.join(".config")))
    }
}
