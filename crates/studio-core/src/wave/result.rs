// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Result CSV of `lohuwika run`: header `time,v(<node>)...,i(<name>)...`, one row
//! per sample, numbers as C `%.10g` (LoHuWiKa `crates/lohuwika-cli/src/csv.rs`).

use std::ops::Range;
use std::path::Path;

use super::minmax::MinMax;
use crate::Error;

/// Text shown for a result without samples or without signal columns.
pub const NO_DATA: &str = "no data in result";

/// Node voltages shown when a result opens (R1).
pub const DEFAULT_SHOWN: usize = 4;

/// One signal column.
#[derive(Clone, Debug)]
pub struct Signal {
    /// Column name as in the header, e.g. `v(out)`.
    pub name: String,
    /// `V`, `A` or empty, from the name.
    pub unit: &'static str,
    pub values: Vec<f64>,
    levels: MinMax,
}

/// All samples of a result: time column and signal columns of equal length.
#[derive(Clone, Debug)]
pub struct Waveform {
    pub time_name: String,
    /// `s` for a `time` column, else empty.
    pub time_unit: &'static str,
    pub time: Vec<f64>,
    pub signals: Vec<Signal>,
}

/// Unit of a column name: `v(...)` volt, `i(...)` ampere, `time` second.
pub fn unit_of(name: &str) -> &'static str {
    let name = name.to_ascii_lowercase();
    if name == "time" {
        "s"
    } else if name.starts_with("v(") {
        "V"
    } else if name.starts_with("i(") {
        "A"
    } else {
        ""
    }
}

impl Waveform {
    /// Columns are cut to the shortest one. Time must not decrease (LoHuWiKa
    /// writes increasing time).
    pub fn new(time_name: &str, time: Vec<f64>, signals: Vec<(String, Vec<f64>)>) -> Self {
        let len = signals
            .iter()
            .map(|(_, v)| v.len())
            .fold(time.len(), usize::min);
        let mut time = time;
        time.truncate(len);
        let signals = signals
            .into_iter()
            .map(|(name, mut values)| {
                values.truncate(len);
                Signal {
                    unit: unit_of(&name),
                    levels: MinMax::new(&values),
                    name,
                    values,
                }
            })
            .collect();
        Self {
            time_name: time_name.to_string(),
            time_unit: unit_of(time_name),
            time,
            signals,
        }
    }

    /// Number of samples.
    pub fn len(&self) -> usize {
        self.time.len()
    }

    /// No sample or no signal column: the view shows [`NO_DATA`].
    pub fn is_empty(&self) -> bool {
        self.time.is_empty() || self.signals.is_empty()
    }

    /// First and last time; `None` without samples.
    pub fn span(&self) -> Option<(f64, f64)> {
        Some((*self.time.first()?, *self.time.last()?))
    }

    /// Which signals are on when the result opens: the first
    /// [`DEFAULT_SHOWN`] node voltages; without voltages the first
    /// [`DEFAULT_SHOWN`] signals.
    pub fn default_shown(&self) -> Vec<bool> {
        let voltages = self.signals.iter().any(|s| s.unit == "V");
        let mut left = DEFAULT_SHOWN;
        self.signals
            .iter()
            .map(|s| {
                let on = left > 0 && (!voltages || s.unit == "V");
                if on {
                    left -= 1;
                }
                on
            })
            .collect()
    }

    /// Indices of the samples with `t0 <= time <= t1`.
    pub fn index_range(&self, t0: f64, t1: f64) -> Range<usize> {
        let l = self.time.partition_point(|&t| t < t0);
        let r = self.time.partition_point(|&t| t <= t1);
        l..r.max(l)
    }

    /// Sample nearest to `t` (earlier one on a tie); `None` outside the first
    /// and last time: no extrapolation (R3, R5).
    pub fn nearest(&self, t: f64) -> Option<usize> {
        let (first, last) = self.span()?;
        if !(first..=last).contains(&t) {
            return None;
        }
        let i = self.time.partition_point(|&x| x < t);
        match (i.checked_sub(1), self.time.get(i)) {
            (Some(before), Some(&after)) => {
                let before_t = self.time.get(before).copied().unwrap_or(after);
                Some(if t - before_t <= after - t { before } else { i })
            }
            (None, Some(_)) => Some(i),
            (Some(before), None) => Some(before),
            (None, None) => None,
        }
    }

    /// CSV value of `signal` at the sample nearest to `t`.
    pub fn value_at(&self, signal: usize, t: f64) -> Option<f64> {
        let i = self.nearest(t)?;
        self.signals.get(signal)?.values.get(i).copied()
    }

    /// Min and max of `signal` per column: `columns` equal time slices of
    /// `t0..=t1`. `None` for a slice without samples. A single sample always
    /// reaches its column at full height (R4: no spike is lost).
    pub fn columns(
        &self,
        signal: usize,
        t0: f64,
        t1: f64,
        columns: usize,
    ) -> Vec<Option<(f64, f64)>> {
        self.columns_between(signal, &self.column_edges(t0, t1, columns))
    }

    /// Sample index where each of `columns` equal slices of `t0..=t1`
    /// starts, and the end of the last: `columns + 1` indices. Same for all
    /// signals, so computed once per redraw.
    pub fn column_edges(&self, t0: f64, t1: f64, columns: usize) -> Vec<usize> {
        let width = (t1 - t0) / columns as f64;
        let mut edges = Vec::with_capacity(columns + 1);
        let mut l = self.time.partition_point(|&t| t < t0);
        edges.push(l);
        for c in 0..columns {
            let r = if c + 1 == columns {
                gallop(&self.time, l, |t| t <= t1)
            } else {
                let edge = t0 + width * (c + 1) as f64;
                gallop(&self.time, l, |t| t < edge)
            };
            edges.push(r);
            l = r;
        }
        edges
    }

    /// [`Self::columns_between`] for several signals, on all CPU cores.
    pub fn columns_many(&self, signals: &[usize], edges: &[usize]) -> Vec<Vec<Option<(f64, f64)>>> {
        let threads = std::thread::available_parallelism()
            .map_or(1, std::num::NonZero::get)
            .min(signals.len().max(1));
        if threads <= 1 {
            return signals
                .iter()
                .map(|&s| self.columns_between(s, edges))
                .collect();
        }
        let chunk = signals.len().div_ceil(threads);
        std::thread::scope(|scope| {
            let jobs: Vec<_> = signals
                .chunks(chunk)
                .map(|part| {
                    scope.spawn(move || {
                        part.iter()
                            .map(|&s| self.columns_between(s, edges))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter()
                .flat_map(|job| job.join().unwrap_or_default())
                .collect()
        })
    }

    /// Min and max of `signal` between neighbouring `edges` (from
    /// [`Self::column_edges`]).
    pub fn columns_between(&self, signal: usize, edges: &[usize]) -> Vec<Option<(f64, f64)>> {
        let Some(sig) = self.signals.get(signal) else {
            return Vec::new();
        };
        edges
            .windows(2)
            .map(|w| sig.levels.range(&sig.values, w[0], w[1]))
            .collect()
    }
}

/// First index from `start` where `pred` turns false (`pred` true, then
/// false along `time`): exponential, then binary search. Few steps when the
/// answer is near `start`, as for neighbouring pixel columns.
fn gallop(time: &[f64], start: usize, pred: impl Fn(f64) -> bool) -> usize {
    let len = time.len();
    let mut step = 1;
    let mut lo = start;
    while lo + step <= len && time.get(lo + step - 1).is_some_and(|&t| pred(t)) {
        lo += step;
        step *= 2;
    }
    let hi = (lo + step).min(len);
    lo + time
        .get(lo..hi)
        .map_or(0, |part| part.partition_point(|&t| pred(t)))
}

/// Result as far as it could be read.
#[derive(Clone, Debug)]
pub struct LoadedResult {
    /// `None` when the file or its header cannot be read (`STU070`).
    pub waveform: Option<Waveform>,
    /// `STU070`, `STU071` or `STU073`; with `STU071`/`STU073` the rows
    /// before the bad line are kept.
    pub error: Option<Error>,
}

/// Reads the result CSV `path`.
pub fn read_result(path: &Path) -> LoadedResult {
    let text = std::fs::read(path)
        .map_err(|e| e.to_string())
        .and_then(|bytes| String::from_utf8(bytes).map_err(|_| "not UTF-8 text".to_string()));
    match text {
        Ok(text) => parse_result(path, &text),
        Err(reason) => unreadable(path, reason),
    }
}

fn unreadable(path: &Path, reason: String) -> LoadedResult {
    LoadedResult {
        waveform: None,
        error: Some(Error::ResultUnreadable {
            path: path.to_path_buf(),
            reason,
        }),
    }
}

/// Start of the line `# stopped at <t> s` that ends a partial
/// co-simulation result; it is no sample.
const STOPPED_PREFIX: &str = "# stopped at ";

/// Parses result CSV text; `path` only names the file in errors.
pub fn parse_result(path: &Path, text: &str) -> LoadedResult {
    let mut lines = text.lines().enumerate();
    let header: Vec<&str> = match lines.next() {
        Some((_, line)) if !line.trim().is_empty() => line.split(',').map(str::trim).collect(),
        _ => return unreadable(path, "header missing".to_string()),
    };
    let first = header.first().copied().unwrap_or_default();
    if first.is_empty() || first.parse::<f64>().is_ok() {
        return unreadable(path, "header missing".to_string());
    }
    if header.as_slice() == ["name", "value", "unit"] {
        return unreadable(
            path,
            "operating point result (.op), no waveform".to_string(),
        );
    }
    let mut columns: Vec<Vec<f64>> = vec![Vec::new(); header.len()];
    let mut error = None;
    for (index, line) in lines {
        // Last line of a co-simulation stopped by its endpoint (LoHuWiKa
        // `docs/api/cosim.md`, "Errors"; studio#009).
        if line.trim().is_empty() || line.starts_with(STOPPED_PREFIX) {
            continue;
        }
        let number = index + 1;
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        if cells.len() != header.len() {
            error = Some(Error::ResultColumns {
                path: path.to_path_buf(),
                line: number,
                expected: header.len(),
                found: cells.len(),
            });
            break;
        }
        let parsed: Result<Vec<f64>, &str> = cells
            .iter()
            .map(|cell| cell.parse::<f64>().map_err(|_| *cell))
            .collect();
        match parsed {
            Ok(values) => {
                for (column, value) in columns.iter_mut().zip(values) {
                    column.push(value);
                }
            }
            Err(text) => {
                error = Some(Error::ResultNotANumber {
                    path: path.to_path_buf(),
                    line: number,
                    text: text.to_string(),
                });
                break;
            }
        }
    }
    let mut columns = columns.into_iter();
    let time = columns.next().unwrap_or_default();
    let signals = header
        .iter()
        .skip(1)
        .map(|name| name.to_string())
        .zip(columns)
        .collect();
    LoadedResult {
        waveform: Some(Waveform::new(first, time, signals)),
        error,
    }
}
