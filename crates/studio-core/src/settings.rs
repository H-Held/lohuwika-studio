// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

use std::fs;
use std::path::{Path, PathBuf};

use crate::Error;
use crate::recent::config_dir;

/// File name of the Studio settings, next to the recent-projects list.
pub const SETTINGS_FILE: &str = "studio-settings.toml";

const MSPICE_PATH: &str = "mspice_path";

/// User settings of Studio.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// Path of the `mspice` program; `None`: `MSPICE_BIN`, then `PATH`.
    pub mspice_path: Option<PathBuf>,
}

impl Settings {
    /// Reads the settings. A missing, unreadable or broken file gives the
    /// defaults; the file is not touched.
    pub fn load(file: &Path) -> Self {
        let mspice_path = fs::read_to_string(file)
            .ok()
            .and_then(|text| text.parse::<toml::Table>().ok())
            .and_then(|table| {
                table
                    .get(MSPICE_PATH)
                    .and_then(toml::Value::as_str)
                    .filter(|path| !path.trim().is_empty())
                    .map(PathBuf::from)
            });
        Self { mspice_path }
    }

    /// Writes the settings; makes the folder if needed.
    pub fn save(&self, file: &Path) -> Result<(), Error> {
        let write_error = |path: &Path, error: std::io::Error| Error::CannotWrite {
            path: path.to_path_buf(),
            reason: error.to_string(),
        };
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent).map_err(|error| write_error(parent, error))?;
        }
        let mut table = toml::Table::new();
        if let Some(path) = &self.mspice_path {
            table.insert(
                MSPICE_PATH.to_string(),
                toml::Value::String(path.to_string_lossy().into_owned()),
            );
        }
        fs::write(file, table.to_string()).map_err(|error| write_error(file, error))
    }
}

/// Where the settings are kept: `<config dir>/mspice-studio/studio-settings.toml`.
pub fn settings_file() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("mspice-studio").join(SETTINGS_FILE))
}
