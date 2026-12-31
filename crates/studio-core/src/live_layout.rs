// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Layout lines of `lohuwika live` (studio#041): one table per check with
//! the values that changed, and the errors of a board state. Studio checks
//! nothing itself. Interface: LoHuWiKa `docs/api/live.md` (LoHuWiKa#113).

use std::time::Duration;

use serde_json::Value;

use crate::live::short_number;

/// How long changed values stay highlighted.
pub const HIGHLIGHT_TIME: Duration = Duration::from_secs(2);

/// One entry of `changed`: a value that differs from the last `layout` line
/// of its check. The texts are ready to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutChange {
    /// Entry, such as `C5:U5`.
    pub name: String,
    /// Place in the result of the check, such as `distance_mm`.
    pub key: String,
    /// `-`: not there.
    pub before: String,
    pub after: String,
    /// `better`, `worse`, `same`; empty without one.
    pub trend: String,
}

/// The last `layout` line of one check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutCheck {
    pub check: String,
    /// Totals as text: `bad 0  findings 0  good 1  ok 0`.
    pub summary: String,
    pub changed: Vec<LayoutChange>,
    pub board_rev: Option<u64>,
    /// Number of the line in its stream: another one is a new result.
    pub line: u64,
}

/// An `error` line: something of a board state failed, the program goes on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveProblem {
    pub code: String,
    pub text: String,
    pub reason: Option<String>,
    /// The check that failed; `None`: the whole state.
    pub check: Option<String>,
}

impl LiveProblem {
    /// `error <code>: <text> (<reason>)`, with the check before the text.
    pub fn status_line(&self) -> String {
        let check = self
            .check
            .as_ref()
            .map_or_else(String::new, |check| format!("{check}: "));
        let reason = self
            .reason
            .as_ref()
            .map_or_else(String::new, |reason| format!(" ({reason})"));
        format!("error {}: {check}{}{reason}", self.code, self.text)
    }
}

/// A JSON value in full.
fn full(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => "-".to_string(),
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
    }
}

/// As [`full`], numbers with 4 significant digits.
fn short(value: Option<&Value>) -> String {
    match value.and_then(Value::as_f64) {
        Some(number) => short_number(Some(number)),
        None => full(value),
    }
}

fn text(object: &Value, key: &str) -> Option<String> {
    object.get(key)?.as_str().map(str::to_string)
}

fn change(entry: &Value) -> Option<LayoutChange> {
    let (old, new) = (entry.get("before"), entry.get("after"));
    let (mut before, mut after) = (short(old), short(new));
    if before == after {
        // Differs only behind the 4th digit.
        (before, after) = (full(old), full(new));
    }
    Some(LayoutChange {
        name: text(entry, "name")?,
        key: text(entry, "key")?,
        before,
        after,
        trend: text(entry, "trend").unwrap_or_default(),
    })
}

/// Reads a `layout` line; `None` without `check`, `summary` or `changed`: an
/// incomplete line must not replace a table.
pub(crate) fn layout_check(object: &Value) -> Option<LayoutCheck> {
    let totals = object.get("summary")?.as_object()?;
    let summary: Vec<String> = totals
        .iter()
        .map(|(name, value)| format!("{name} {}", short(Some(value))))
        .collect();
    let changed = object.get("changed")?.as_array()?;
    Some(LayoutCheck {
        check: text(object, "check")?,
        summary: summary.join("  "),
        changed: changed.iter().filter_map(change).collect(),
        board_rev: None,
        line: 0,
    })
}

/// Reads an `error` line; `None` without a code.
pub(crate) fn problem(object: &Value) -> Option<LiveProblem> {
    Some(LiveProblem {
        code: text(object, "code")?,
        text: text(object, "text").unwrap_or_default(),
        reason: text(object, "reason"),
        check: text(object, "check"),
    })
}
