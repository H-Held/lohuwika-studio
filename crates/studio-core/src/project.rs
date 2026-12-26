// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::threads::{THREADS_KEY, Threads};
use crate::{Error, Version};

/// Project file in the project folder.
pub const PROJECT_FILE: &str = "studio-project.toml";

/// Folders of every project, in display order.
pub const PROJECT_FOLDERS: [&str; 5] = ["netlists", "libraries", "kicad", "cases", "results"];

/// Format written by `Project::create`. `open` accepts every `1.x`.
pub const PROJECT_FORMAT: Version = Version { major: 1, minor: 0 };

const MAX_NAME_CHARS: usize = 64;

const RESERVED_NAMES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// A Studio project: one folder with `studio-project.toml` and fixed folders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    dir: PathBuf,
    name: String,
    created: Option<String>,
    /// Core setting for runs (studio#006); Auto if the file has an invalid value.
    threads: Threads,
    /// `STU051` if the file has an invalid `threads` value.
    threads_error: Option<Error>,
}

impl Project {
    /// Makes `<parent_dir>/<name>/` with the project file and all folders.
    ///
    /// On error, removes only what this call made.
    pub fn create(parent_dir: &Path, name: &str) -> Result<Self, Error> {
        validate_name(name)?;
        let dir = parent_dir.join(name);
        let mut made = Made::default();
        match fs::read_dir(&dir) {
            Ok(mut entries) => {
                if entries.next().is_some() {
                    return Err(not_empty(&dir));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                fs::create_dir(&dir).map_err(|error| Error::cannot_write(&dir, &error))?;
                made.dirs.push(dir.clone());
            }
            // Exists, but is no readable folder, for example a file.
            Err(_) if dir.exists() => return Err(not_empty(&dir)),
            Err(error) => return Err(Error::cannot_write(&dir, &error)),
        }
        let created = today_utc();
        let result = write_project(&dir, name, &created, &mut made);
        if result.is_err() {
            made.undo();
        }
        result.map(|()| Self {
            dir,
            name: name.to_string(),
            created: Some(created),
            threads: Threads::Auto,
            threads_error: None,
        })
    }

    /// Reads `<dir>/studio-project.toml`. Makes missing folders again; changes
    /// or removes no file.
    pub fn open(dir: &Path) -> Result<Self, Error> {
        let file = dir.join(PROJECT_FILE);
        let text = match fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(Error::NotAProject {
                    path: dir.to_path_buf(),
                    reason: None,
                });
            }
            Err(error) => return Err(not_a_project(dir, error.to_string())),
        };
        let table: toml::Table = text
            .parse()
            .map_err(|error: toml::de::Error| not_a_project(dir, error.message().to_string()))?;
        let format = table
            .get("studio_project_format")
            .and_then(toml::Value::as_str)
            .ok_or_else(|| not_a_project(dir, "no 'studio_project_format'".to_string()))?;
        let format =
            Version::parse(format).map_err(|error| not_a_project(dir, error.to_string()))?;
        if format.major != PROJECT_FORMAT.major {
            return Err(Error::UnsupportedProjectFormat {
                version: format,
                supported: PROJECT_FORMAT.major,
            });
        }
        let name = table
            .get("name")
            .and_then(toml::Value::as_str)
            .ok_or_else(|| not_a_project(dir, "no 'name'".to_string()))?;
        let created = table
            .get("created")
            .and_then(toml::Value::as_str)
            .map(str::to_string);
        let (threads, threads_error) = match Threads::from_value(table.get(THREADS_KEY)) {
            Ok(threads) => (threads, None),
            Err(error) => (Threads::Auto, Some(error)),
        };
        for folder in PROJECT_FOLDERS {
            let path = dir.join(folder);
            if !path.is_dir() {
                fs::create_dir(&path).map_err(|error| Error::cannot_write(&path, &error))?;
            }
        }
        Ok(Self {
            dir: dir.to_path_buf(),
            name: name.to_string(),
            created,
            threads,
            threads_error,
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// UTC date `YYYY-MM-DD`, if the project file has one.
    pub fn created(&self) -> Option<&str> {
        self.created.as_deref()
    }

    /// Core setting for runs; Auto when the file has none or an invalid one.
    pub const fn threads(&self) -> Threads {
        self.threads
    }

    /// `STU051` when the file has an invalid `threads` value. The file stays
    /// unchanged until [`Self::set_threads`].
    pub const fn threads_error(&self) -> Option<&Error> {
        self.threads_error.as_ref()
    }

    /// Sets the core setting and writes it to the project file: Auto removes
    /// the key, a count writes `threads = <n>`. Other keys stay as they are.
    /// On a write error (`STU014`) the new value is still used for this
    /// session.
    pub fn set_threads(&mut self, threads: Threads) -> Result<(), Error> {
        self.threads = threads;
        self.threads_error = None;
        let file = self.dir.join(PROJECT_FILE);
        let text = fs::read_to_string(&file).map_err(|error| Error::cannot_write(&file, &error))?;
        let mut doc: toml_edit::DocumentMut =
            text.parse()
                .map_err(|error: toml_edit::TomlError| Error::CannotWrite {
                    path: file.clone(),
                    reason: error.message().to_string(),
                })?;
        match threads.count() {
            None => {
                doc.remove(THREADS_KEY);
            }
            Some(n) => doc[THREADS_KEY] = toml_edit::value(i64::from(n)),
        }
        let new_text = doc.to_string();
        if new_text == text {
            return Ok(());
        }
        fs::write(&file, new_text).map_err(|error| Error::cannot_write(&file, &error))
    }

    /// Names of the files and folders directly in each project folder,
    /// sorted. An unreadable folder gives an empty list.
    pub fn entries(&self) -> Vec<(&'static str, Vec<String>)> {
        PROJECT_FOLDERS
            .iter()
            .map(|&folder| {
                let mut names: Vec<String> = fs::read_dir(self.dir.join(folder))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect();
                names.sort();
                (folder, names)
            })
            .collect()
    }

    /// The five project folders, in the order of `PROJECT_FOLDERS`.
    pub fn folders(&self) -> [PathBuf; 5] {
        PROJECT_FOLDERS.map(|folder| self.dir.join(folder))
    }
}

/// Checks a project name: 1 to 64 letters, digits, `-`, `_` or space, no
/// leading or trailing space, no Windows reserved name.
pub fn validate_name(name: &str) -> Result<(), Error> {
    let length = name.chars().count();
    let chars_ok = name
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '));
    let reserved = RESERVED_NAMES
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(name));
    if (1..=MAX_NAME_CHARS).contains(&length)
        && chars_ok
        && !name.starts_with(' ')
        && !name.ends_with(' ')
        && !reserved
    {
        Ok(())
    } else {
        Err(Error::InvalidProjectName {
            name: name.to_string(),
        })
    }
}

fn write_project(dir: &Path, name: &str, created: &str, made: &mut Made) -> Result<(), Error> {
    for folder in PROJECT_FOLDERS {
        let path = dir.join(folder);
        fs::create_dir(&path).map_err(|error| Error::cannot_write(&path, &error))?;
        made.dirs.push(path);
    }
    let file = dir.join(PROJECT_FILE);
    let mut table = toml::Table::new();
    table.insert(
        "studio_project_format".to_string(),
        PROJECT_FORMAT.to_string().into(),
    );
    table.insert("name".to_string(), name.into());
    table.insert("created".to_string(), created.into());
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
        .and_then(|mut handle| {
            made.files.push(file.clone());
            io::Write::write_all(&mut handle, table.to_string().as_bytes())
        })
        .map_err(|error| Error::cannot_write(&file, &error))
}

/// Paths made by one `create` call, removed again on error.
#[derive(Default)]
struct Made {
    dirs: Vec<PathBuf>,
    files: Vec<PathBuf>,
}

impl Made {
    fn undo(self) {
        // Best effort: the error of the create call is what the user sees.
        for file in self.files.iter().rev() {
            let _ = fs::remove_file(file);
        }
        for dir in self.dirs.iter().rev() {
            let _ = fs::remove_dir(dir);
        }
    }
}

fn not_empty(path: &Path) -> Error {
    Error::ProjectFolderNotEmpty {
        path: path.to_path_buf(),
    }
}

fn not_a_project(dir: &Path, reason: String) -> Error {
    Error::NotAProject {
        path: dir.to_path_buf(),
        reason: Some(reason),
    }
}

/// Seconds since 1970 now; 0 if the clock is before 1970.
pub(crate) fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

/// Today as UTC date `YYYY-MM-DD`.
fn today_utc() -> String {
    let days = i64::try_from(now_seconds() / 86_400).unwrap_or(0);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Days since 1970-01-01 to a Gregorian date (H. Hinnant, `civil_from_days`).
pub(crate) fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    // Both values are in range by construction: day 1..=31, month 1..=12.
    (
        year,
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
}

#[cfg(test)]
mod tests {
    use super::civil_from_days;

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(20_794), (2026, 12, 7));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
    }

    #[test]
    fn civil_dates_reject_wrong_day() {
        // 2026-02-29 does not exist: the day after 2026-02-28 is 2026-03-01.
        assert_eq!(civil_from_days(20_512), (2026, 2, 28));
        assert_eq!(civil_from_days(20_513), (2026, 3, 1));
    }
}
