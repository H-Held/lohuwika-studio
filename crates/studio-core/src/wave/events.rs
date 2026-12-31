// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Pin events of a firmware run (studio#010): reader of the events file of
//! `lohuwika run --events` (LoHuWiKa `docs/api/cosim.md`, "Events file"),
//! one digital row per pin and the UART lines. No GUI code.
//!
//! A `pwm` stays one segment with its period, however long it runs: edges are
//! computed only for the visible range. Times are whole picoseconds.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde_json::Value;

use crate::Error;
use crate::cosim::{cosim_path, events_path};

/// Net shown for a pin that the pin map does not have (R4).
pub const NO_NET: &str = "(no net)";
/// A UART line without line feed ends after this many bytes.
pub const UART_LINE_MAX: usize = 256;
/// Changes per pixel column that are still drawn one by one.
const RAW_PER_COLUMN: usize = 2;
/// Latest event time, seconds.
const MAX_TIME: f64 = 1e6;
const PS: f64 = 1e12;

fn to_ps(t: f64) -> u64 {
    (t * PS).round().max(0.0) as u64
}

fn to_s(ps: u64) -> f64 {
    ps as f64 / PS
}

/// Way of UART bytes, seen from the firmware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UartDirection {
    /// Pin `out` of the pin map.
    Sent,
    /// Pin `in` of the pin map.
    Received,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MapPin {
    endpoint: String,
    pin: String,
    net: String,
    mode: String,
}

/// Pins of the cosim file of a run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PinMap {
    pins: Vec<MapPin>,
}

impl PinMap {
    /// Pins of the cosim TOML `text`. What cannot be read is left out: its
    /// pins show [`NO_NET`].
    pub fn parse(text: &str) -> Self {
        let table: toml::Table = text.parse().unwrap_or_default();
        let list = |value: Option<&toml::Value>| -> Vec<toml::Value> {
            value
                .and_then(toml::Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        let mut pins = Vec::new();
        for endpoint in list(table.get("endpoint")) {
            let text = |item: &toml::Value, key: &str| {
                item.get(key)
                    .and_then(toml::Value::as_str)
                    .map(ToString::to_string)
            };
            let name = text(&endpoint, "name").unwrap_or_default();
            for pin in list(endpoint.get("pin")) {
                if let (Some(id), Some(net)) = (text(&pin, "pin"), text(&pin, "net")) {
                    pins.push(MapPin {
                        endpoint: name.clone(),
                        pin: id,
                        net,
                        mode: text(&pin, "mode").unwrap_or_default(),
                    });
                }
            }
        }
        Self { pins }
    }

    fn position(&self, key: &Key) -> Option<usize> {
        self.pins
            .iter()
            .position(|p| p.endpoint == key.0 && p.pin == key.1)
    }

    fn direction(&self, key: &Key) -> Option<UartDirection> {
        match self.pins.get(self.position(key)?)?.mode.as_str() {
            "out" => Some(UartDirection::Sent),
            "in" => Some(UartDirection::Received),
            _ => None,
        }
    }

    /// `GPIO2 (led_a)`; with `endpoint` in front when the run has several.
    fn label(&self, key: &Key, endpoint: bool) -> String {
        let net = self
            .position(key)
            .and_then(|i| self.pins.get(i))
            .map_or_else(|| NO_NET.to_string(), |p| format!("({})", p.net));
        if endpoint {
            format!("{}.{} {net}", key.0, key.1)
        } else {
            format!("{} {net}", key.1)
        }
    }
}

/// Endpoint and pin.
type Key = (String, String);

/// Level of a pin from the start of a segment on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drive {
    Level(bool),
    /// `inside` from `from` to `to` of each period, else the other level.
    /// `from < to <= period`, never the whole period.
    Periodic {
        period: u64,
        from: u64,
        to: u64,
        inside: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Segment {
    start: u64,
    drive: Drive,
}

impl Segment {
    fn level_at(&self, ps: u64) -> bool {
        match self.drive {
            Drive::Level(level) => level,
            Drive::Periodic {
                period,
                from,
                to,
                inside,
            } => {
                let phase = (ps - self.start) % period;
                (from..to).contains(&phase) == inside
            }
        }
    }

    /// First change of the pattern after `ps`, without the segment end.
    fn change_after(&self, ps: u64) -> Option<u64> {
        let Drive::Periodic {
            period, from, to, ..
        } = self.drive
        else {
            return None;
        };
        let phase = (ps - self.start) % period;
        let base = ps - phase;
        Some(if phase < from {
            base + from
        } else if phase < to {
            base + to
        } else {
            base + period + from
        })
    }
}

/// Trace of a row in the visible range.
#[derive(Clone, Debug, PartialEq)]
pub enum DigitalTrace {
    /// Level at the start of the range, then each change: time and new level.
    Edges(bool, Vec<(f64, bool)>),
    /// More changes than pixels: level seen per column as (low, high).
    Columns(Vec<(bool, bool)>),
}

/// One pin over the whole run. Low before its first event.
#[derive(Clone, Debug, PartialEq)]
pub struct PinRow {
    /// `GPIO2 (led_a)`.
    pub label: String,
    segments: Vec<Segment>,
}

impl PinRow {
    /// Index of the segment that holds `ps`.
    fn index_at(&self, ps: u64) -> Option<usize> {
        self.segments
            .partition_point(|s| s.start <= ps)
            .checked_sub(1)
    }

    fn level_ps(&self, ps: u64) -> bool {
        self.index_at(ps)
            .and_then(|i| self.segments.get(i))
            .is_some_and(|s| s.level_at(ps))
    }

    /// Next change after `ps`: time and new level.
    fn change_after(&self, ps: u64) -> Option<(u64, bool)> {
        self.change_from(self.index_at(ps), ps)
    }

    /// As [`Self::change_after`]; `index` is [`Self::index_at`] of `ps`.
    fn change_from(&self, index: Option<usize>, ps: u64) -> Option<(u64, bool)> {
        let current = index.and_then(|i| self.segments.get(i));
        let level = current.is_some_and(|s| s.level_at(ps));
        if let Some(segment) = current {
            let end = index
                .and_then(|i| self.segments.get(i + 1))
                .map_or(u64::MAX, |s| s.start);
            if let Some(change) = segment.change_after(ps).filter(|c| *c < end) {
                return Some((change, !level));
            }
        }
        for (i, segment) in self
            .segments
            .iter()
            .enumerate()
            .skip(index.map_or(0, |i| i + 1))
        {
            if segment.level_at(segment.start) != level {
                return Some((segment.start, !level));
            }
            let end = self.segments.get(i + 1).map_or(u64::MAX, |s| s.start);
            if let Some(change) = segment.change_after(segment.start).filter(|c| *c < end) {
                return Some((change, !level));
            }
        }
        None
    }

    /// Level at time `t`.
    pub fn level_at(&self, t: f64) -> bool {
        self.level_ps(to_ps(t))
    }

    /// Changes after `t0` up to `t1`, at most `limit`: time and new level.
    pub fn edges(&self, t0: f64, t1: f64, limit: usize) -> Vec<(f64, bool)> {
        let (mut ps, end) = (to_ps(t0), to_ps(t1));
        let mut edges = Vec::new();
        let mut index = self.index_at(ps);
        while edges.len() < limit
            && let Some((next, level)) =
                self.change_from(index, ps).filter(|(next, _)| *next <= end)
        {
            edges.push((to_s(next), level));
            ps = next;
            // The segment of `next` is this one or a later one: no new search.
            let mut later = index.map_or(0, |i| i + 1);
            while self.segments.get(later).is_some_and(|s| s.start <= ps) {
                index = Some(later);
                later += 1;
            }
        }
        edges
    }

    /// Trace from `t0` to `t1` on `columns` pixel columns.
    pub fn trace(&self, t0: f64, t1: f64, columns: usize) -> DigitalTrace {
        let limit = RAW_PER_COLUMN * columns.max(1);
        let edges = self.edges(t0, t1, limit + 1);
        if edges.len() <= limit {
            return DigitalTrace::Edges(self.level_at(t0), edges);
        }
        let at = |c: usize| to_ps(t0 + (t1 - t0) * c as f64 / columns as f64);
        DigitalTrace::Columns(
            (0..columns)
                .map(|c| {
                    let level = self.level_ps(at(c));
                    let both = self
                        .change_after(at(c))
                        .is_some_and(|(next, _)| next < at(c + 1));
                    (both || !level, both || level)
                })
                .collect(),
        )
    }

    /// `drive` from `start` on: later segments of an older event end here.
    fn set(&mut self, start: u64, drive: Drive) {
        let keep = self.segments.partition_point(|s| s.start < start);
        self.segments.truncate(keep);
        let same = matches!(drive, Drive::Level(_))
            && self
                .segments
                .last()
                .map_or(drive == Drive::Level(false), |s| s.drive == drive);
        if !same {
            self.segments.push(Segment { start, drive });
        }
    }
}

/// Pin of UART lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UartSource {
    /// `GPIO43 (tx)`.
    pub label: String,
    /// `None`: the pin map does not say it.
    pub direction: Option<UartDirection>,
}

/// One line of the UART console.
#[derive(Clone, Debug, PartialEq)]
pub struct UartLine {
    /// Time of the first byte, seconds.
    pub t: f64,
    /// Index in [`PinEvents::sources`].
    pub source: usize,
    /// All bytes, with the line end.
    pub bytes: Vec<u8>,
}

impl UartLine {
    /// Text without the line end; bytes that cannot be shown as `\xNN`.
    pub fn text(&self) -> String {
        let bytes = self.bytes.strip_suffix(b"\n").unwrap_or(&self.bytes);
        let bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
        let mut text = String::new();
        let escape = |text: &mut String, bytes: &[u8]| {
            for byte in bytes {
                text.push_str(&format!("\\x{byte:02X}"));
            }
        };
        for chunk in bytes.utf8_chunks() {
            for c in chunk.valid().chars() {
                if c.is_control() {
                    escape(&mut text, c.encode_utf8(&mut [0; 4]).as_bytes());
                } else {
                    text.push(c);
                }
            }
            escape(&mut text, chunk.invalid());
        }
        text
    }

    /// All bytes as hex, with the line end: `74 69 0D 0A`.
    pub fn hex(&self) -> String {
        let bytes: Vec<String> = self.bytes.iter().map(|b| format!("{b:02X}")).collect();
        bytes.join(" ")
    }
}

/// Pin events of a run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PinEvents {
    /// Pins with a level, in the order of the pin map, then of the file.
    pub rows: Vec<PinRow>,
    pub sources: Vec<UartSource>,
    /// In the order of time.
    pub lines: Vec<UartLine>,
}

/// Events file with the error where reading stopped.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoadedEvents {
    pub events: PinEvents,
    /// `STU090` to `STU092`.
    pub error: Option<Error>,
}

/// Events of the run with the result CSV `result`. `None`: a run without
/// firmware (no events file and no cosim file next to it).
pub fn read_events(result: &Path) -> Option<LoadedEvents> {
    let cosim = cosim_path(result);
    let path = events_path(result);
    let failed = |error| {
        Some(LoadedEvents {
            events: PinEvents::default(),
            error: Some(error),
        })
    };
    match fs::read(&path) {
        Ok(bytes) => {
            let map = PinMap::parse(&fs::read_to_string(cosim).unwrap_or_default());
            Some(parse_events(&path, &bytes, &map))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            if cosim.is_file() {
                failed(Error::NoPinEvents { path })
            } else {
                None
            }
        }
        Err(error) => failed(Error::EventsUnreadable {
            path,
            reason: error.to_string(),
        }),
    }
}

/// What an event does to one pin.
enum Change {
    /// New level or pattern.
    Drive(Drive),
    /// `[level, ps]` items once, then the idle level.
    Pulses(Vec<(bool, u64)>, bool),
    /// UART frame: ends a pattern, the line is high after it.
    Frame,
}

/// Collects the events of a file before they are put in order.
#[derive(Default)]
struct Collector {
    keys: Vec<Key>,
    changes: Vec<(u64, usize, Change)>,
    uart: Vec<(f64, usize, Vec<u8>)>,
}

impl Collector {
    fn key(&mut self, endpoint: &str, pin: &str) -> usize {
        let found = self
            .keys
            .iter()
            .position(|(e, p)| e == endpoint && p == pin);
        found.unwrap_or_else(|| {
            self.keys.push((endpoint.to_string(), pin.to_string()));
            self.keys.len() - 1
        })
    }

    fn line(&mut self, bytes: &[u8]) -> Result<(), String> {
        let event: Value = serde_json::from_slice(bytes)
            .map_err(|error| format!("not JSON (column {})", error.column()))?;
        let text = |key: &str| {
            event
                .get(key)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("'{key}' is missing or not a text"))
        };
        let (endpoint, kind, pin) = (text("endpoint")?, text("kind")?, text("pin")?);
        let t = event
            .get("t")
            .and_then(Value::as_f64)
            .filter(|t| (0.0..=MAX_TIME).contains(t))
            .ok_or("'t' is missing or not a time")?;
        let value = event.get("value").unwrap_or(&Value::Null);
        let wrong = || format!("wrong value of '{kind}'");
        let start = to_ps(t);
        match kind {
            // No level: the supply state of the firmware, the DAC voltage.
            "power" | "analog" => {}
            "edge" => {
                let level = bit(Some(value)).ok_or_else(wrong)?;
                let key = self.key(endpoint, pin);
                self.changes
                    .push((start, key, Change::Drive(Drive::Level(level))));
            }
            "uart" => {
                let bytes = value
                    .as_array()
                    .and_then(|list| {
                        list.iter()
                            .map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                            .collect::<Option<Vec<u8>>>()
                    })
                    .ok_or_else(wrong)?;
                let key = self.key(endpoint, pin);
                self.changes.push((start, key, Change::Frame));
                self.uart.push((t, key, bytes));
            }
            "pwm" => {
                let (main, other) = pwm(value).ok_or_else(wrong)?;
                let pin_n = match value.get("pin_n") {
                    None => None,
                    Some(pin) => Some(pin.as_str().ok_or_else(wrong)?),
                };
                let key = self.key(endpoint, pin);
                self.changes.push((start, key, Change::Drive(main)));
                if let Some(pin_n) = pin_n {
                    let key = self.key(endpoint, pin_n);
                    self.changes.push((start, key, Change::Drive(other)));
                }
            }
            "pulses" => {
                let items = value
                    .get("items")
                    .and_then(Value::as_array)
                    .and_then(|items| {
                        items
                            .iter()
                            .map(|item| Some((bit(item.get(0))?, item.get(1)?.as_u64()?)))
                            .collect::<Option<Vec<_>>>()
                    })
                    .ok_or_else(wrong)?;
                let idle = bit(value.get("idle")).ok_or_else(wrong)?;
                let key = self.key(endpoint, pin);
                self.changes.push((start, key, Change::Pulses(items, idle)));
            }
            _ => return Err(format!("unknown kind '{kind}'")),
        }
        Ok(())
    }

    fn finish(mut self, map: &PinMap) -> PinEvents {
        let several = self
            .keys
            .windows(2)
            .any(|pair| matches!(pair, [a, b] if a.0 != b.0));
        let mut rows: Vec<PinRow> = self
            .keys
            .iter()
            .map(|key| PinRow {
                label: map.label(key, several),
                segments: Vec::new(),
            })
            .collect();
        let mut driven = vec![false; rows.len()];
        // Stable: of several events of a pin at one time the last one counts.
        self.changes.sort_by_key(|(start, ..)| *start);
        for (start, key, change) in self.changes {
            let (Some(row), Some(driven)) = (rows.get_mut(key), driven.get_mut(key)) else {
                continue;
            };
            match change {
                Change::Drive(drive) => {
                    row.set(start, drive);
                    *driven = true;
                }
                Change::Pulses(items, idle) => {
                    let mut at = start;
                    for (level, ps) in items {
                        row.set(at, Drive::Level(level));
                        at = at.saturating_add(ps);
                    }
                    row.set(at, Drive::Level(idle));
                    *driven = true;
                }
                Change::Frame => row.set(start, Drive::Level(true)),
            }
        }
        let place = |key: usize| {
            let position = self.keys.get(key).and_then(|k| map.position(k));
            (position.unwrap_or(usize::MAX), key)
        };
        let mut shown: Vec<(usize, PinRow)> = rows
            .into_iter()
            .enumerate()
            .filter(|(key, _)| driven.get(*key).copied().unwrap_or(false))
            .collect();
        shown.sort_by_key(|(key, _)| place(*key));
        PinEvents {
            rows: shown.into_iter().map(|(_, row)| row).collect(),
            lines: uart_lines(self.uart, self.keys.len()),
            sources: self
                .keys
                .iter()
                .map(|key| UartSource {
                    label: map.label(key, several),
                    direction: map.direction(key),
                })
                .collect(),
        }
    }
}

fn bit(value: Option<&Value>) -> Option<bool> {
    match value?.as_u64()? {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

/// `pwm` value: pattern of `pin` and of `pin_n`. The turn-on edges of both
/// come later by `dead_ps`; at 0 and at the whole period both are constant.
fn pwm(value: &Value) -> Option<(Drive, Drive)> {
    let number = |key: &str| value.get(key).and_then(Value::as_u64);
    let (period, high) = (number("period_ps")?, number("high_ps")?);
    let dead = match value.get("dead_ps") {
        None => 0,
        Some(dead) => dead.as_u64()?,
    };
    let on = match value.get("polarity")?.as_str()? {
        "high" => true,
        "low" => false,
        _ => return None,
    };
    if !(1..=to_ps(MAX_TIME)).contains(&period) || high > period || dead > period {
        return None;
    }
    let part = |from: u64, to: u64| {
        if from >= to {
            Drive::Level(!on)
        } else {
            Drive::Periodic {
                period,
                from,
                to,
                inside: on,
            }
        }
    };
    Some(if high == 0 {
        (Drive::Level(!on), Drive::Level(on))
    } else if high == period {
        (Drive::Level(on), Drive::Level(!on))
    } else {
        (part(dead, high), part(high + dead, period))
    })
}

/// Console lines of the bytes, each pin on its own.
fn uart_lines(mut uart: Vec<(f64, usize, Vec<u8>)>, pins: usize) -> Vec<UartLine> {
    uart.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut open: Vec<Option<UartLine>> = vec![None; pins];
    let mut lines = Vec::new();
    for (t, source, bytes) in uart {
        let Some(slot) = open.get_mut(source) else {
            continue;
        };
        for byte in bytes {
            let line = slot.get_or_insert_with(|| UartLine {
                t,
                source,
                bytes: Vec::new(),
            });
            line.bytes.push(byte);
            if byte == b'\n' || line.bytes.len() >= UART_LINE_MAX {
                lines.extend(slot.take());
            }
        }
    }
    lines.extend(open.into_iter().flatten());
    lines.sort_by(|a, b| a.t.total_cmp(&b.t));
    lines
}

/// Reads the events file `path` with the content `bytes`. A bad line ends the
/// reading with `STU091`; the lines before it stay.
pub fn parse_events(path: &Path, bytes: &[u8], map: &PinMap) -> LoadedEvents {
    let mut collector = Collector::default();
    let mut error = None;
    for (n, line) in bytes.split(|b| *b == b'\n').enumerate() {
        if line.trim_ascii().is_empty() {
            continue;
        }
        if let Err(reason) = collector.line(line) {
            error = Some(Error::BadEventLine {
                path: path.to_path_buf(),
                line: n + 1,
                reason,
            });
            break;
        }
    }
    LoadedEvents {
        events: collector.finish(map),
        error,
    }
}
