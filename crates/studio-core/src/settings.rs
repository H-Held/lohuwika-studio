// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use std::path::{Path, PathBuf};

use crate::Error;
use crate::recent::{config_file, read_config, write_config};

/// File name of the Studio settings, next to the recent-projects list.
pub const SETTINGS_FILE: &str = "studio-settings.toml";

const LOHUWIKA_PATH: &str = "lohuwika_path";

/// Old key, read when the new one is missing.
const OLD_PATH_KEY: &str = "mspice_path"; // alter-name-fallback

/// User settings of Studio.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// Path of the `lohuwika` program; `None`: `LOHUWIKA_BIN`, then `PATH`.
    pub lohuwika_path: Option<PathBuf>,
}

impl Settings {
    /// Reads the settings. A missing, unreadable or broken file gives the
    /// defaults; the file is not touched.
    pub fn load(file: &Path) -> Self {
        let lohuwika_path = read_config(file)
            .and_then(|text| text.parse::<toml::Table>().ok())
            .and_then(|table| {
                table
                    .get(LOHUWIKA_PATH)
                    .or_else(|| table.get(OLD_PATH_KEY))
                    .and_then(toml::Value::as_str)
                    .filter(|path| !path.trim().is_empty())
                    .map(PathBuf::from)
            });
        Self { lohuwika_path }
    }

    /// Writes the settings; makes the folder if needed.
    pub fn save(&self, file: &Path) -> Result<(), Error> {
        let mut table = toml::Table::new();
        if let Some(path) = &self.lohuwika_path {
            table.insert(
                LOHUWIKA_PATH.to_string(),
                toml::Value::String(path.to_string_lossy().into_owned()),
            );
        }
        write_config(file, &table)
    }
}

/// Where the settings are kept: `<config dir>/lohuwika-studio/studio-settings.toml`.
pub fn settings_file() -> Option<PathBuf> {
    config_file(SETTINGS_FILE)
}
