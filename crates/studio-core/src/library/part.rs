// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! A part file open in the editor. Edits change only the values in the TOML
//! document; layout, comments and field order stay as in the file.

use std::ffi::OsString;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, Value};

use super::curve::CurveRef;
use crate::Error;

/// Type of a part parameter (`type` in the part file).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamKind {
    Real,
    Integer,
    Boolean,
    Text,
    Choice,
}

/// One form field: a `[[parameters]]` entry. The edited value is its `default`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamField {
    pub name: String,
    pub kind: ParamKind,
    /// `None`: the field has no unit (strings, booleans, choices).
    pub unit: Option<String>,
    /// `description` of the parameter.
    pub help: Option<String>,
    pub min: Option<String>,
    pub max: Option<String>,
    /// Allowed values of a `Choice` field.
    pub choices: Vec<String>,
    /// Feature that switches the parameter on, if any.
    pub feature: Option<String>,
    /// Value as text, as shown in the form.
    pub value: String,
}

impl ParamField {
    /// Allowed range as text: `1 uOhm .. 10 MOhm`, `>= 0`, `<= 5 V`;
    /// `None` without limits.
    pub fn range_text(&self) -> Option<String> {
        match (&self.min, &self.max) {
            (Some(min), Some(max)) => Some(format!("{min} .. {max}")),
            (Some(min), None) => Some(format!(">= {min}")),
            (None, Some(max)) => Some(format!("<= {max}")),
            (None, None) => None,
        }
    }
}

/// `<file>.bak`: the previous version, written by every save.
pub fn backup_path(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(".bak");
    PathBuf::from(name)
}

/// Part ids and parameter names: a lowercase letter, then lowercase letters,
/// digits or `_` (LoHuWiKa `lower_name`).
pub fn validate_part_id(id: &str) -> Result<(), Error> {
    let mut chars = id.chars();
    let ok = chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidPartId { id: id.to_string() })
    }
}

/// A part file open in the editor.
#[derive(Clone, Debug)]
pub struct PartDoc {
    file: PathBuf,
    doc: DocumentMut,
    fields: Vec<ParamField>,
    curves: Vec<CurveRef>,
    /// Text on disk after the last open or save.
    saved: String,
}

impl PartDoc {
    pub fn open(file: &Path) -> Result<Self, Error> {
        let read_error = |reason: String| Error::CannotReadPart {
            path: file.to_path_buf(),
            reason,
        };
        let text = fs::read_to_string(file).map_err(|error| read_error(error.to_string()))?;
        Self::parse(file, &text).map_err(read_error)
    }

    /// Reads `text` as the content of `file` (nothing is read from disk).
    pub fn parse(file: &Path, text: &str) -> Result<Self, String> {
        let doc = text
            .parse::<DocumentMut>()
            .map_err(|error| error.message().to_string())?;
        if doc
            .get("part")
            .and_then(|part| part.get("id"))
            .and_then(Item::as_str)
            .is_none()
        {
            return Err("no [part] table with an id".to_string());
        }
        let fields = read_fields(&doc);
        let curves = read_curves(&doc);
        Ok(Self {
            file: file.to_path_buf(),
            doc,
            fields,
            curves,
            saved: text.to_string(),
        })
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Text of `[part]` key `key`, empty if missing.
    pub fn header(&self, key: &str) -> String {
        self.doc
            .get("part")
            .and_then(|part| part.get(key))
            .and_then(Item::as_str)
            .unwrap_or_default()
            .to_string()
    }

    pub fn id(&self) -> String {
        self.header("id")
    }

    pub fn fields(&self) -> &[ParamField] {
        &self.fields
    }

    pub fn curves(&self) -> &[CurveRef] {
        &self.curves
    }

    /// Sets the value of field `index` from the text typed by the user. Real
    /// and integer fields keep numbers as TOML numbers (as written) and
    /// everything else (`"4.7 kOhm"`) as a string; the checker decides what is
    /// valid.
    pub fn set_value(&mut self, index: usize, text: &str) {
        let Some(field) = self.fields.get_mut(index) else {
            return;
        };
        let Some(table) = self
            .doc
            .get_mut("parameters")
            .and_then(Item::as_array_of_tables_mut)
            .and_then(|tables| tables.get_mut(index))
        else {
            return;
        };
        let mut value = typed_value(field.kind, text);
        if let Some(old) = table.get("default").and_then(Item::as_value) {
            *value.decor_mut() = old.decor().clone();
        }
        table["default"] = Item::Value(value);
        field.value = text.to_string();
    }

    /// Current file content.
    pub fn text(&self) -> String {
        self.doc.to_string()
    }

    pub fn is_modified(&self) -> bool {
        self.text() != self.saved
    }

    /// Lines of each field in [`Self::text`], 1-based: from its
    /// `[[parameters]]` header to the line before the next table header.
    pub fn field_lines(&self) -> Vec<Range<u32>> {
        field_lines(&self.text(), self.fields.len())
    }

    /// Writes the file. The previous version goes to `<file>.bak` first. On
    /// error nothing is written and the edits stay.
    pub fn save(&mut self) -> Result<(), Error> {
        let text = self.text();
        let save_error = |error: std::io::Error| Error::CannotSave {
            path: self.file.clone(),
            reason: error.to_string(),
        };
        if self.file.exists() {
            // Fails early on a read-only file, before a backup is made.
            fs::OpenOptions::new()
                .write(true)
                .open(&self.file)
                .map_err(save_error)?;
            fs::copy(&self.file, backup_path(&self.file)).map_err(save_error)?;
        }
        fs::write(&self.file, &text).map_err(save_error)?;
        self.saved = text;
        Ok(())
    }

    /// File name and data files needed to check a copy of the part elsewhere.
    pub fn check_files(&self) -> (OsString, PathBuf, Vec<String>) {
        let name = self
            .file
            .file_name()
            .map_or_else(|| OsString::from("part.toml"), ToOwned::to_owned);
        let base = self
            .file
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let data = self.curves.iter().map(|curve| curve.file.clone()).collect();
        (name, base, data)
    }
}

fn typed_value(kind: ParamKind, text: &str) -> Value {
    let trimmed = text.trim();
    let parsed = trimmed.parse::<Value>().ok();
    match (kind, parsed) {
        (ParamKind::Real, Some(value @ (Value::Integer(_) | Value::Float(_))))
        | (ParamKind::Integer, Some(value @ Value::Integer(_)))
        | (ParamKind::Boolean, Some(value @ Value::Boolean(_))) => value,
        _ => Value::from(text),
    }
}

/// Text of a value as shown in the form: strings without quotes, numbers and
/// booleans as written.
fn value_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.value().clone(),
        other => {
            let mut bare = other.clone();
            bare.decor_mut().clear();
            bare.to_string()
        }
    }
}

fn read_fields(doc: &DocumentMut) -> Vec<ParamField> {
    let Some(tables) = doc.get("parameters").and_then(Item::as_array_of_tables) else {
        return Vec::new();
    };
    tables
        .iter()
        .map(|table| {
            let text = |key: &str| table.get(key).and_then(Item::as_str).map(str::to_string);
            let fixed = |key: &str| table.get(key).and_then(Item::as_value).map(value_text);
            let kind = match text("type").as_deref() {
                Some("integer") => ParamKind::Integer,
                Some("boolean") => ParamKind::Boolean,
                Some("string") => ParamKind::Text,
                Some("enum") => ParamKind::Choice,
                _ => ParamKind::Real,
            };
            let choices = table
                .get("choices")
                .and_then(Item::as_array)
                .map(|list| {
                    list.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            ParamField {
                name: text("name").unwrap_or_default(),
                kind,
                unit: text("unit").filter(|unit| !unit.is_empty()),
                help: text("description").filter(|help| !help.is_empty()),
                min: fixed("min"),
                max: fixed("max"),
                choices,
                feature: text("feature"),
                value: fixed("default").unwrap_or_default(),
            }
        })
        .collect()
}

fn read_curves(doc: &DocumentMut) -> Vec<CurveRef> {
    let Some(tables) = doc.get("curves").and_then(Item::as_array_of_tables) else {
        return Vec::new();
    };
    tables
        .iter()
        .map(|table| {
            let text = |key: &str| {
                table
                    .get(key)
                    .and_then(Item::as_str)
                    .unwrap_or_default()
                    .to_string()
            };
            CurveRef {
                name: text("name"),
                file: text("file"),
                x: text("x"),
                y: text("y"),
                x_unit: text("x_unit"),
                y_unit: text("y_unit"),
            }
        })
        .collect()
}

/// Line ranges of the first `count` `[[parameters]]` tables of `text`.
fn field_lines(text: &str, count: usize) -> Vec<Range<u32>> {
    let Ok(doc) = toml_edit::Document::parse(text) else {
        return Vec::new();
    };
    let mut headers = Vec::new();
    collect_headers(doc.as_item(), &mut headers);
    headers.sort_unstable();
    let line_of = |offset: usize| {
        let before = text.get(..offset).unwrap_or(text);
        u32::try_from(before.matches('\n').count() + 1).unwrap_or(u32::MAX)
    };
    let total = u32::try_from(text.lines().count() + 1).unwrap_or(u32::MAX);
    let Some(tables) = doc.get("parameters").and_then(Item::as_array_of_tables) else {
        return Vec::new();
    };
    tables
        .iter()
        .take(count)
        .map(|table| {
            let Some(start) = table.span().map(|span| span.start) else {
                return 0..0;
            };
            let end = headers
                .iter()
                .find(|&&header| header > start)
                .map_or(total, |&next| line_of(next));
            line_of(start)..end
        })
        .collect()
}

/// Start offsets of all table headers (`[a]`, `[[b]]`) below `item`.
fn collect_headers(item: &Item, out: &mut Vec<usize>) {
    match item {
        Item::Table(table) => {
            if let Some(span) = table.span() {
                out.push(span.start);
            }
            for (_, child) in table.iter() {
                collect_headers(child, out);
            }
        }
        Item::ArrayOfTables(tables) => {
            for table in tables.iter() {
                if let Some(span) = table.span() {
                    out.push(span.start);
                }
                for (_, child) in table.iter() {
                    collect_headers(child, out);
                }
            }
        }
        Item::None | Item::Value(_) => {}
    }
}
