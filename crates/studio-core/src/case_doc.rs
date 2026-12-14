// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Netlist of a case open in the editor (studio#015): text, undo and redo,
//! save, changes on disk, find. Plain text only: no SPICE parsing here.

use std::fs;
use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::Error;

/// Text of a new case: one comment line, a small RC circuit, `.tran`.
pub const CASE_TEMPLATE: &str = "* New case: describe the circuit here
V1 in 0 PULSE(0 1 0 1u 1u 1m 2m)
R1 in out 1k
C1 out 0 1u
.tran 1u 5m
.end
";

/// File name of a new case without extension; `-2`, `-3`, ... when taken.
pub const NEW_CASE_STEM: &str = "new-case";

/// Extension of new cases.
pub const CASE_EXTENSION: &str = "cir";

/// Most undo steps kept.
pub const UNDO_MAX: usize = 1000;

/// Modification time and size of the file, to notice changes by others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DiskStamp {
    modified: Option<SystemTime>,
    len: u64,
}

fn stamp(path: &Path) -> Option<DiskStamp> {
    fs::metadata(path).ok().map(|meta| DiskStamp {
        modified: meta.modified().ok(),
        len: meta.len(),
    })
}

fn read(path: &Path) -> Result<String, Error> {
    fs::read(path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|error| Error::CannotReadCase {
            path: path.to_path_buf(),
            reason: error.to_string(),
        })
}

/// One case netlist in the editor.
#[derive(Clone, Debug)]
pub struct CaseDoc {
    path: PathBuf,
    text: String,
    /// Text as it was on disk at the last open, save, reload or "keep".
    saved: String,
    undo: Vec<String>,
    redo: Vec<String>,
    stamp: Option<DiskStamp>,
    /// File changed on disk and differs from `saved`: ask the user.
    conflict: bool,
}

impl CaseDoc {
    /// Reads `path`. Error `STU132` if it cannot be read.
    pub fn open(path: &Path) -> Result<Self, Error> {
        let text = read(path)?;
        Ok(Self {
            path: path.to_path_buf(),
            saved: text.clone(),
            text,
            undo: Vec::new(),
            redo: Vec::new(),
            stamp: stamp(path),
            conflict: false,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Text differs from the file as last read or written.
    pub fn is_modified(&self) -> bool {
        self.text != self.saved
    }

    pub const fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub const fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// New text from the editor; one undo step. Same text: no step.
    pub fn edit(&mut self, text: String) {
        if text == self.text {
            return;
        }
        let old = std::mem::replace(&mut self.text, text);
        self.undo.push(old);
        if self.undo.len() > UNDO_MAX {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Back one step. False if there is none.
    pub fn undo(&mut self) -> bool {
        let Some(old) = self.undo.pop() else {
            return false;
        };
        self.redo.push(std::mem::replace(&mut self.text, old));
        true
    }

    /// Forward one undone step. False if there is none.
    pub fn redo(&mut self) -> bool {
        let Some(new) = self.redo.pop() else {
            return false;
        };
        self.undo.push(std::mem::replace(&mut self.text, new));
        true
    }

    /// Writes the text to the file. Error `STU131`; the text stays as it is.
    pub fn save(&mut self) -> Result<(), Error> {
        fs::write(&self.path, &self.text).map_err(|error| Error::CannotSaveCase {
            path: self.path.clone(),
            reason: error.to_string(),
        })?;
        self.saved = self.text.clone();
        self.stamp = stamp(&self.path);
        self.conflict = false;
        Ok(())
    }

    /// Looks at the file on disk. True while it changed since the last read
    /// or write and differs from that state (`STU130`, see
    /// [`Self::conflict`]). A missing file is no change: saving writes it again.
    pub fn check_disk(&mut self) -> bool {
        if self.conflict {
            return true;
        }
        let now = stamp(&self.path);
        if now.is_none() || now == self.stamp {
            return false;
        }
        match read(&self.path) {
            Ok(text) if text == self.saved => self.stamp = now,
            Ok(_) => self.conflict = true,
            Err(_) => {}
        }
        self.conflict
    }

    /// `STU130` while the file changed on disk and the user has not chosen.
    pub fn conflict(&self) -> Option<Error> {
        self.conflict.then(|| Error::CaseChangedOnDisk {
            path: self.path.clone(),
        })
    }

    /// Takes the text on disk; the editor text before is one undo step.
    /// Error `STU132`: nothing changes.
    pub fn reload(&mut self) -> Result<(), Error> {
        let now = stamp(&self.path);
        let text = read(&self.path)?;
        self.edit(text.clone());
        self.saved = text;
        self.stamp = now;
        self.conflict = false;
        Ok(())
    }

    /// Keeps the editor text; it now counts as changed against the file on
    /// disk (`*`) until saved. Asks again only after the next change on disk.
    pub fn keep_mine(&mut self) {
        let now = stamp(&self.path);
        if let Ok(text) = read(&self.path) {
            self.saved = text;
        }
        self.stamp = now;
        self.conflict = false;
    }

    /// Next place of `needle` at or after byte `from`, from the start again
    /// after the end. ASCII case is ignored (SPICE ignores it too).
    pub fn find(&self, needle: &str, from: usize) -> Option<Range<usize>> {
        find(&self.text, needle, from)
    }

    /// Number of lines; an empty text has 1.
    pub fn line_count(&self) -> usize {
        line_count(&self.text)
    }
}

/// Number of lines of `text`; an empty text has 1, a final line end adds none.
pub fn line_count(text: &str) -> usize {
    let lines = text.lines().count();
    lines.max(1)
}

/// 1-based line of byte `offset` in `text`.
pub fn line_of(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.as_bytes()[..end]
        .iter()
        .filter(|b| **b == b'\n')
        .count()
        + 1
}

/// Bytes of 1-based `line` in `text`, without the line end. `None` beyond
/// the end.
pub fn line_range(text: &str, line: usize) -> Option<Range<usize>> {
    if line == 0 || line > line_count(text) {
        return None;
    }
    let mut start = 0;
    for (index, part) in text.split('\n').enumerate() {
        if index + 1 == line {
            let content = part.strip_suffix('\r').unwrap_or(part);
            return Some(start..start + content.len());
        }
        start += part.len() + 1;
    }
    None
}

/// See [`CaseDoc::find`].
pub fn find(text: &str, needle: &str, from: usize) -> Option<Range<usize>> {
    if needle.is_empty() {
        return None;
    }
    let hay = text.to_ascii_lowercase();
    let needle = needle.to_ascii_lowercase();
    let from = (from..=hay.len())
        .find(|i| hay.is_char_boundary(*i))
        .unwrap_or(hay.len());
    hay[from..]
        .find(&needle)
        .map(|i| i + from)
        .or_else(|| hay.find(&needle))
        .map(|start| start..start + needle.len())
}

/// Creates a new case from [`CASE_TEMPLATE`] in `cases_dir` and returns its
/// path. Never overwrites a file. Error `STU014`.
pub fn new_case(cases_dir: &Path) -> Result<PathBuf, Error> {
    for n in 1_u32..1000 {
        let name = if n == 1 {
            format!("{NEW_CASE_STEM}.{CASE_EXTENSION}")
        } else {
            format!("{NEW_CASE_STEM}-{n}.{CASE_EXTENSION}")
        };
        let path = cases_dir.join(name);
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path);
        match file {
            Ok(mut file) => {
                return io::Write::write_all(&mut file, CASE_TEMPLATE.as_bytes())
                    .map(|()| path.clone())
                    .map_err(|error| {
                        let _ = fs::remove_file(&path);
                        Error::cannot_write(&path, &error)
                    });
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(Error::cannot_write(&path, &error)),
        }
    }
    Err(Error::CannotWrite {
        path: cases_dir.to_path_buf(),
        reason: "no free case name".to_string(),
    })
}
