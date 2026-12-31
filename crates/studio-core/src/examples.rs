// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Examples shipped with LoHuWiKa (studio#011): list of the folder
//! `examples/`, copy of an example as a new project, firmware of the
//! example in the lohuwika-emu package. The originals are only read.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::cosim::{CaseFirmware, write_case_firmware};
use crate::library::install_folders;
use crate::{Error, Project};

/// Folder of the examples next to the `lohuwika` program.
pub const EXAMPLES_FOLDER: &str = "examples";

/// Netlist that is selected after opening an example.
pub const EXAMPLE_CASE: &str = "circuit.cir";

/// Most copies of one example in the same folder.
const MAX_COPIES: usize = 1000;

/// Files that belong to the netlist: they go into `cases/`.
const NETLIST_EXTENSIONS: [&str; 3] = ["cir", "inc", "lib"];

/// Ends of LoHuWiKa project files: their paths are relative to the example.
const PROJECT_FILE_END: &str = ".lohuwika.toml";

/// Example with firmware of the lohuwika-emu package.
struct Known {
    folder: &'static str,
    label: &'static str,
    target: &'static str,
    /// Flash image in the package. Not the ELF next to it: `lohuwika-emu
    /// serve` refuses it (EMU018, emu#062).
    firmware: [&'static str; 3],
    /// Pin map in the example.
    pins: &'static str,
}

const KNOWN: [Known; 1] = [Known {
    folder: "esp32-demo",
    label: "ESP32-S3 demo",
    target: "esp32s3",
    firmware: ["examples", "esp32s3", "demo.bin"],
    pins: "cosim.toml",
}];

/// One example of the LoHuWiKa package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Example {
    /// Menu text: name or first heading of its `README.md`.
    pub label: String,
    /// Folder name, also the name of the project copy.
    pub folder: String,
    pub dir: PathBuf,
}

/// Examples in `dir`: folders with a netlist, sorted by folder name.
pub fn list_examples(dir: &Path) -> Vec<Example> {
    let mut list: Vec<Example> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| has_netlist(&entry.path()))
        .map(|entry| {
            let folder = entry.file_name().to_string_lossy().into_owned();
            Example {
                label: label(&folder, &entry.path()),
                folder,
                dir: entry.path(),
            }
        })
        .collect();
    list.sort_by(|a, b| a.folder.cmp(&b.folder));
    list
}

fn has_netlist(dir: &Path) -> bool {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| entry.path().is_file() && extension(&entry.path()) == "cir")
}

fn extension(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

fn label(folder: &str, dir: &Path) -> String {
    if let Some(known) = KNOWN.iter().find(|k| k.folder == folder) {
        return known.label.to_string();
    }
    let readme = fs::read_to_string(dir.join("README.md")).unwrap_or_default();
    readme
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .map(str::trim)
        .filter(|heading| !heading.is_empty())
        .unwrap_or(folder)
        .to_string()
}

/// Examples of the installed LoHuWiKa: `examples/` next to the program
/// (package) or up to two folders above (`target/release` of a checkout);
/// lookup as for the library. `STU100`: none there.
pub fn find_examples(
    lohuwika_path: Option<&Path>,
    env: Option<&OsStr>,
    path_var: Option<&OsStr>,
) -> Result<Vec<Example>, Error> {
    let folders: Vec<PathBuf> = install_folders(lohuwika_path, env, path_var)
        .into_iter()
        .map(|dir| dir.join(EXAMPLES_FOLDER))
        .collect();
    folders
        .iter()
        .map(|dir| list_examples(dir))
        .find(|list| !list.is_empty())
        .ok_or_else(|| Error::ExamplesNotFound {
            path: folders
                .into_iter()
                .next()
                .unwrap_or_else(|| PathBuf::from(EXAMPLES_FOLDER)),
        })
}

/// Copies `example` as a new project into `parent` and opens it. The folder
/// gets the name of the example, with a number when that exists. `emu`: the
/// lohuwika-emu whose package has the firmware. On an error nothing is left.
pub fn copy_example(
    example: &Example,
    parent: &Path,
    emu: Option<&Path>,
) -> Result<Project, Error> {
    let name = (1..=MAX_COPIES)
        .map(|n| match n {
            1 => example.folder.clone(),
            n => format!("{} {n}", example.folder),
        })
        .find(|name| parent.join(name).symlink_metadata().is_err())
        .unwrap_or_else(|| example.folder.clone());
    let project = Project::create(parent, &name)?;
    let copied =
        copy_files(example, project.dir()).and_then(|()| set_firmware(example, &project, emu));
    if let Err(error) = copied {
        // The folder is new: `name` did not exist.
        let _ = fs::remove_dir_all(project.dir());
        return Err(error);
    }
    Ok(project)
}

fn cannot_read(path: &Path, error: &std::io::Error) -> Error {
    Error::ExampleUnreadable {
        path: path.to_path_buf(),
        reason: error.to_string(),
    }
}

/// Netlists and their includes go into `cases/`, all other files keep their
/// place. An example with a LoHuWiKa project file keeps its netlists there
/// too: the project file names them.
fn copy_files(example: &Example, project: &Path) -> Result<(), Error> {
    let entries = fs::read_dir(&example.dir).map_err(|e| cannot_read(&example.dir, &e))?;
    let mut paths = Vec::new();
    for entry in entries {
        paths.push(entry.map_err(|e| cannot_read(&example.dir, &e))?.path());
    }
    let has_project = paths
        .iter()
        .any(|path| path.to_string_lossy().ends_with(PROJECT_FILE_END));
    for path in paths {
        let Some(name) = path.file_name() else {
            continue;
        };
        let netlist = path.is_file() && NETLIST_EXTENSIONS.contains(&extension(&path).as_str());
        if netlist {
            copy_netlist(example, &path, project)?;
        }
        if !netlist || has_project {
            copy_tree(&path, &project.join(name))?;
        }
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), Error> {
    if from.is_dir() {
        fs::create_dir_all(to).map_err(|e| Error::cannot_write(to, &e))?;
        for entry in fs::read_dir(from).map_err(|e| cannot_read(from, &e))? {
            let entry = entry.map_err(|e| cannot_read(from, &e))?;
            copy_tree(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    copy_file(from, to)
}

/// Writes a new file: a read-only original does not make a read-only copy.
fn copy_file(from: &Path, to: &Path) -> Result<(), Error> {
    let bytes = fs::read(from).map_err(|e| cannot_read(from, &e))?;
    fs::write(to, bytes).map_err(|e| Error::cannot_write(to, &e))
}

/// Copies a netlist to `cases/`. A file it includes from outside the example
/// (`.include ../../library/...`) goes to `libraries/`, and the line in the
/// copy names it there.
fn copy_netlist(example: &Example, path: &Path, project: &Path) -> Result<(), Error> {
    let to = project
        .join("cases")
        .join(path.file_name().unwrap_or_default());
    let bytes = fs::read(path).map_err(|e| cannot_read(path, &e))?;
    let Ok(text) = String::from_utf8(bytes) else {
        return copy_file(path, &to);
    };
    let mut lines = Vec::new();
    for line in text.split('\n') {
        let outside = outside_include(line)
            .map(|file| (file, example.dir.join(file)))
            .filter(|(_, from)| from.is_file());
        let Some((file, from)) = outside else {
            lines.push(line.to_string());
            continue;
        };
        let name = from.file_name().unwrap_or_default();
        copy_file(&from, &project.join("libraries").join(name))?;
        lines.push(line.replace(file, &format!("../libraries/{}", name.to_string_lossy())));
    }
    fs::write(&to, lines.join("\n")).map_err(|e| Error::cannot_write(&to, &e))
}

/// File of an `.include` or `.lib` line that lies outside the example.
fn outside_include(line: &str) -> Option<&str> {
    let mut words = line.split_whitespace();
    let command = words.next()?.to_ascii_lowercase();
    if ![".include", ".inc", ".lib"].contains(&command.as_str()) {
        return None;
    }
    let file = words.next()?.trim_matches(['"', '\'']);
    file.starts_with("../").then_some(file)
}

fn firmware_tail(known: &Known) -> PathBuf {
    known.firmware.iter().collect()
}

/// Firmware file `tail` of the lohuwika-emu program `emu`: next to the
/// program (package) or in `downloads/` up to two folders above (checkout).
/// Not there: the place in the package as error.
fn packaged_firmware(emu: &Path, tail: &Path) -> Result<PathBuf, PathBuf> {
    let emu = &std::path::absolute(emu).unwrap_or_else(|_| emu.to_path_buf());
    let program = fs::canonicalize(emu).unwrap_or_else(|_| emu.to_path_buf());
    let dir = program.parent().unwrap_or(Path::new(""));
    let checkout = dir.ancestors().take(3).map(|d| d.join("downloads"));
    // The place next to the program as given: no `\\?\` path on Windows.
    let package = emu.parent().unwrap_or(Path::new("")).to_path_buf();
    [package.clone(), dir.to_path_buf()]
        .into_iter()
        .chain(checkout)
        .map(|folder| folder.join(tail))
        .find(|file| file.is_file())
        .ok_or_else(|| package.join(tail))
}

/// Firmware setting of the copy. Without the file in the package it names
/// the place in the package: [`example_firmware`] looks again at each run.
fn set_firmware(example: &Example, project: &Project, emu: Option<&Path>) -> Result<(), Error> {
    let Some(known) = KNOWN.iter().find(|k| k.folder == example.folder) else {
        return Ok(());
    };
    let tail = firmware_tail(known);
    let file = emu.map_or_else(
        || tail.clone(),
        |emu| packaged_firmware(emu, &tail).unwrap_or_else(|expected| expected),
    );
    let firmware = CaseFirmware {
        file,
        target: known.target.to_string(),
        pins: Some(PathBuf::from(known.pins)),
    };
    write_case_firmware(project.dir(), EXAMPLE_CASE, Some(&firmware))
}

/// Firmware of a run: when the file of an example is not there (lohuwika-emu
/// was installed later or moved), the one in the package of `emu` is taken.
/// `STU101`: not there either. Other settings stay as they are.
pub fn example_firmware(firmware: CaseFirmware, emu: Option<&Path>) -> Result<CaseFirmware, Error> {
    let tail = KNOWN
        .iter()
        .map(firmware_tail)
        .find(|tail| firmware.file.ends_with(tail));
    // Without lohuwika-emu the run itself gives `STU080`.
    let (Some(tail), Some(emu), false) = (tail, emu, firmware.file.is_file()) else {
        return Ok(firmware);
    };
    packaged_firmware(emu, &tail)
        .map(|file| CaseFirmware { file, ..firmware })
        .map_err(|file| Error::ExampleFirmwareMissing { file })
}
