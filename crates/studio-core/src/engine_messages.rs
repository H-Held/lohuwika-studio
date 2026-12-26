// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Line numbers in LoHuWiKa messages (studio#015). Errors come only from
//! LoHuWiKa; Studio reads only the line number of each standard error line,
//! never the netlist itself.
//!
//! Two forms, both written by `lohuwika run`:
//! - `<netlist>:<n>: error ...` (location of an import diagnostic)
//! - `... line <n> ...`, for example `error E1002: .meas x: bad (line 7)`

use std::path::Path;

/// One line of LoHuWiKa's standard error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineMessage {
    /// The line as LoHuWiKa wrote it, without the line end.
    pub text: String,
    /// 1-based netlist line the message names, if any.
    pub line: Option<usize>,
}

/// Leading decimal number of `text` and the rest after it.
fn leading_number(text: &str) -> Option<(usize, &str)> {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let number = text[..end].parse().ok().filter(|n| *n > 0)?;
    Some((number, &text[end..]))
}

/// File name of `path` as text. Splits at `/` and `\` on every OS, so a
/// Windows path gives the same name on Linux (studio#036).
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Length of a leading Windows drive such as `C:\` or `C:/`, else 0.
fn drive_len(text: &str) -> usize {
    match text.as_bytes() {
        [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic() => 2,
        _ => 0,
    }
}

/// `message` starts with a location `<file>:<n>:` of any file. The colon of a
/// drive letter is part of the file.
fn has_location(message: &str) -> bool {
    let drive = drive_len(message);
    message[drive..]
        .split_once(':')
        .and_then(|(_, rest)| leading_number(rest))
        .is_some_and(|(_, rest)| rest.starts_with(':'))
}

/// `<n>` of a leading `<case>:<n>:`. The case is matched by its full path as
/// Studio passes it to LoHuWiKa, or by its file name.
fn location_line(message: &str, case: &Path) -> Option<usize> {
    let full = case.display().to_string();
    let name = file_name(&full);
    [full.as_str(), name]
        .into_iter()
        .filter(|prefix| !prefix.is_empty())
        .find_map(|prefix| {
            let rest = message.strip_prefix(prefix)?.strip_prefix(':')?;
            let (line, rest) = leading_number(rest)?;
            rest.starts_with(':').then_some(line)
        })
}

/// `<n>` of the first `line <n>` that starts a word.
fn line_word(message: &str) -> Option<usize> {
    message.match_indices("line ").find_map(|(start, word)| {
        let word_start = message[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric() && c != '_');
        if !word_start {
            return None;
        }
        leading_number(&message[start + word.len()..]).map(|(line, _)| line)
    })
}

/// Netlist line named in `message` for the case file `case`, if any.
/// A location of another file (an included one) gives `None`.
pub fn line_number(message: &str, case: &Path) -> Option<usize> {
    location_line(message, case).or_else(|| {
        if has_location(message) {
            None
        } else {
            line_word(message)
        }
    })
}

/// Messages of LoHuWiKa's standard error `stderr` for `case`. `all`: every
/// non-empty line (failed run); else only lines that name a line (warnings
/// of a finished run).
pub fn line_messages(stderr: &str, case: &Path, all: bool) -> Vec<LineMessage> {
    stderr
        .lines()
        .map(str::trim_end)
        .filter(|text| !text.is_empty())
        .map(|text| LineMessage {
            text: text.to_string(),
            line: line_number(text, case),
        })
        .filter(|message| all || message.line.is_some())
        .collect()
}
