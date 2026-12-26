// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Live progress of a run (studio#005). `lohuwika run --progress=json` writes
//! one JSON object per line on standard error (LoHuWiKa#019, schema 1, LoHuWiKa
//! `docs/integration/PROGRESS_JSON.md`). Other lines there are messages of the
//! engine. Studio shows only numbers the engine gives; it computes none.

use std::io::{BufRead, BufReader, Read};

use serde_json::{Map, Value};

use crate::RunEvent;

/// Options that turn on the progress lines: `--progress=json --progress-interval 0.1`.
/// The engine default interval is 0.5 s; 0.1 s gives a smooth bar.
pub const PROGRESS_ARGS: [&str; 3] = ["--progress=json", "--progress-interval", "0.1"];

/// Name of the progress option, as an engine without it names it in its error.
pub const PROGRESS_OPTION: &str = "--progress";

/// Longest standard error line read, in bytes without the line end. Longer lines are dropped.
pub const LINE_LIMIT: usize = 64 * 1024;

/// Text of the bar before the first progress line.
pub const WAITING: &str = "Waiting for engine...";

/// Kind of a progress line (`event`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    Start,
    Progress,
    Done,
}

/// Pattern and cache part of a progress line (`patterns`). `None`: field
/// missing or `null`, shown as `-`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Patterns {
    /// `patterns.status`: `off`, `searching`, `not_settled`, `settled`, `no_pattern`.
    pub status: Option<String>,
    /// `patterns.period_s`: length of the last cycle in seconds.
    pub period_s: Option<f64>,
    /// `patterns.cache.hits`.
    pub hits: Option<u64>,
    /// `patterns.cache.misses`.
    pub misses: Option<u64>,
}

/// One progress line with the fields Studio uses.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgressEvent {
    pub kind: EventKind,
    /// `fraction`: `t / t_stop`; `None` for `null`.
    pub fraction: Option<f64>,
    /// `t`: simulated time reached in seconds; `None` for `null`.
    pub t: Option<f64>,
    /// `status` of a `done` line: `ok` or `error`.
    pub status: Option<String>,
    pub patterns: Patterns,
}

/// One line of the engine's standard error.
#[derive(Clone, Debug, PartialEq)]
pub enum StderrLine {
    /// A progress line Studio understands.
    Event(ProgressEvent),
    /// Any other text: a message of the engine.
    Text(String),
    /// A progress line Studio cannot use, or a line over [`LINE_LIMIT`]; the
    /// text is the log note.
    Problem(String),
    /// A progress line with an `event` value Studio does not know. Readers
    /// skip it (stability rule of the format).
    Skipped,
}

/// A raw line as read from the pipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RawLine {
    Line(String),
    /// Line over the limit; its length in bytes.
    TooLong(usize),
}

/// Reads `reader` line by line until its end and gives each line to `each`.
/// Lines over `limit` bytes are not kept in memory; they come as
/// [`RawLine::TooLong`]. Invalid UTF-8 is replaced. Read errors end the input.
pub fn read_lines(reader: impl Read, limit: usize, mut each: impl FnMut(RawLine)) {
    let mut reader = BufReader::new(reader);
    let mut line: Vec<u8> = Vec::new();
    // Bytes of the current line once it went over the limit.
    let mut over: Option<usize> = None;
    let mut emit = |line: &mut Vec<u8>, over: &mut Option<usize>| {
        match over.take() {
            Some(length) => each(RawLine::TooLong(length)),
            None => {
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                each(RawLine::Line(String::from_utf8_lossy(line).into_owned()));
            }
        }
        line.clear();
    };
    loop {
        let chunk = match reader.fill_buf() {
            Ok(chunk) => chunk,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        if chunk.is_empty() {
            if !line.is_empty() || over.is_some() {
                emit(&mut line, &mut over);
            }
            break;
        }
        let end = chunk.iter().position(|&b| b == b'\n');
        let piece = &chunk[..end.unwrap_or(chunk.len())];
        match over.as_mut() {
            Some(length) => *length += piece.len(),
            None if line.len() + piece.len() > limit => {
                over = Some(line.len() + piece.len());
                line.clear();
            }
            None => line.extend_from_slice(piece),
        }
        let used = end.map_or(chunk.len(), |at| at + 1);
        reader.consume(used);
        if end.is_some() {
            emit(&mut line, &mut over);
        }
    }
}

/// Kind of a raw line: progress line, text or problem.
pub fn classify_line(raw: RawLine) -> StderrLine {
    match raw {
        RawLine::Line(text) => parse_line(&text),
        RawLine::TooLong(length) => StderrLine::Problem(format!(
            "progress: line of {length} bytes dropped (limit {} KiB)",
            LINE_LIMIT / 1024
        )),
    }
}

/// Reads one line of standard error. A progress line is a JSON object with the
/// key `event` (format of LoHuWiKa#019); every other line is [`StderrLine::Text`].
/// Unknown fields are ignored. A used field of the wrong type makes the line a
/// [`StderrLine::Problem`].
pub fn parse_line(line: &str) -> StderrLine {
    if line.len() > LINE_LIMIT {
        return classify_line(RawLine::TooLong(line.len()));
    }
    let trimmed = line.trim();
    let Some(Value::Object(object)) = trimmed
        .starts_with('{')
        .then(|| serde_json::from_str::<Value>(trimmed).ok())
        .flatten()
    else {
        return StderrLine::Text(line.to_string());
    };
    let Some(event) = object.get("event") else {
        return StderrLine::Text(line.to_string());
    };
    match event_of(event, &object) {
        Ok(Some(event)) => StderrLine::Event(event),
        Ok(None) => StderrLine::Skipped,
        Err(field) => StderrLine::Problem(format!(
            "progress: line dropped, field '{field}' has a wrong type"
        )),
    }
}

/// Fields of a progress line; `Ok(None)` for an unknown event; `Err` names a
/// field of the wrong type.
fn event_of(event: &Value, object: &Map<String, Value>) -> Result<Option<ProgressEvent>, String> {
    let kind = match event.as_str() {
        Some("start") => EventKind::Start,
        Some("progress") => EventKind::Progress,
        Some("done") => EventKind::Done,
        Some(_) => return Ok(None),
        None => return Err("event".to_string()),
    };
    let patterns = match object.get("patterns") {
        None | Some(Value::Null) => Patterns::default(),
        Some(Value::Object(patterns)) => {
            let cache = match patterns.get("cache") {
                None | Some(Value::Null) => None,
                Some(Value::Object(cache)) => Some(cache),
                Some(_) => return Err("patterns.cache".to_string()),
            };
            let count = |name: &str| match cache.and_then(|cache| cache.get(name)) {
                None | Some(Value::Null) => Ok(None),
                Some(value) => value
                    .as_u64()
                    .map(Some)
                    .ok_or_else(|| format!("patterns.cache.{name}")),
            };
            Patterns {
                status: text(patterns, "status").map_err(|f| format!("patterns.{f}"))?,
                period_s: number(patterns, "period_s").map_err(|f| format!("patterns.{f}"))?,
                hits: count("hits")?,
                misses: count("misses")?,
            }
        }
        Some(_) => return Err("patterns".to_string()),
    };
    Ok(Some(ProgressEvent {
        kind,
        fraction: number(object, "fraction")?,
        t: number(object, "t")?,
        status: if kind == EventKind::Done {
            text(object, "status")?
        } else {
            None
        },
        patterns,
    }))
}

/// Number field; missing or `null` is `None`.
fn number(object: &Map<String, Value>, name: &str) -> Result<Option<f64>, String> {
    match object.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value.as_f64().map(Some).ok_or_else(|| name.to_string()),
    }
}

/// Text field; missing or `null` is `None`.
fn text(object: &Map<String, Value>, name: &str) -> Result<Option<String>, String> {
    match object.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(name.to_string()),
    }
}

/// What the progress panel shows for one run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    /// A progress line arrived, or the run finished.
    started: bool,
    /// Bar value, 0 to 1. Never gets smaller.
    fraction: f64,
    t: Option<f64>,
    patterns: Patterns,
    /// `status` of the `done` line.
    done: Option<String>,
    /// Text lines and problem notes, in order.
    log: Vec<String>,
    problems: usize,
    events: usize,
}

impl Progress {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads one line of standard error and applies it.
    pub fn feed(&mut self, line: &str) {
        self.apply(parse_line(line));
    }

    /// Applies one line. A fraction outside 0 to 1 drops the whole line as a
    /// problem; a smaller valid fraction or `null` leaves the bar.
    pub fn apply(&mut self, line: StderrLine) {
        match line {
            StderrLine::Event(event) => {
                if let Some(fraction) = event.fraction
                    && !(0.0..=1.0).contains(&fraction)
                {
                    self.problem(format!(
                        "progress: line dropped, fraction {fraction} is outside 0 to 1"
                    ));
                    return;
                }
                self.started = true;
                self.events += 1;
                if let Some(fraction) = event.fraction {
                    self.fraction = self.fraction.max(fraction);
                }
                if event.t.is_some() {
                    self.t = event.t;
                }
                self.patterns = event.patterns;
                if event.kind == EventKind::Done {
                    self.done = event.status;
                }
            }
            StderrLine::Text(text) => self.log.push(text),
            StderrLine::Problem(note) => self.problem(note),
            StderrLine::Skipped => {}
        }
    }

    fn problem(&mut self, note: String) {
        self.problems += 1;
        self.log.push(note);
    }

    /// End of the run: `Finished` shows 100 %; `Stopped` and `Failed` keep
    /// the last value.
    pub fn finish(&mut self, end: &RunEvent) {
        if matches!(end, RunEvent::Finished { .. }) {
            self.started = true;
            self.fraction = 1.0;
        }
    }

    /// Bar value 0 to 1; `None` before the first progress line.
    pub fn fraction(&self) -> Option<f64> {
        self.started.then_some(self.fraction)
    }

    /// Text of the bar: `50 %` (rounded down, so 100 % only at the real
    /// end), [`WAITING`] before the first progress line.
    pub fn percent_text(&self) -> String {
        match self.fraction() {
            None => WAITING.to_string(),
            Some(fraction) => format!("{} %", percent(fraction)),
        }
    }

    /// `Pattern: settled, period 0.001 s`; missing values are `-`.
    pub fn pattern_text(&self) -> String {
        let status = self.patterns.status.as_deref().unwrap_or("-");
        let period = self
            .patterns
            .period_s
            .map_or_else(|| "-".to_string(), short_number);
        format!("Pattern: {status}, period {period} s")
    }

    /// `Cache: 10 hits, 2 misses`; missing values are `-`.
    pub fn cache_text(&self) -> String {
        let show = |n: Option<u64>| n.map_or_else(|| "-".to_string(), |n| n.to_string());
        format!(
            "Cache: {} hits, {} misses",
            show(self.patterns.hits),
            show(self.patterns.misses)
        )
    }

    /// Simulated time of the last line, in seconds.
    pub const fn t(&self) -> Option<f64> {
        self.t
    }

    pub const fn patterns(&self) -> &Patterns {
        &self.patterns
    }

    /// `status` of the `done` line, once it came.
    pub fn done_status(&self) -> Option<&str> {
        self.done.as_deref()
    }

    /// Text lines of the engine and problem notes, in order.
    pub fn log(&self) -> &[String] {
        &self.log
    }

    /// Number of problem lines (dropped lines).
    pub const fn problems(&self) -> usize {
        self.problems
    }

    /// Number of progress lines applied.
    pub const fn events(&self) -> usize {
        self.events
    }
}

/// `value` with at most 6 significant digits, in plain notation:
/// `1.000218e-5` gives `0.0000100022`, `0.001` stays `0.001`.
fn short_number(value: f64) -> String {
    format!("{value:.5e}")
        .parse::<f64>()
        .unwrap_or(value)
        .to_string()
}

/// Whole percent of `fraction`, rounded down; the small offset keeps 0.29
/// at 29 despite binary rounding.
fn percent(fraction: f64) -> u32 {
    let value = (fraction * 100.0 + 1e-9).floor().clamp(0.0, 100.0);
    // In 0 to 100 after the clamp: the cast is exact.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let value = value as u32;
    value
}

/// `lohuwika run` rejected the progress option as unknown (exit code 2): an
/// engine before LoHuWiKa#019. Its text is `lohuwika: error: unknown option
/// '--progress=json'`.
pub(crate) fn progress_unsupported(code: Option<i32>, stderr: &str) -> bool {
    unknown_option(code, stderr, &format!("'{PROGRESS_OPTION}"))
}

/// `lohuwika run` rejected an option (exit code 2): a line of `stderr` has
/// `unknown option` and `option`.
pub(crate) fn unknown_option(code: Option<i32>, stderr: &str, option: &str) -> bool {
    code == Some(2)
        && stderr
            .lines()
            .any(|line| line.contains("unknown option") && line.contains(option))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_only_for_progress_option() {
        let text =
            "lohuwika: error: unknown option '--progress=json'\nRun 'lohuwika --help' for usage.";
        assert!(progress_unsupported(Some(2), text));
        assert!(progress_unsupported(
            Some(2),
            "lohuwika: error: unknown option '--progress-interval'"
        ));
        assert!(!progress_unsupported(Some(1), text));
        assert!(!progress_unsupported(
            Some(2),
            "lohuwika: error: unknown option '--threads'"
        ));
        assert!(!progress_unsupported(
            Some(2),
            "lohuwika: error E0340: --progress: unknown mode 'x' (use none or json)"
        ));
    }

    #[test]
    fn short_numbers() {
        assert_eq!(short_number(0.001), "0.001");
        assert_eq!(short_number(0.000_010_002_181_681_587_15), "0.0000100022");
        assert_eq!(short_number(2.5), "2.5");
    }

    #[test]
    fn percent_rounds_down() {
        assert_eq!(percent(0.29), 29);
        assert_eq!(percent(0.999), 99);
        assert_eq!(percent(1.0), 100);
        assert_eq!(percent(0.0), 0);
    }
}
