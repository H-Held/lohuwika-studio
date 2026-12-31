// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Live edit (studio#012): runs a case in `lohuwika session` and changes
//! part values on the way. Studio asks for short pieces of the run so that
//! the simulated time follows the clock at the chosen speed.
//!
//! Interface: LoHuWiKa `docs/api/session.md` (LoHuWiKa#074, owned by
//! LoHuWiKa). Studio uses `load`, `advance`, `set_param` and `get`, one JSON
//! object per line. Requests are answered in their order; `progress`
//! messages and unknown keys are skipped.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::live::{LiveEnd, send_lines};
use crate::project_tests::error_line;
use crate::report::{joined, spawn_line_reader};
use crate::run::find_engine;
use crate::{Error, Waveform};

/// Longest simulated time of one `advance` at the start, in s.
pub const DEFAULT_STEP: f64 = 0.01;

/// Smallest value for [`EditSession::set_step`], in s.
pub const MIN_STEP: f64 = 0.001;

/// Simulated seconds per real second the user can choose.
pub const SPEEDS: [f64; 4] = [0.001, 0.01, 0.1, 1.0];

/// Speed at the start.
pub const DEFAULT_SPEED: f64 = 0.01;

/// Shortest time between two requests for a part of a step.
const SEND_INTERVAL: Duration = Duration::from_millis(30);

/// Shortest time between two requests for samples.
const GET_INTERVAL: Duration = Duration::from_millis(100);

/// Real time the run may lag behind the clock, in s. A slower engine makes
/// the run slower, not the queue longer.
const MAX_LAG: f64 = 0.25;

/// Most values (samples times signals) Studio keeps; the oldest go first.
pub const MAX_VALUES: usize = 1_000_000;

/// Warnings and notices kept.
const MAX_NOTES: usize = 20;

/// An element of the netlist whose value can change while the run goes on.
#[derive(Clone, Debug, PartialEq)]
pub struct EditParam {
    /// As written in the netlist.
    pub element: String,
    /// `r`, `c`, `l` or `dc`.
    pub key: &'static str,
    /// Value in the netlist.
    pub value: f64,
}

/// A number as in a netlist: `4.7k`, `10u`, `1meg`, `100nF`.
fn spice_number(text: &str) -> Option<f64> {
    let text = text.to_ascii_lowercase();
    let split = (1..=text.len())
        .rev()
        .filter(|k| text.is_char_boundary(*k))
        .find(|k| {
            let number = &text[..*k];
            number.ends_with(|c: char| c.is_ascii_digit() || c == '.')
                && number.parse::<f64>().is_ok()
        })?;
    let (number, rest) = text.split_at(split);
    if !rest.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let exponent = match rest.chars().next() {
        _ if rest.starts_with("meg") => "e6",
        _ if rest.starts_with("mil") => return None,
        Some('t') => "e12",
        Some('g') => "e9",
        Some('k') => "e3",
        Some('m') => "e-3",
        Some('u') => "e-6",
        Some('n') => "e-9",
        Some('p') => "e-12",
        Some('f') => "e-15",
        _ => "",
    };
    // Through the text: `100n` is exactly 1e-7. Not for `1e3k`.
    let value = format!("{number}{exponent}").parse::<f64>().ok();
    value.filter(|v| v.is_finite())
}

/// The elements of `netlist` that `set_param` can change: R, C, L and
/// constant sources with a plain number. Left out: expressions, sources with
/// a waveform, subcircuits, library parts and included files.
pub fn edit_params(netlist: &str) -> Vec<EditParam> {
    let mut lines: Vec<String> = Vec::new();
    // The first line is the title.
    for line in netlist.lines().skip(1) {
        let line = line.split(';').next().unwrap_or_default().trim();
        if line.is_empty() || line.starts_with('*') {
            continue;
        }
        match (line.strip_prefix('+'), lines.last_mut()) {
            (Some(more), Some(last)) => {
                last.push(' ');
                last.push_str(more);
            }
            _ => lines.push(line.to_string()),
        }
    }
    let mut depth = 0_u32;
    let mut params = Vec::new();
    for line in &lines {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some(first) = words.first() else { continue };
        match first.to_ascii_lowercase().as_str() {
            ".subckt" => depth += 1,
            ".ends" => depth = depth.saturating_sub(1),
            ".end" => break,
            _ if depth == 0 => params.extend(edit_param(&words)),
            _ => {}
        }
    }
    params
}

fn edit_param(words: &[&str]) -> Option<EditParam> {
    let [element, _, _, rest @ ..] = words else {
        return None;
    };
    let key = match element.chars().next()?.to_ascii_lowercase() {
        'r' => "r",
        'c' => "c",
        'l' => "l",
        'v' | 'i' => "dc",
        _ => return None,
    };
    let value = if key == "dc" {
        let rest = match rest {
            [dc, rest @ ..] if dc.eq_ignore_ascii_case("dc") => rest,
            rest => rest,
        };
        let constant = rest.get(1).is_none_or(|w| w.eq_ignore_ascii_case("ac"));
        spice_number(rest.first()?).filter(|_| constant)?
    } else {
        spice_number(rest.first()?).filter(|v| *v > 0.0)?
    };
    Some(EditParam {
        element: (*element).to_string(),
        key,
        value,
    })
}

/// The `lohuwika session` process. Never blocks the caller for long.
pub trait SessionLink {
    /// Starts the process. An error leaves the link as it was.
    fn start(&mut self) -> Result<(), Error>;
    /// Sends one line. A closed input shows up as the end of the process.
    fn send(&mut self, line: &str);
    /// Lines of standard output since the last call.
    fn lines(&mut self) -> Vec<String>;
    /// The end once, after the process ended by itself. All lines are given
    /// before or with the next [`Self::lines`].
    fn poll(&mut self) -> Option<LiveEnd>;
    /// Ends the process; it is gone when this returns.
    fn stop(&mut self);
    /// New `lohuwika_path` setting, used from the next start.
    fn set_engine_setting(&mut self, _setting: Option<PathBuf>) {}
}

struct Process {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: Option<JoinHandle<()>>,
    stderr: Option<JoinHandle<String>>,
    lines: Receiver<String>,
}

/// [`SessionLink`] to the `lohuwika` program.
pub struct CliSessionLink {
    setting: Option<PathBuf>,
    env: Option<OsString>,
    path_var: Option<OsString>,
    active: Option<Process>,
    rest: Vec<String>,
}

impl CliSessionLink {
    /// `setting`: the `lohuwika_path` setting. `LOHUWIKA_BIN` and `PATH` are read now.
    pub fn new(setting: Option<PathBuf>) -> Self {
        Self::with_lookup(setting, crate::run::engine_env(), std::env::var_os("PATH"))
    }

    /// As [`Self::new`] with given values of `LOHUWIKA_BIN` and `PATH`.
    pub const fn with_lookup(
        setting: Option<PathBuf>,
        env: Option<OsString>,
        path_var: Option<OsString>,
    ) -> Self {
        Self {
            setting,
            env,
            path_var,
            active: None,
            rest: Vec::new(),
        }
    }
}

impl SessionLink for CliSessionLink {
    fn start(&mut self) -> Result<(), Error> {
        if self.active.is_some() {
            return Err(Error::RunActive);
        }
        let engine = find_engine(
            self.setting.as_deref(),
            self.env.as_deref(),
            self.path_var.as_deref(),
        )?;
        let mut child = Command::new(&engine)
            .arg("session")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| Error::CannotStartEngine {
                path: engine,
                reason: error.to_string(),
            })?;
        let (send, lines) = channel();
        let stdout = send_lines(child.stdout.take(), send);
        let stderr = spawn_line_reader(child.stderr.take(), channel().0);
        self.rest.clear();
        self.active = Some(Process {
            stdin: child.stdin.take(),
            child,
            stdout,
            stderr,
            lines,
        });
        Ok(())
    }

    fn send(&mut self, line: &str) {
        if let Some(stdin) = self.active.as_mut().and_then(|p| p.stdin.as_mut()) {
            // One write: the program reads line by line.
            let _ = stdin.write_all(format!("{line}\n").as_bytes());
            let _ = stdin.flush();
        }
    }

    fn lines(&mut self) -> Vec<String> {
        let mut lines = std::mem::take(&mut self.rest);
        if let Some(process) = &self.active {
            lines.extend(process.lines.try_iter());
        }
        lines
    }

    fn poll(&mut self) -> Option<LiveEnd> {
        let exit_code = match self.active.as_mut()?.child.try_wait() {
            Ok(None) => return None,
            Ok(Some(status)) => status.code(),
            Err(_) => None,
        };
        let process = self.active.take()?;
        if let Some(thread) = process.stdout {
            let _ = thread.join();
        }
        let stderr = joined(process.stderr);
        self.rest.extend(process.lines.try_iter());
        Some(LiveEnd { exit_code, stderr })
    }

    fn stop(&mut self) {
        // Nothing to save: the samples are in Studio. So no `stop` request,
        // which would wait for a long step.
        let Some(mut process) = self.active.take() else {
            return;
        };
        let _ = process.child.kill();
        let _ = process.child.wait();
        drop(process.lines);
        if let Some(thread) = process.stdout {
            let _ = thread.join();
        }
        let _ = joined(process.stderr);
    }

    fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        self.setting = setting;
    }
}

impl Drop for CliSessionLink {
    /// Studio closed: no orphan process.
    fn drop(&mut self) {
        self.stop();
    }
}

/// State of the run as the panel shows it.
#[derive(Clone, Debug, PartialEq)]
pub enum EditStatus {
    Idle,
    /// `load` is not answered yet.
    Loading,
    Running,
    /// By the user or after an error of the session ([`EditSession::error`]).
    Paused,
    /// Ended by the user.
    Stopped,
    /// The process is gone: [`EditSession::error`] says why.
    Failed,
}

/// A request that waits for its answer.
#[derive(Clone, Debug, PartialEq)]
enum Asked {
    Load,
    Advance,
    Set { at: usize, value: f64 },
    Get,
}

/// One changeable value and the slider that shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct EditSlider {
    pub param: EditParam,
    /// Value the run uses (or will start with).
    pub value: f64,
    /// Value of the slider; differs from `value` while it is dragged.
    pub shown: f64,
    pub min: f64,
    pub max: f64,
    pub log: bool,
}

impl EditSlider {
    /// R, C, L: a tenth to ten times the value, logarithmic. Sources:
    /// linear from 0 to twice the value, `-1..=1` for 0.
    pub fn new(param: EditParam) -> Self {
        let value = param.value;
        let (min, max, log) = if param.key == "dc" {
            match value {
                v if v > 0.0 => (0.0, 2.0 * v, false),
                v if v < 0.0 => (2.0 * v, 0.0, false),
                _ => (-1.0, 1.0, false),
            }
        } else {
            (value / 10.0, value * 10.0, true)
        };
        Self {
            param,
            value,
            shown: value,
            min,
            max,
            log,
        }
    }

    /// `R1 r`.
    pub fn name(&self) -> String {
        format!("{} {}", self.param.element, self.param.key)
    }
}

/// Samples read so far.
#[derive(Clone, Debug, Default)]
struct Samples {
    names: Vec<String>,
    time: Vec<f64>,
    values: Vec<Vec<f64>>,
}

impl Samples {
    /// Appends the result of `get`; samples already there are skipped.
    fn append(&mut self, result: &Value) {
        let list = |value: Option<&Value>| -> Vec<f64> {
            let list = value.and_then(Value::as_array);
            // `null`: a value that is no number. The curve has a gap there.
            list.into_iter()
                .flatten()
                .map(|v| v.as_f64().unwrap_or(f64::NAN))
                .collect()
        };
        let time = list(result.get("time"));
        let columns: Vec<Vec<f64>> = self
            .names
            .iter()
            .map(|name| list(result.get("signals").and_then(|s| s.get(name))))
            .collect();
        if columns.iter().any(|c| c.len() != time.len()) {
            return;
        }
        let last = self.time.last().copied();
        let from = time.partition_point(|t| last.is_some_and(|last| *t <= last));
        self.time.extend(time.iter().skip(from));
        for (all, new) in self.values.iter_mut().zip(&columns) {
            all.extend(new.iter().skip(from));
        }
        let most = (MAX_VALUES / self.names.len().max(1)).max(2);
        if self.time.len() > most {
            // A quarter at once, not some samples at every answer.
            let cut = self.time.len() - most * 3 / 4;
            self.time.drain(..cut);
            for all in &mut self.values {
                all.drain(..cut);
            }
        }
    }
}

/// One live edit run and its sliders.
pub struct EditSession {
    link: Box<dyn SessionLink>,
    status: EditStatus,
    error: Option<Error>,
    /// Last line on standard error of a process that ended by itself.
    last_words: Option<String>,
    next_id: u64,
    asked: VecDeque<(u64, Asked)>,
    /// Simulated time reached, and the end of the requests under way.
    time: f64,
    planned: f64,
    /// Simulated time the clock allows and no request asked for.
    due: f64,
    step: f64,
    speed: f64,
    last_poll: Option<Instant>,
    last_advance: Option<Instant>,
    last_get: Option<Instant>,
    /// The samples up to here were asked for.
    got: f64,
    samples: Samples,
    /// Counts the changes of the samples.
    version: u64,
    notes: Vec<String>,
    sliders: Vec<EditSlider>,
}

impl EditSession {
    pub fn new(link: Box<dyn SessionLink>) -> Self {
        Self {
            link,
            status: EditStatus::Idle,
            error: None,
            last_words: None,
            next_id: 1,
            asked: VecDeque::new(),
            time: 0.0,
            planned: 0.0,
            due: 0.0,
            step: DEFAULT_STEP,
            speed: DEFAULT_SPEED,
            last_poll: None,
            last_advance: None,
            last_get: None,
            got: 0.0,
            samples: Samples::default(),
            version: 0,
            notes: Vec::new(),
            sliders: Vec::new(),
        }
    }

    pub fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        self.link.set_engine_setting(setting);
    }

    pub const fn status(&self) -> &EditStatus {
        &self.status
    }

    /// `STU110`, `STU111` or the error of the start.
    pub const fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// What a process that ended by itself wrote last.
    pub fn last_words(&self) -> Option<&str> {
        self.last_words.as_deref()
    }

    /// The process exists.
    pub const fn is_active(&self) -> bool {
        matches!(
            self.status,
            EditStatus::Loading | EditStatus::Running | EditStatus::Paused
        )
    }

    /// Simulated time reached, in s.
    pub const fn time(&self) -> f64 {
        self.time
    }

    /// Warnings of the netlist and notices of the run, the newest last.
    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    pub const fn step(&self) -> f64 {
        self.step
    }

    /// Longest simulated time of one request. Below [`MIN_STEP`] or not
    /// finite: refused with `false`, the old step stays.
    pub fn set_step(&mut self, step: f64) -> bool {
        let good = step.is_finite() && step >= MIN_STEP;
        if good {
            self.step = step;
        }
        good
    }

    pub const fn speed(&self) -> f64 {
        self.speed
    }

    /// Simulated seconds per real second; only values above 0 count.
    pub fn set_speed(&mut self, speed: f64) {
        if speed.is_finite() && speed > 0.0 {
            self.speed = speed;
            self.due = 0.0;
        }
    }

    pub fn sliders(&self) -> &[EditSlider] {
        &self.sliders
    }

    pub fn sliders_mut(&mut self) -> &mut [EditSlider] {
        &mut self.sliders
    }

    /// Adds a slider; a second one for the same value is refused.
    pub fn add_slider(&mut self, param: EditParam) {
        let new = EditSlider::new(param);
        if self.sliders.iter().all(|s| s.name() != new.name()) {
            self.sliders.push(new);
        }
    }

    /// No sliders (another case).
    pub fn clear_sliders(&mut self) {
        self.sliders.clear();
    }

    /// Changes the samples up to now; the panel draws them again.
    pub const fn version(&self) -> u64 {
        self.version
    }

    /// All samples read so far.
    pub fn waveform(&self) -> Waveform {
        let named = self.samples.names.iter().cloned();
        let signals = named.zip(self.samples.values.iter().cloned()).collect();
        Waveform::new("time", self.samples.time.clone(), signals)
    }

    fn ask(&mut self, asked: Asked, method: &str, params: &Value) {
        let id = self.next_id;
        self.next_id += 1;
        self.asked.push_back((id, asked));
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        self.link.send(&line.to_string());
    }

    fn waits_for(&self, wanted: &Asked) -> bool {
        self.asked.iter().any(|(_, asked)| asked == wanted)
    }

    /// Starts `case` at time 0. Values changed by sliders before are used.
    pub fn start(&mut self, case: &Path) {
        self.link.stop();
        self.asked.clear();
        self.error = None;
        self.last_words = None;
        self.time = 0.0;
        self.planned = 0.0;
        self.got = 0.0;
        self.last_get = None;
        self.notes.clear();
        self.samples = Samples::default();
        self.version += 1;
        self.rest_clock();
        match self.link.start() {
            Ok(()) => {
                self.status = EditStatus::Loading;
                let netlist = case.to_string_lossy();
                self.ask(Asked::Load, "load", &json!({"netlist": netlist}));
            }
            Err(error) => {
                self.status = EditStatus::Failed;
                self.error = Some(error);
            }
        }
    }

    /// The time from the last poll to now does not count.
    const fn rest_clock(&mut self) {
        self.due = 0.0;
        self.last_poll = None;
        self.last_advance = None;
    }

    pub fn pause(&mut self) {
        if self.status == EditStatus::Running {
            self.status = EditStatus::Paused;
            self.rest_clock();
        }
    }

    pub fn resume(&mut self) {
        if self.status == EditStatus::Paused {
            self.status = EditStatus::Running;
            self.error = None;
            self.rest_clock();
        }
    }

    /// Ends the process; curve and sliders stay.
    pub fn stop(&mut self) {
        if self.is_active() {
            self.link.stop();
            self.asked.clear();
            self.status = EditStatus::Stopped;
        }
    }

    /// Takes the shown value of slider `at` for the run (released, typed).
    /// Sent once; without a run it counts from the next start.
    pub fn commit(&mut self, at: usize) {
        let Some(slider) = self.sliders.get_mut(at) else {
            return;
        };
        let value = slider.shown;
        match self.status {
            EditStatus::Running | EditStatus::Paused => self.send_value(at, value),
            // Sent after the answer of `load`.
            _ => slider.value = value,
        }
    }

    fn send_value(&mut self, at: usize, value: f64) {
        let Some(slider) = self.sliders.get(at) else {
            return;
        };
        let params =
            json!({"element": slider.param.element, "key": slider.param.key, "value": value});
        self.ask(Asked::Set { at, value }, "set_param", &params);
    }

    /// Removes slider `at`. Its value goes back to the netlist at the next
    /// start. Not possible while a value waits for its answer: `false`.
    pub fn remove_slider(&mut self, at: usize) -> bool {
        let waits = self
            .asked
            .iter()
            .any(|(_, a)| matches!(a, Asked::Set { .. }));
        if waits || at >= self.sliders.len() {
            return false;
        }
        self.sliders.remove(at);
        true
    }

    fn note(&mut self, list: Option<&Value>) {
        let texts = list.and_then(Value::as_array).into_iter().flatten();
        for text in texts {
            let text = text
                .as_str()
                .map_or_else(|| text.to_string(), str::to_string);
            if !self.notes.contains(&text) {
                self.notes.push(text);
            }
        }
        let extra = self.notes.len().saturating_sub(MAX_NOTES);
        self.notes.drain(..extra);
    }

    /// Reads one line of the session.
    fn answer(&mut self, line: &str) {
        let Ok(line) = serde_json::from_str::<Value>(line) else {
            return;
        };
        let Some(id) = line.get("id").and_then(Value::as_u64) else {
            return;
        };
        let Some(at) = self.asked.iter().position(|(asked, _)| *asked == id) else {
            return;
        };
        let Some((_, asked)) = self.asked.remove(at) else {
            return;
        };
        if let Some(error) = line.get("error") {
            let text = error.get("message").and_then(Value::as_str);
            self.failed(&asked, text.unwrap_or("no message"));
            return;
        }
        let result = line.get("result").unwrap_or(&Value::Null);
        let time = result.get("time").and_then(Value::as_f64);
        match asked {
            Asked::Load => {
                let names = result.get("signals").and_then(Value::as_array);
                self.samples.names = names
                    .into_iter()
                    .flatten()
                    .filter_map(|n| n.as_str().map(str::to_string))
                    .collect();
                self.samples.values = vec![Vec::new(); self.samples.names.len()];
                self.note(result.get("warnings"));
                self.status = EditStatus::Running;
                self.rest_clock();
                for at in 0..self.sliders.len() {
                    let slider = &self.sliders[at];
                    if slider.value.to_bits() != slider.param.value.to_bits() {
                        self.send_value(at, slider.value);
                    }
                }
            }
            Asked::Advance => {
                self.time = self.time.max(time.unwrap_or(0.0));
                self.note(result.get("notices"));
            }
            Asked::Set { at, value } => {
                if let Some(slider) = self.sliders.get_mut(at) {
                    slider.value = value;
                }
            }
            Asked::Get => {
                self.samples.append(result);
                if let Some(last) = self.samples.time.last() {
                    // After a failed step the run is further than the last answer said.
                    self.time = self.time.max(*last);
                }
                self.version += 1;
            }
        }
    }

    /// `STU110`: the run pauses, all values stay as they were.
    fn failed(&mut self, asked: &Asked, text: &str) {
        // Later answers fail for the same reason: the first says it.
        if self.error.is_none() {
            self.error = Some(Error::LiveSession {
                text: text.to_string(),
            });
        }
        match asked {
            Asked::Load => {
                self.link.stop();
                self.asked.clear();
                self.status = EditStatus::Failed;
                return;
            }
            Asked::Set { at, .. } => {
                if let Some(slider) = self.sliders.get_mut(*at) {
                    slider.shown = slider.value;
                }
            }
            // Samples up to the failed step.
            Asked::Advance => self.got = -1.0,
            Asked::Get => {}
        }
        self.pause();
    }

    /// Reads the answers and asks for the next part of the run. Once per frame.
    pub fn poll(&mut self, now: Instant) {
        if !self.is_active() {
            return;
        }
        for line in self.link.lines() {
            self.answer(&line);
        }
        if let Some(end) = self.link.poll() {
            for line in self.link.lines() {
                self.answer(&line);
            }
            self.asked.clear();
            self.status = EditStatus::Failed;
            self.error = Some(Error::LiveSessionEnded {
                code: end.exit_code,
            });
            self.last_words = Some(error_line(&end.stderr)).filter(|line| !line.is_empty());
            return;
        }
        if !self.waits_for(&Asked::Advance) {
            self.planned = self.time;
        }
        if self.status == EditStatus::Running {
            self.advance(now);
        }
        self.get(now);
    }

    fn advance(&mut self, now: Instant) {
        let passed = self
            .last_poll
            .map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
        self.last_poll = Some(now);
        let under_way = self.planned - self.time;
        let most = (MAX_LAG * self.speed).max(self.step) - under_way;
        self.due = (self.due + passed.as_secs_f64() * self.speed).min(most.max(0.0));
        while self.due >= self.step {
            self.send_step(self.step, now);
        }
        let waited = self
            .last_advance
            .is_none_or(|last| now.saturating_duration_since(last) >= SEND_INTERVAL);
        if waited && self.due > 0.0 {
            self.send_step(self.due, now);
        }
    }

    fn send_step(&mut self, step: f64, now: Instant) {
        self.due -= step;
        self.last_advance = Some(now);
        let until = self.planned + step;
        if until > self.planned {
            self.planned = until;
            self.ask(Asked::Advance, "advance", &json!({"until": until}));
        }
    }

    /// Asks for new samples; in a pause until all are there.
    fn get(&mut self, now: Instant) {
        if self.status == EditStatus::Loading || self.got >= self.time {
            return;
        }
        if self.waits_for(&Asked::Get) {
            return;
        }
        let resting = self.status == EditStatus::Paused && !self.waits_for(&Asked::Advance);
        let waited = self
            .last_get
            .is_none_or(|last| now.saturating_duration_since(last) >= GET_INTERVAL);
        if resting || waited {
            self.got = self.time;
            self.last_get = Some(now);
            let from = self.samples.time.last().copied().unwrap_or(0.0);
            self.ask(Asked::Get, "get", &json!({"from": from}));
        }
    }

    /// How long until the next poll is useful; `None` when nothing runs.
    pub fn repaint_after(&self) -> Option<Duration> {
        match self.status {
            EditStatus::Paused if self.asked.is_empty() => Some(GET_INTERVAL),
            _ if self.is_active() => Some(SEND_INTERVAL),
            _ => None,
        }
    }
}

impl Drop for EditSession {
    fn drop(&mut self) {
        self.link.stop();
    }
}
