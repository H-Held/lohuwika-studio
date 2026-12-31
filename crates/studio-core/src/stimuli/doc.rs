// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! The project file `<name>.lohuwika.toml` open in the device and stimulus
//! editor. Edits change only the keys they name, in the TOML document; all
//! other bytes (comments, order, unknown keys, `[[tests]]`, `[report]`) stay.

use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::{
    Array, ArrayOfTables, DocumentMut, InlineTable, Item, Table, TableLike, Value, value,
};

use crate::Error;

/// Device keys the editor shows and changes.
pub const DEVICE_KEYS: [&str; 6] = ["name", "part", "nodes", "params", "features", "stimulus"];

/// One `[[devices]]` entry, values as text (strings without quotes).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Device {
    pub name: String,
    pub part: String,
    /// Pin -> node, in file order.
    pub nodes: Vec<(String, String)>,
    pub params: Vec<(String, String)>,
    pub features: Vec<(String, bool)>,
    /// Drive -> `<mode> <arguments>`.
    pub stimulus: Vec<(String, String)>,
}

/// Form of a `[[sweep]]` entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SweepKind {
    /// `values = [...]`
    List,
    /// `start`, `stop`, `step`
    #[default]
    Linear,
    /// `start`, `stop`, `per_decade`
    Decade,
    /// `start`, `stop`, `per_octave`
    Octave,
}

impl SweepKind {
    pub const ALL: [Self; 4] = [Self::List, Self::Linear, Self::Decade, Self::Octave];

    /// Label in the form.
    pub const fn label(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Linear => "linear",
            Self::Decade => "per decade",
            Self::Octave => "per octave",
        }
    }

    /// Key of the step count or size; `None` for a list.
    pub const fn step_key(self) -> Option<&'static str> {
        match self {
            Self::List => None,
            Self::Linear => Some("step"),
            Self::Decade => Some("per_decade"),
            Self::Octave => Some("per_octave"),
        }
    }
}

/// Keys of a sweep entry that the form writes.
const SWEEP_FORM_KEYS: [&str; 6] = [
    "values",
    "start",
    "stop",
    "step",
    "per_decade",
    "per_octave",
];

/// One `[[sweep]]` entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sweep {
    pub param: String,
    pub kind: SweepKind,
    /// `values` of a list.
    pub values: Vec<String>,
    pub start: String,
    pub stop: String,
    /// Value of `step`, `per_decade` or `per_octave`.
    pub step: String,
}

impl Sweep {
    /// `values` as one line of the form (studio#050): separated by spaces;
    /// a value with a space, a control character, a quote or no text is a
    /// TOML basic string in quotes (`"1 k"`), so it stays one value. Escapes:
    /// see `basic_string` (studio#056).
    pub fn values_text(&self) -> String {
        self.values
            .iter()
            .map(|text| {
                if text.is_empty()
                    || text.contains(|c: char| c.is_whitespace() || c.is_control() || c == '"')
                {
                    basic_string(text)
                } else {
                    text.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Sets `values` from a line of [`Self::values_text`]: words separated by
    /// spaces; text in quotes (TOML string) is one value. A quote without
    /// its end takes the rest of the line.
    pub fn set_values_text(&mut self, text: &str) {
        self.values = list_words(text);
    }
}

/// `text` as a TOML basic string in quotes: `\` and `"` escaped, line
/// break, tab and carriage return as `\n`, `\t`, `\r`, other control
/// characters as `\uXXXX`. So the line has no control character and reads
/// back to the same text (studio#056).
fn basic_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Words of `text` for [`Sweep::set_values_text`].
fn list_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        if let Some(inner) = rest.strip_prefix('"') {
            // End: the first quote not escaped by a backslash.
            let mut escaped = false;
            let end = inner.char_indices().find_map(|(at, c)| {
                let end = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                end.then_some(at)
            });
            let (quoted, after) = match end {
                Some(at) => (&inner[..at], &inner[at + 1..]),
                None => (inner, ""),
            };
            let word = match format!("\"{quoted}\"").parse::<Value>() {
                Ok(Value::String(s)) => s.value().clone(),
                _ => quoted.to_string(),
            };
            words.push(word);
            rest = after;
        } else {
            let end = rest
                .find(|c: char| c.is_whitespace() || c == '"')
                .unwrap_or(rest.len());
            words.push(rest[..end].to_string());
            rest = &rest[end..];
        }
        rest = rest.trim_start();
    }
    words
}

/// Target of a tolerance item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TolTarget {
    /// An R, C or L of the netlist by name.
    #[default]
    Element,
    /// All elements of a type: `r`, `c` or `l`.
    Type,
    /// `<device>.<parameter>` (LoHuWiKa refuses it for now: E1545).
    Param,
}

impl TolTarget {
    pub const ALL: [Self; 3] = [Self::Element, Self::Type, Self::Param];

    /// Key in the project file.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Element => "element",
            Self::Type => "type",
            Self::Param => "param",
        }
    }
}

/// One `items` entry of `[tolerance]`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TolItem {
    pub target: TolTarget,
    pub name: String,
    pub percent: String,
    /// Empty: the default (`uniform`).
    pub dist: String,
}

/// `[tolerance]`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tolerance {
    /// `n`, Monte Carlo runs; empty: not set.
    pub runs: String,
    pub seed: String,
    pub worst_case: bool,
    pub items: Vec<TolItem>,
}

/// The project file in the editor.
#[derive(Clone, Debug)]
pub struct ProjectDoc {
    file: PathBuf,
    doc: DocumentMut,
    /// Text as read or last saved.
    saved: String,
}

impl ProjectDoc {
    /// Reads `file`. A TOML syntax error is `STU200` with line and column.
    pub fn open(file: &Path) -> Result<Self, Error> {
        let text = fs::read_to_string(file).map_err(|error| Error::ProjectFileUnreadable {
            path: file.to_path_buf(),
            reason: error.to_string(),
        })?;
        Self::parse(file, &text)
    }

    /// Parses `text` as the content of `file`.
    pub fn parse(file: &Path, text: &str) -> Result<Self, Error> {
        let doc = text.parse::<DocumentMut>().map_err(|error| {
            let (line, col) = error
                .span()
                .map_or((1, 1), |span| line_col(text, span.start));
            Error::ProjectFileSyntax {
                path: file.to_path_buf(),
                line,
                col,
                reason: error.message().trim().to_string(),
            }
        })?;
        Ok(Self {
            file: file.to_path_buf(),
            doc,
            saved: text.to_string(),
        })
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Current text of the file as it would be saved.
    pub fn text(&self) -> String {
        self.doc.to_string()
    }

    pub fn is_modified(&self) -> bool {
        self.text() != self.saved
    }

    /// Text as read or last saved.
    pub fn saved_text(&self) -> &str {
        &self.saved
    }

    /// Writes the file. Refuses (`STU205`) when the file on disk is no longer
    /// the text that was read. The previous version goes to `<file>.bak`.
    pub fn save(&mut self) -> Result<(), Error> {
        let save_error = |error: std::io::Error| Error::CannotSaveProjectFile {
            path: self.file.clone(),
            reason: error.to_string(),
        };
        let on_disk = fs::read_to_string(&self.file).map_err(save_error)?;
        if on_disk != self.saved {
            return Err(Error::ProjectFileChanged {
                path: self.file.clone(),
            });
        }
        let text = self.text();
        // Fails early on a read-only file, before a backup is made.
        fs::OpenOptions::new()
            .write(true)
            .open(&self.file)
            .map_err(save_error)?;
        fs::copy(&self.file, crate::backup_path(&self.file)).map_err(save_error)?;
        fs::write(&self.file, &text).map_err(save_error)?;
        self.saved = text;
        Ok(())
    }

    /// `netlist` of the file, if it is a string.
    pub fn netlist(&self) -> Option<String> {
        self.doc
            .get("netlist")
            .and_then(Item::as_str)
            .map(str::to_string)
    }

    // ----- devices -----

    /// All `[[devices]]` entries in file order. Another form of `devices`
    /// gives no entries (LoHuWiKa reports it: E1501).
    pub fn devices(&self) -> Vec<Device> {
        let Some(list) = self.doc.get("devices").and_then(Item::as_array_of_tables) else {
            return Vec::new();
        };
        list.iter().map(read_device).collect()
    }

    fn device_mut(&mut self, index: usize) -> Option<&mut Table> {
        self.entry_mut("devices", index)
    }

    /// Entry `index` of the array of tables `key`.
    fn entry_mut(&mut self, key: &str, index: usize) -> Option<&mut Table> {
        self.doc
            .get_mut(key)
            .and_then(Item::as_array_of_tables_mut)
            .and_then(|list| list.get_mut(index))
    }

    /// Removes entry `index` of the array of tables `key`; the key goes with
    /// the last entry.
    fn remove_entry(&mut self, key: &str, index: usize) {
        let empty = match self.doc.get_mut(key).and_then(Item::as_array_of_tables_mut) {
            Some(list) if index < list.len() => {
                list.remove(index);
                list.is_empty()
            }
            _ => return,
        };
        if empty {
            self.doc.remove(key);
        }
    }

    /// Adds a device at the end with `name`, `part` and every pin in `nodes`
    /// with an empty node, to be filled in.
    pub fn add_device(&mut self, name: &str, part: &str, pins: &[String]) -> Result<(), Error> {
        let list = self.array_of_tables("devices")?;
        let mut table = Table::new();
        table.insert("name", value(name));
        table.insert("part", value(part));
        let mut nodes = InlineTable::new();
        for pin in pins {
            nodes.insert(pin, Value::from(""));
        }
        table.insert("nodes", value(nodes));
        list.push(table);
        Ok(())
    }

    /// Removes device `index`. Its stimuli go with it.
    pub fn remove_device(&mut self, index: usize) {
        self.remove_entry("devices", index);
    }

    /// Sets `name` or `part` of device `index`.
    pub fn set_device_text(&mut self, index: usize, key: &str, text: &str) {
        if let Some(table) = self.device_mut(index) {
            set_value(table, key, Value::from(text));
        }
    }

    /// Sets the node of `pin`.
    pub fn set_node(&mut self, index: usize, pin: &str, node: &str) {
        self.set_in_device_table(index, "nodes", pin, Some(Value::from(node)));
    }

    /// Sets parameter `name`: a number or boolean as such, other text as a
    /// string (quantity `"2 m"`, expression `"{x}"`, word of an enum).
    pub fn set_param(&mut self, index: usize, name: &str, text: &str) {
        self.set_in_device_table(index, "params", name, Some(typed_value(text)));
    }

    pub fn remove_param(&mut self, index: usize, name: &str) {
        self.set_in_device_table(index, "params", name, None);
    }

    pub fn set_feature(&mut self, index: usize, name: &str, on: bool) {
        self.set_in_device_table(index, "features", name, Some(Value::from(on)));
    }

    pub fn remove_feature(&mut self, index: usize, name: &str) {
        self.set_in_device_table(index, "features", name, None);
    }

    /// Sets the stimulus of `drive`: `<mode> <arguments>`.
    pub fn set_stimulus(&mut self, index: usize, drive: &str, text: &str) {
        self.set_in_device_table(index, "stimulus", drive, Some(Value::from(text)));
    }

    /// Removes the stimulus of `drive`: the drive has its default again.
    pub fn remove_stimulus(&mut self, index: usize, drive: &str) {
        self.set_in_device_table(index, "stimulus", drive, None);
    }

    /// Sets (`Some`) or removes (`None`) `key` in the table `table` of device
    /// `index`. A new table is an inline table; an emptied one goes away.
    fn set_in_device_table(&mut self, index: usize, table: &str, key: &str, new: Option<Value>) {
        let Some(device) = self.device_mut(index) else {
            return;
        };
        if device.get(table).is_none() {
            if new.is_none() {
                return;
            }
            device.insert(table, value(InlineTable::new()));
        }
        let Some(inner) = device.get_mut(table).and_then(Item::as_table_like_mut) else {
            return;
        };
        match new {
            Some(new) => set_value(inner, key, new),
            None => {
                inner.remove(key);
                if inner.is_empty() {
                    device.remove(table);
                }
            }
        }
        if let Some(inline) = device.get_mut(table).and_then(Item::as_inline_table_mut) {
            tidy_inline(inline);
        }
    }

    // ----- sweep -----

    /// All `[[sweep]]` entries.
    pub fn sweeps(&self) -> Vec<Sweep> {
        let Some(list) = self.doc.get("sweep").and_then(Item::as_array_of_tables) else {
            return Vec::new();
        };
        list.iter().map(read_sweep).collect()
    }

    /// Adds `sweep` at the end.
    pub fn add_sweep(&mut self, sweep: &Sweep) -> Result<(), Error> {
        let list = self.array_of_tables("sweep")?;
        let mut table = Table::new();
        write_sweep(&mut table, sweep);
        list.push(table);
        Ok(())
    }

    /// Writes `sweep` into entry `index`. Keys of the other forms go away;
    /// unknown keys stay.
    pub fn set_sweep(&mut self, index: usize, sweep: &Sweep) {
        if let Some(table) = self.entry_mut("sweep", index) {
            write_sweep(table, sweep);
        }
    }

    pub fn remove_sweep(&mut self, index: usize) {
        self.remove_entry("sweep", index);
    }

    // ----- tolerance -----

    /// `[tolerance]`; `None` without it.
    pub fn tolerance(&self) -> Option<Tolerance> {
        let table = self.doc.get("tolerance")?.as_table_like()?;
        let text = |key: &str| table.get(key).and_then(Item::as_value).map(value_text);
        let items = table
            .get("items")
            .and_then(Item::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_inline_table)
                    .map(read_tol_item)
                    .collect()
            })
            .unwrap_or_default();
        Some(Tolerance {
            runs: text("n").unwrap_or_default(),
            seed: text("seed").unwrap_or_default(),
            worst_case: table.get("wc").and_then(Item::as_bool).unwrap_or_default(),
            items,
        })
    }

    /// Writes `n`, `seed`, `wc` and the items of `tolerance`. Empty text
    /// removes a key; `wc` is written only when true. Items are changed in
    /// place, so their unknown keys stay.
    ///
    /// `[tolerance]` or its `items` in a form the editor does not write
    /// (`[[tolerance.items]]`, an inline table, an entry that is no inline
    /// table): `STU206`, and nothing is written (studio#048).
    pub fn set_tolerance(&mut self, tolerance: &Tolerance) -> Result<(), Error> {
        self.check_tolerance_form()?;
        if self.doc.get("tolerance").is_none() {
            self.doc.insert("tolerance", Item::Table(Table::new()));
        }
        let table = self
            .doc
            .get_mut("tolerance")
            .and_then(Item::as_table_like_mut)
            .ok_or_else(|| form_error("tolerance"))?;
        set_or_remove(table, "n", &tolerance.runs);
        set_or_remove(table, "seed", &tolerance.seed);
        if tolerance.worst_case {
            set_value(table, "wc", Value::from(true));
        } else {
            table.remove("wc");
        }
        if tolerance.items.is_empty() {
            table.remove("items");
            return Ok(());
        }
        if table.get("items").is_none() {
            table.insert("items", value(Array::new()));
        }
        let items = table
            .get_mut("items")
            .and_then(Item::as_array_mut)
            .ok_or_else(|| form_error("tolerance.items"))?;
        while items.len() > tolerance.items.len() {
            items.remove(items.len() - 1);
        }
        for (j, item) in tolerance.items.iter().enumerate() {
            if j >= items.len() {
                items.push(InlineTable::new());
            }
            if let Some(table) = items.get_mut(j).and_then(Value::as_inline_table_mut) {
                write_tol_item(table, item);
            }
        }
        // One item per line, as in the LoHuWiKa docs.
        for item in items.iter_mut() {
            item.decor_mut().set_prefix("\n  ");
            item.decor_mut().set_suffix("");
        }
        items.set_trailing("\n");
        items.set_trailing_comma(true);
        Ok(())
    }

    /// `Ok` when `[tolerance]` is missing, or a table whose `items` is
    /// missing or an array of inline tables.
    fn check_tolerance_form(&self) -> Result<(), Error> {
        let Some(item) = self.doc.get("tolerance") else {
            return Ok(());
        };
        let Some(table) = item.as_table_like() else {
            return Err(form_error("tolerance"));
        };
        match table.get("items") {
            None => Ok(()),
            Some(items) => match items.as_array() {
                Some(list) if list.iter().all(|v| v.as_inline_table().is_some()) => Ok(()),
                _ => Err(form_error("tolerance.items")),
            },
        }
    }

    pub fn remove_tolerance(&mut self) {
        self.doc.remove("tolerance");
    }

    /// The array of tables `key`, made when missing. Another form: `STU206`.
    fn array_of_tables(&mut self, key: &str) -> Result<&mut ArrayOfTables, Error> {
        if self.doc.get(key).is_none() {
            self.doc
                .insert(key, Item::ArrayOfTables(ArrayOfTables::new()));
        }
        self.doc
            .get_mut(key)
            .and_then(Item::as_array_of_tables_mut)
            .ok_or_else(|| form_error(key))
    }
}

/// `STU206`: `key` has a form the editor does not change.
fn form_error(key: &str) -> Error {
    Error::ProjectFileForm {
        key: key.to_string(),
    }
}

/// 1-based line and column (in characters) of byte `offset` in `text`.
fn line_col(text: &str, offset: usize) -> (usize, usize) {
    let before = text.get(..offset).unwrap_or(text);
    let line = before.matches('\n').count() + 1;
    let start = before.rfind('\n').map_or(0, |at| at + 1);
    let col = before.get(start..).map_or(0, |rest| rest.chars().count()) + 1;
    (line, col)
}

/// TOML value for form text: numbers and booleans as such, else a string.
pub fn typed_value(text: &str) -> Value {
    let trimmed = text.trim();
    match trimmed.parse::<Value>() {
        Ok(Value::Integer(n)) => Value::from(*n.value()),
        Ok(Value::Float(x)) if x.value().is_finite() => Value::from(*x.value()),
        Ok(Value::Boolean(b)) => Value::from(*b.value()),
        Ok(Value::String(s)) => Value::from(s.value().as_str()),
        _ => Value::from(trimmed),
    }
}

/// Value as form text: a string without quotes, others as written.
pub fn value_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.value().clone(),
        other => {
            let mut bare = other.clone();
            bare.decor_mut().clear();
            bare.to_string()
        }
    }
}

/// Sets `key`, keeping the spaces and comments around an old value.
fn set_value(table: &mut dyn TableLike, key: &str, mut new: Value) {
    if let Some(old) = table.get(key).and_then(Item::as_value) {
        *new.decor_mut() = old.decor().clone();
    }
    table.insert(key, Item::Value(new));
}

fn set_or_remove(table: &mut dyn TableLike, key: &str, text: &str) {
    if text.trim().is_empty() {
        table.remove(key);
    } else {
        set_value(table, key, typed_value(text));
    }
}

/// `{ a = 1, b = 2 }`: a space after `{`, after each comma and before `}`.
fn tidy_inline(table: &mut InlineTable) {
    let count = table.len();
    for (n, (mut key, item)) in table.iter_mut().enumerate() {
        if key.leaf_decor().prefix().is_none() {
            key.leaf_decor_mut().set_prefix(" ");
            key.leaf_decor_mut().set_suffix(" ");
        }
        if item.decor().prefix().is_none() {
            item.decor_mut().set_prefix(" ");
        }
        if n + 1 == count {
            if item.decor().suffix().is_none_or(|s| s.as_str() == Some("")) {
                item.decor_mut().set_suffix(" ");
            }
        } else if item
            .decor()
            .suffix()
            .is_some_and(|s| s.as_str() == Some(" "))
        {
            // An old last value gets a comma after it now.
            item.decor_mut().set_suffix("");
        }
    }
}

fn pairs(table: &Table, key: &str) -> Vec<(String, String)> {
    table
        .get(key)
        .and_then(Item::as_table_like)
        .map(|inner| {
            inner
                .iter()
                .map(|(k, item)| {
                    (
                        k.to_string(),
                        item.as_value().map(value_text).unwrap_or_default(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Form text of the value at `key`; empty when missing or not a value.
fn text_at(table: &Table, key: &str) -> String {
    table
        .get(key)
        .and_then(Item::as_value)
        .map(value_text)
        .unwrap_or_default()
}

fn read_device(table: &Table) -> Device {
    let text = |key: &str| text_at(table, key);
    let features = table
        .get("features")
        .and_then(Item::as_table_like)
        .map(|inner| {
            inner
                .iter()
                .map(|(k, item)| (k.to_string(), item.as_bool().unwrap_or_default()))
                .collect()
        })
        .unwrap_or_default();
    Device {
        name: text("name"),
        part: text("part"),
        nodes: pairs(table, "nodes"),
        params: pairs(table, "params"),
        features,
        stimulus: pairs(table, "stimulus"),
    }
}

fn read_sweep(table: &Table) -> Sweep {
    let text = |key: &str| text_at(table, key);
    let kind = if table.contains_key("values") {
        SweepKind::List
    } else if table.contains_key("per_decade") {
        SweepKind::Decade
    } else if table.contains_key("per_octave") {
        SweepKind::Octave
    } else {
        SweepKind::Linear
    };
    let values = table
        .get("values")
        .and_then(Item::as_array)
        .map(|list| list.iter().map(value_text).collect())
        .unwrap_or_default();
    Sweep {
        param: text("param"),
        kind,
        values,
        start: text("start"),
        stop: text("stop"),
        step: kind.step_key().map(text).unwrap_or_default(),
    }
}

fn write_sweep(table: &mut Table, sweep: &Sweep) {
    set_value(table, "param", Value::from(sweep.param.as_str()));
    let mut keep: Vec<&str> = Vec::new();
    match sweep.kind.step_key() {
        None => {
            let mut list = Array::new();
            for text in &sweep.values {
                list.push(typed_value(text));
            }
            set_value(table, "values", Value::Array(list));
            keep.push("values");
        }
        Some(step) => {
            set_value(table, "start", typed_value(&sweep.start));
            set_value(table, "stop", typed_value(&sweep.stop));
            set_value(table, step, typed_value(&sweep.step));
            keep.extend(["start", "stop", step]);
        }
    }
    for key in SWEEP_FORM_KEYS {
        if !keep.contains(&key) {
            table.remove(key);
        }
    }
}

fn read_tol_item(table: &InlineTable) -> TolItem {
    let text = |key: &str| table.get(key).map(value_text).unwrap_or_default();
    let target = TolTarget::ALL
        .into_iter()
        .find(|target| table.contains_key(target.key()))
        .unwrap_or_default();
    TolItem {
        target,
        name: text(target.key()),
        percent: text("percent"),
        dist: text("dist"),
    }
}

fn write_tol_item(table: &mut InlineTable, item: &TolItem) {
    for target in TolTarget::ALL {
        if target != item.target {
            table.remove(target.key());
        }
    }
    // Target first in a new item, as in the docs.
    set_value(table, item.target.key(), Value::from(item.name.as_str()));
    set_or_remove(table, "percent", &item.percent);
    set_or_remove(table, "dist", &item.dist);
    tidy_inline(table);
}
