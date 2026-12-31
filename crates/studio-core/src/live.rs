// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Live Monte Carlo view (studio#022): reads the JSON lines of
//! `lohuwika run --mc <n> --live <target>` and keeps what the panel shows.
//! Studio computes no statistics: histograms, min, max, mean, σ, yield and
//! the worst runs are the ones of the last `mc_stats` line.
//!
//! Interface: LoHuWiKa `docs/api/live.md` (LoHuWiKa#112, owned by
//! LoHuWiKa). Studio uses:
//!
//! - `{"kind":"hello","live_version":1}` first. Another version: `STU221`.
//! - `mc_run`: `run`, `seed`, `error`. Values and measurements are in
//!   `mc_stats`, so Studio keeps only the seed and the counts.
//! - `mc_stats`: `done`, `total`, `meas` (`min`, `max`, `mean`, `sigma`,
//!   `hist` with 21 `edges` and 20 `counts`), `yield`, `worst`.
//! - `layout` and `error` of `lohuwika live` (studio#041): `live_layout`.
//! - Unknown kinds and keys are skipped, as the format asks.
//! - `board_rev` (LoHuWiKa#113, optional): a line of an older revision than
//!   the newest is ignored; a newer one replaces the runs. Only an `error`
//!   line keeps them: the board could not be read, so nothing new follows.
//!
//! Studio starts the analysis with `--live stdout`: every line arrives, also
//! for an analysis shorter than a TCP connect. A running stream on
//! `tcp:127.0.0.1:<port>` can be attached to.

use std::collections::{BTreeMap, VecDeque};
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpStream};
use std::path::{MAIN_SEPARATOR_STR, Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::Error;
use crate::format_value;
use crate::live_layout::{HIGHLIGHT_TIME, LayoutCheck, LiveProblem, layout_check, problem};
use crate::project::now_seconds;
use crate::project_tests::error_line;
use crate::report::{joined, spawn_line_reader};
use crate::run::{RESULT_EXTENSION, find_engine, utc_stamp};

/// The `live_version` Studio reads.
pub const LIVE_VERSION: u64 = 1;

/// Shortest time between two updates of the view (R4: at most 10 per second).
pub const UPDATE_INTERVAL: Duration = Duration::from_millis(100);

/// Most updates of the view in one second (R4).
pub const UPDATES_PER_SECOND: usize = 10;

/// Runs of a new analysis in the panel.
pub const DEFAULT_RUNS: u32 = 1000;

/// Runs `--mc` accepts (LoHuWiKa `docs/api/tolerance.md`).
pub const MAX_RUNS: u32 = 100_000;

/// Text of the panel when the stream has no finished run.
pub const NO_RUNS: &str = "no runs";

/// How long [`LiveSession::attach`] tries to connect.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);

/// Statistics of one measurement from `mc_stats`.
#[derive(Clone, Debug, PartialEq)]
pub struct MeasStats {
    pub name: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub mean: Option<f64>,
    pub sigma: Option<f64>,
    /// 21 bin edges from `min` to `max`.
    pub edges: Vec<f64>,
    /// 20 counts.
    pub counts: Vec<u64>,
}

/// One entry of `worst`.
#[derive(Clone, Debug, PartialEq)]
pub struct WorstRun {
    pub run: u64,
    pub check: String,
    /// Distance to the next limit as a part of the allowed width; below 0
    /// outside. `None`: no value.
    pub margin: Option<f64>,
}

/// An `mc_stats` line.
#[derive(Clone, Debug, PartialEq)]
pub struct McStats {
    pub done: u64,
    pub total: u64,
    /// Sorted by name.
    pub meas: Vec<MeasStats>,
    /// 0 to 1; `None` without a `.check`.
    pub yield_part: Option<f64>,
    pub worst: Vec<WorstRun>,
}

/// One line of the stream, as far as Studio reads it.
#[derive(Clone, Debug, PartialEq)]
pub enum LiveLine {
    /// `live_version` as JSON text (`1`, `"2"`, `null` when missing).
    Hello {
        version: String,
    },
    Run {
        run: u64,
        /// `None` with `.step`.
        seed: Option<u64>,
        failed: bool,
    },
    Stats(McStats),
    Layout(LayoutCheck),
    Problem(LiveProblem),
    /// A kind Studio does not know.
    Other,
}

/// A parsed line with its optional `board_rev`.
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    pub line: LiveLine,
    pub board_rev: Option<u64>,
}

fn number(value: Option<&Value>) -> Option<f64> {
    value.and_then(Value::as_f64)
}

fn meas_stats(name: &str, value: &Value) -> MeasStats {
    let hist = value.get("hist");
    let list = |key: &str| {
        hist.and_then(|h| h.get(key))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    MeasStats {
        name: name.to_string(),
        min: number(value.get("min")),
        max: number(value.get("max")),
        mean: number(value.get("mean")),
        sigma: number(value.get("sigma")),
        edges: list("edges").iter().filter_map(Value::as_f64).collect(),
        counts: list("counts").iter().filter_map(Value::as_u64).collect(),
    }
}

fn stats(object: &Value) -> McStats {
    let meas = object
        .get("meas")
        .and_then(Value::as_object)
        .map(|m| {
            let sorted: BTreeMap<&String, &Value> = m.iter().collect();
            sorted
                .into_iter()
                .map(|(name, value)| meas_stats(name, value))
                .collect()
        })
        .unwrap_or_default();
    let worst = object
        .get("worst")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|w| {
                    Some(WorstRun {
                        run: w.get("run")?.as_u64()?,
                        check: w.get("check")?.as_str()?.to_string(),
                        margin: number(w.get("margin")),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    McStats {
        done: object.get("done").and_then(Value::as_u64).unwrap_or(0),
        total: object.get("total").and_then(Value::as_u64).unwrap_or(0),
        meas,
        yield_part: number(object.get("yield")),
        worst,
    }
}

/// Parses one line. `None`: no JSON object (skipped like an unknown kind).
pub fn parse_live_line(text: &str) -> Option<Parsed> {
    let object: Value = serde_json::from_str(text.trim()).ok()?;
    if !object.is_object() {
        return None;
    }
    let board_rev = object.get("board_rev").and_then(Value::as_u64);
    let line = match object.get("kind").and_then(Value::as_str) {
        Some("hello") => LiveLine::Hello {
            version: object
                .get("live_version")
                .map_or_else(|| "null".to_string(), Value::to_string),
        },
        Some("mc_run") => match object.get("run").and_then(Value::as_u64) {
            Some(run) => LiveLine::Run {
                run,
                seed: object.get("seed").and_then(Value::as_u64),
                failed: object.get("error").is_some_and(|e| !e.is_null()),
            },
            None => LiveLine::Other,
        },
        Some("mc_stats") => LiveLine::Stats(stats(&object)),
        Some("layout") => layout_check(&object).map_or(LiveLine::Other, LiveLine::Layout),
        Some("error") => problem(&object).map_or(LiveLine::Other, LiveLine::Problem),
        _ => LiveLine::Other,
    };
    Some(Parsed { line, board_rev })
}

/// What the panel shows of one analysis.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveSummary {
    /// Last `mc_stats`; `None` before the first.
    pub stats: Option<McStats>,
    /// Seed of the analysis from the `mc_run` lines.
    pub seed: Option<u64>,
    /// `mc_run` lines read, and the failed ones among them.
    pub runs: u64,
    pub failed: u64,
    /// Newest `board_rev` read, also of an `error` line.
    pub board_rev: Option<u64>,
    /// `board_rev` of the runs above.
    runs_rev: Option<u64>,
    /// Last `layout` line per check, in the order the checks came.
    pub layout: Vec<LayoutCheck>,
    /// `error` lines of the newest board state.
    pub problems: Vec<LiveProblem>,
}

impl LiveSummary {
    /// No finished run to show (C4).
    pub fn no_runs(&self) -> bool {
        self.stats.as_ref().is_none_or(|s| s.done == 0)
    }

    /// `<done> of <total> runs`, or [`NO_RUNS`]; of `lohuwika live` with
    /// `board state <rev>` before it.
    pub fn progress_text(&self) -> String {
        if let Some(rev) = self.board_rev {
            return match &self.stats {
                Some(stats) => {
                    format!("board state {rev}, {} of {} runs", stats.done, stats.total)
                }
                None => format!("board state {rev}"),
            };
        }
        match &self.stats {
            Some(stats) if stats.done > 0 => {
                format!("{} of {} runs", stats.done, stats.total)
            }
            _ => NO_RUNS.to_string(),
        }
    }

    /// Forgets the runs; the layout tables stay until their next line.
    fn clear_runs(&mut self) {
        self.stats = None;
        self.seed = None;
        self.runs = 0;
        self.failed = 0;
    }

    /// Yield as text: `Yield 80.0 %`, `Yield -` without a `.check`.
    pub fn yield_text(&self) -> String {
        match self.stats.as_ref().and_then(|s| s.yield_part) {
            Some(part) => format!("Yield {:.1} %", part * 100.0),
            None => "Yield -".to_string(),
        }
    }

    /// Up to 10 worst runs, the worst first.
    pub fn worst(&self) -> &[WorstRun] {
        self.stats
            .as_ref()
            .map_or(&[], |s| &s.worst[..s.worst.len().min(10)])
    }
}

/// A number with 4 significant digits; `-` for none.
pub fn short_number(value: Option<f64>) -> String {
    match value {
        Some(v) if v.is_finite() => {
            let rounded: f64 = format!("{v:.3e}").parse().unwrap_or(v);
            format_value(rounded)
        }
        Some(v) => format!("{v}"),
        None => "-".to_string(),
    }
}

/// `min <v>  max <v>  mean <v>  σ <v>` of one measurement.
pub fn stats_line(meas: &MeasStats) -> String {
    format!(
        "min {}  max {}  mean {}  σ {}",
        short_number(meas.min),
        short_number(meas.max),
        short_number(meas.mean),
        short_number(meas.sigma)
    )
}

/// `run <k>  <check>  margin <m>` of one worst run.
pub fn worst_line(worst: &WorstRun) -> String {
    format!(
        "run {}  {}  margin {}",
        worst.run,
        worst.check,
        short_number(worst.margin)
    )
}

/// State of one stream, line by line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveState {
    hello: bool,
    /// `STU221`: nothing is shown and every further line is ignored.
    unsupported: Option<Error>,
    summary: LiveSummary,
    /// Lines read after `hello`.
    read: u64,
    /// Lines skipped: before `hello`, older `board_rev`, unknown.
    pub ignored: u64,
    /// The summary changed since [`Self::take_changed`].
    changed: bool,
}

impl LiveState {
    /// Reads one line of the stream.
    pub fn apply(&mut self, text: &str) {
        if self.unsupported.is_some() {
            self.ignored += 1;
            return;
        }
        let Some(parsed) = parse_live_line(text) else {
            self.ignored += 1;
            return;
        };
        if let LiveLine::Hello { version } = &parsed.line {
            if version.parse::<u64>().ok() == Some(LIVE_VERSION) {
                self.hello = true;
            } else {
                self.unsupported = Some(Error::LiveVersion {
                    version: version.clone(),
                });
                self.summary = LiveSummary::default();
                self.changed = true;
            }
            return;
        }
        if !self.hello {
            self.ignored += 1;
            return;
        }
        self.read += 1;
        // R5: only the newest board state is shown.
        if let Some(rev) = parsed.board_rev {
            if self.summary.board_rev.is_some_and(|newest| rev < newest) {
                self.ignored += 1;
                return;
            }
            if self.summary.board_rev != Some(rev) {
                self.summary.board_rev = Some(rev);
                self.summary.problems.clear();
            }
            let failed = matches!(parsed.line, LiveLine::Problem(_));
            if !failed && self.summary.runs_rev != Some(rev) {
                self.summary.runs_rev = Some(rev);
                self.summary.clear_runs();
            }
        }
        match parsed.line {
            LiveLine::Run { seed, failed, .. } => {
                self.summary.runs += 1;
                self.summary.failed += u64::from(failed);
                if seed.is_some() {
                    self.summary.seed = seed;
                }
            }
            LiveLine::Stats(stats) => self.summary.stats = Some(stats),
            LiveLine::Layout(mut new) => {
                new.board_rev = parsed.board_rev;
                new.line = self.read;
                let rows = &mut self.summary.layout;
                match rows.iter_mut().find(|row| row.check == new.check) {
                    Some(row) => *row = new,
                    None => rows.push(new),
                }
            }
            LiveLine::Problem(problem) => {
                if !self.summary.problems.contains(&problem) {
                    self.summary.problems.push(problem);
                }
            }
            LiveLine::Hello { .. } | LiveLine::Other => {
                self.ignored += 1;
                return;
            }
        }
        self.changed = true;
    }

    pub const fn summary(&self) -> &LiveSummary {
        &self.summary
    }

    /// `STU221` after a `hello` of another version.
    pub const fn unsupported(&self) -> Option<&Error> {
        self.unsupported.as_ref()
    }

    pub const fn has_hello(&self) -> bool {
        self.hello
    }

    /// Whether the summary changed since the last call.
    pub const fn take_changed(&mut self) -> bool {
        let changed = self.changed;
        self.changed = false;
        changed
    }

    /// The analysis ended with all its runs: the last `mc_stats` has `done`
    /// equal to `total`.
    pub fn complete(&self) -> bool {
        self.summary
            .stats
            .as_ref()
            .is_some_and(|s| s.done == s.total)
    }
}

/// Most entries of `times` in any one second (half-open window). Test
/// helper for R4: more than [`UPDATES_PER_SECOND`] is too many.
pub fn max_per_second(times: &[Instant]) -> usize {
    let mut sorted = times.to_vec();
    sorted.sort();
    let mut most = 0;
    let mut start = 0;
    for (end, time) in sorted.iter().enumerate() {
        while sorted
            .get(start)
            .is_some_and(|first| time.duration_since(*first) >= Duration::from_secs(1))
        {
            start += 1;
        }
        most = most.max(end + 1 - start);
    }
    most
}

/// A process of the live panel. Each kind runs at most once at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LiveJob {
    /// `run --mc <n> --live stdout <case>`.
    Analysis,
    /// `run --mc <run> --seed <seed> -o <dir>/ <case>`: the waveform of one run.
    Rerun,
}

impl LiveJob {
    const ALL: [Self; 2] = [Self::Analysis, Self::Rerun];

    const fn index(self) -> usize {
        match self {
            Self::Analysis => 0,
            Self::Rerun => 1,
        }
    }
}

/// How a process ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveEnd {
    /// `None`: ended by a signal.
    pub exit_code: Option<i32>,
    pub stderr: String,
}

/// Starts the `lohuwika` processes of the panel. Never blocks the caller.
pub trait LiveEngine {
    /// Starts `lohuwika <args>` as `job`. Errors leave the engine as it was.
    fn start(&mut self, job: LiveJob, args: &[OsString]) -> Result<(), Error>;
    /// Ends the process of `job`; it is gone when this returns.
    fn stop(&mut self, job: LiveJob);
    /// Lines of standard output of `job` since the last call.
    fn lines(&mut self, job: LiveJob) -> Vec<String>;
    /// `None` while running or idle; the end once, after it ended. All
    /// lines are given before or with the next [`Self::lines`].
    fn poll(&mut self, job: LiveJob) -> Option<LiveEnd>;
    /// New `lohuwika_path` setting, used from the next start.
    fn set_engine_setting(&mut self, _setting: Option<PathBuf>) {}
}

/// Reads `pipe` line by line on its own thread and sends every line. Keeps
/// nothing: a stream of 100 000 runs must not fill the memory.
pub(crate) fn send_lines(
    pipe: Option<impl Read + Send + 'static>,
    lines: Sender<String>,
) -> Option<JoinHandle<()>> {
    pipe.map(|pipe| {
        std::thread::spawn(move || {
            let _ = each_line(pipe, |line| lines.send(line).is_ok());
        })
    })
}

/// Reads `reader` line by line, without the line end, until its end, a read
/// error, or `each` gives `false`. `read_until` retries `Interrupted` itself.
fn each_line(reader: impl Read, mut each: impl FnMut(String) -> bool) -> std::io::Result<()> {
    let mut reader = BufReader::new(reader);
    let mut bytes = Vec::new();
    while reader.read_until(b'\n', &mut bytes)? > 0 {
        let line = String::from_utf8_lossy(&bytes).trim_end().to_string();
        bytes.clear();
        if !each(line) {
            break;
        }
    }
    Ok(())
}

struct Process {
    child: Child,
    stdout: Option<JoinHandle<()>>,
    stderr: Option<JoinHandle<String>>,
    lines: Receiver<String>,
}

/// [`LiveEngine`] that starts the `lohuwika` program.
pub struct CliLiveEngine {
    setting: Option<PathBuf>,
    env: Option<OsString>,
    path_var: Option<OsString>,
    active: [Option<Process>; 2],
    rest: [Vec<String>; 2],
}

impl CliLiveEngine {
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
            active: [None, None],
            rest: [Vec::new(), Vec::new()],
        }
    }

    /// Process id of `job`, while it runs.
    pub fn process_id(&self, job: LiveJob) -> Option<u32> {
        self.active[job.index()].as_ref().map(|p| p.child.id())
    }
}

impl LiveEngine for CliLiveEngine {
    fn start(&mut self, job: LiveJob, args: &[OsString]) -> Result<(), Error> {
        if self.active[job.index()].is_some() {
            return Err(Error::RunActive);
        }
        let engine = find_engine(
            self.setting.as_deref(),
            self.env.as_deref(),
            self.path_var.as_deref(),
        )?;
        let mut child = Command::new(&engine)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| Error::CannotStartEngine {
                path: engine,
                reason: error.to_string(),
            })?;
        let (send, lines) = channel();
        let stdout = send_lines(child.stdout.take(), send);
        // Standard error is small (notices, the statistics table): kept whole.
        let stderr = spawn_line_reader(child.stderr.take(), channel().0);
        self.rest[job.index()].clear();
        self.active[job.index()] = Some(Process {
            child,
            stdout,
            stderr,
            lines,
        });
        Ok(())
    }

    fn stop(&mut self, job: LiveJob) {
        let Some(mut process) = self.active[job.index()].take() else {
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

    fn lines(&mut self, job: LiveJob) -> Vec<String> {
        let mut lines = std::mem::take(&mut self.rest[job.index()]);
        if let Some(process) = &self.active[job.index()] {
            lines.extend(process.lines.try_iter());
        }
        lines
    }

    fn poll(&mut self, job: LiveJob) -> Option<LiveEnd> {
        let process = self.active[job.index()].as_mut()?;
        let code = match process.child.try_wait() {
            Ok(None) => return None,
            Ok(Some(status)) => status.code(),
            Err(_) => None,
        };
        let process = self.active[job.index()].take()?;
        if let Some(thread) = process.stdout {
            let _ = thread.join();
        }
        let stderr = joined(process.stderr);
        // The reader ended: every line is in the channel now.
        self.rest[job.index()].extend(process.lines.try_iter());
        Some(LiveEnd {
            exit_code: code,
            stderr,
        })
    }

    fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        self.setting = setting;
    }
}

impl Drop for CliLiveEngine {
    /// Studio closed: no orphan process.
    fn drop(&mut self) {
        for job in LiveJob::ALL {
            self.stop(job);
        }
    }
}

/// Message of the TCP reader thread.
enum TcpMessage {
    Line(String),
    /// End of the stream: `None` closed by the other side, else the I/O error.
    End(Option<String>),
}

/// An attached `tcp:127.0.0.1:<port>` stream.
struct TcpFeed {
    stream: TcpStream,
    messages: Receiver<TcpMessage>,
    thread: Option<JoinHandle<()>>,
}

impl TcpFeed {
    fn connect(port: u16) -> Result<Self, Error> {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let failed = |error: &std::io::Error| Error::LiveConnect {
            port,
            reason: error.to_string(),
        };
        let stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)
            .map_err(|error| failed(&error))?;
        let reader = stream.try_clone().map_err(|error| failed(&error))?;
        let (send, messages) = channel();
        let thread = std::thread::spawn(move || {
            let read = each_line(reader, |line| send.send(TcpMessage::Line(line)).is_ok());
            // Receiver gone: this send fails too, as nobody reads the end.
            let _ = send.send(TcpMessage::End(read.err().map(|error| error.to_string())));
        });
        Ok(Self {
            stream,
            messages,
            thread: Some(thread),
        })
    }

    fn close(&mut self) {
        let _ = self.stream.shutdown(Shutdown::Both);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for TcpFeed {
    fn drop(&mut self) {
        self.close();
    }
}

/// Where the lines come from.
enum Source {
    None,
    /// Started by Studio: [`LiveJob::Analysis`] of the engine.
    Engine,
    Tcp(TcpFeed),
}

/// State of the stream as the status line shows it.
#[derive(Clone, Debug, PartialEq)]
pub enum LiveStatus {
    Idle,
    Running,
    /// All runs arrived.
    Finished,
    /// Ended by the user.
    Stopped,
    /// `STU220` (stream ended early), `STU221` (version), `STU222`
    /// (connect) or a start error. The last state stays visible.
    Failed(Error),
}

/// The live panel's analysis: one stream at a time, a throttled view, and
/// the rerun of one run for the waveform.
pub struct LiveSession {
    engine: Box<dyn LiveEngine>,
    source: Source,
    state: LiveState,
    status: LiveStatus,
    /// What the panel shows; updated at most every `interval` (R4).
    shown: LiveSummary,
    interval: Duration,
    last_update: Option<Instant>,
    /// When the shown line (its number) of a check appeared.
    appeared: BTreeMap<String, (u64, Instant)>,
    /// Times of the last updates of `shown`, for the R4 tests.
    updates: VecDeque<Instant>,
    /// Netlist of the analysis Studio started; `None` when attached.
    case: Option<PathBuf>,
    /// Folder of the reruns of this analysis.
    rerun_dir: Option<PathBuf>,
    /// Result file the running rerun writes.
    rerun: Option<PathBuf>,
    rerun_error: Option<Error>,
    /// Result of a finished rerun, until taken.
    opened: Option<PathBuf>,
}

/// Kept update times: enough to see more than 10 in one second.
const UPDATE_LOG: usize = 1000;

/// Shortest wait of [`LiveSession::repaint_after`].
const MIN_REPAINT: Duration = Duration::from_millis(10);

impl LiveSession {
    pub fn new(engine: Box<dyn LiveEngine>) -> Self {
        Self {
            engine,
            source: Source::None,
            state: LiveState::default(),
            status: LiveStatus::Idle,
            shown: LiveSummary::default(),
            interval: UPDATE_INTERVAL,
            last_update: None,
            appeared: BTreeMap::new(),
            updates: VecDeque::new(),
            case: None,
            rerun_dir: None,
            rerun: None,
            rerun_error: None,
            opened: None,
        }
    }

    /// Another shortest time between two updates. Tests only: `ZERO`
    /// updates on every line, which R4 forbids.
    #[must_use]
    pub const fn with_interval(mut self, interval: Duration) -> Self {
        self.interval = interval;
        self
    }

    pub fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        self.engine.set_engine_setting(setting);
    }

    pub const fn status(&self) -> &LiveStatus {
        &self.status
    }

    /// What the panel shows now.
    pub const fn shown(&self) -> &LiveSummary {
        &self.shown
    }

    /// State with every line read so far (not throttled).
    pub const fn state(&self) -> &LiveState {
        &self.state
    }

    /// Times of the last updates of [`Self::shown`].
    pub fn update_times(&self) -> Vec<Instant> {
        self.updates.iter().copied().collect()
    }

    /// How much longer the changed values of `check` are highlighted;
    /// `None`: not highlighted.
    pub fn highlight_left(&self, check: &str, now: Instant) -> Option<Duration> {
        let (_, since) = self.appeared.get(check)?;
        HIGHLIGHT_TIME
            .checked_sub(now.saturating_duration_since(*since))
            .filter(|left| !left.is_zero())
    }

    pub const fn is_running(&self) -> bool {
        matches!(self.status, LiveStatus::Running)
    }

    /// Netlist of the analysis Studio started.
    pub fn case(&self) -> Option<&Path> {
        self.case.as_deref()
    }

    /// A rerun for the waveform runs now.
    pub const fn rerun_running(&self) -> bool {
        self.rerun.is_some()
    }

    pub const fn rerun_error(&self) -> Option<&Error> {
        self.rerun_error.as_ref()
    }

    /// Result file of a finished rerun, once (the app opens it).
    pub const fn take_opened(&mut self) -> Option<PathBuf> {
        self.opened.take()
    }

    /// Arguments of the analysis: `run --mc <runs> --live stdout <case>`.
    pub fn analysis_args(case: &Path, runs: u32) -> Vec<OsString> {
        vec![
            "run".into(),
            "--mc".into(),
            runs.to_string().into(),
            "--live".into(),
            "stdout".into(),
            case.into(),
        ]
    }

    /// Arguments of the rerun of `run`: `run --mc <run> --seed <seed> -o <dir>/ <case>`.
    /// LoHuWiKa gives this run again as the last one and writes
    /// `<dir>/<run>.csv` (LoHuWiKa `docs/api/step.md`, `-o <dir>/`).
    pub fn rerun_args(case: &Path, run: u64, seed: u64, dir: &Path) -> Vec<OsString> {
        let mut out = dir.as_os_str().to_owned();
        out.push(MAIN_SEPARATOR_STR);
        vec![
            "run".into(),
            "--mc".into(),
            run.to_string().into(),
            "--seed".into(),
            seed.to_string().into(),
            "-o".into(),
            out,
            case.into(),
        ]
    }

    fn reset(&mut self) {
        self.close_source();
        self.stop_rerun();
        self.state = LiveState::default();
        self.shown = LiveSummary::default();
        self.last_update = None;
        self.appeared.clear();
        self.updates.clear();
        self.case = None;
        self.rerun_dir = None;
        self.rerun = None;
        self.rerun_error = None;
        self.opened = None;
    }

    fn close_source(&mut self) {
        match std::mem::replace(&mut self.source, Source::None) {
            Source::Engine => self.engine.stop(LiveJob::Analysis),
            Source::Tcp(mut feed) => feed.close(),
            Source::None => {}
        }
    }

    /// Starts `runs` Monte Carlo runs of `case`. Reruns go to a new folder
    /// in `results_dir`. The state of the last stream is cleared.
    pub fn start(&mut self, case: &Path, runs: u32, results_dir: &Path) {
        self.reset();
        let runs = runs.clamp(1, MAX_RUNS);
        match self
            .engine
            .start(LiveJob::Analysis, &Self::analysis_args(case, runs))
        {
            Ok(()) => {
                let stem = case
                    .file_stem()
                    .map_or_else(|| "case".to_string(), |s| s.to_string_lossy().into_owned());
                self.source = Source::Engine;
                self.case = Some(case.to_path_buf());
                self.rerun_dir =
                    Some(results_dir.join(format!("{stem}-mc-{}", utc_stamp(now_seconds()))));
                self.status = LiveStatus::Running;
            }
            Err(error) => self.status = LiveStatus::Failed(error),
        }
    }

    /// Attaches to a stream on `127.0.0.1:<port>`. The state of the last
    /// stream is cleared. Waveforms need the netlist: none when attached.
    pub fn attach(&mut self, port: u16) {
        self.reset();
        match TcpFeed::connect(port) {
            Ok(feed) => {
                self.source = Source::Tcp(feed);
                self.status = LiveStatus::Running;
            }
            Err(error) => self.status = LiveStatus::Failed(error),
        }
    }

    /// Ends the stream; the last state stays visible.
    pub fn stop(&mut self) {
        if self.is_running() {
            self.close_source();
            self.status = LiveStatus::Stopped;
            self.publish(Instant::now());
        }
    }

    /// Whether [`Self::open_run`] can give the waveform of a run.
    pub const fn can_open_runs(&self) -> bool {
        self.case.is_some() && self.shown.seed.is_some()
    }

    /// Waveform of `run` (R2): runs it again with the seed of the analysis,
    /// or takes the file of an earlier rerun. The file comes from
    /// [`Self::take_opened`].
    pub fn open_run(&mut self, run: u64) {
        self.rerun_error = None;
        let (Some(case), Some(seed), Some(dir)) =
            (self.case.clone(), self.shown.seed, self.rerun_dir.clone())
        else {
            return;
        };
        let file = dir.join(format!("{run}.{RESULT_EXTENSION}"));
        if self.rerun.as_deref() != Some(file.as_path()) && file.is_file() {
            self.opened = Some(file);
            return;
        }
        self.stop_rerun();
        if let Err(error) = fs::create_dir_all(&dir) {
            self.rerun_error = Some(Error::cannot_write(&dir, &error));
            return;
        }
        match self
            .engine
            .start(LiveJob::Rerun, &Self::rerun_args(&case, run, seed, &dir))
        {
            Ok(()) => self.rerun = Some(file),
            Err(error) => self.rerun_error = Some(error),
        }
    }

    fn stop_rerun(&mut self) {
        if let Some(file) = self.rerun.take() {
            self.engine.stop(LiveJob::Rerun);
            // Killed while writing: an incomplete file must not be taken later.
            let _ = fs::remove_file(file);
        }
    }

    fn publish(&mut self, now: Instant) {
        self.shown = self.state.summary().clone();
        for row in &self.shown.layout {
            let known = self.appeared.get(&row.check).map(|(line, _)| *line);
            if known != Some(row.line) {
                self.appeared.insert(row.check.clone(), (row.line, now));
            }
        }
        self.last_update = Some(now);
        if self.updates.len() == UPDATE_LOG {
            self.updates.pop_front();
        }
        self.updates.push_back(now);
    }

    fn ended(&mut self, reason: String) {
        self.source = Source::None;
        if self.state.unsupported().is_none() {
            self.status = if self.state.complete() {
                LiveStatus::Finished
            } else {
                LiveStatus::Failed(Error::LiveEnded { reason })
            };
        }
    }

    fn engine_reason(end: &LiveEnd) -> String {
        let line = error_line(&end.stderr);
        if !line.is_empty() {
            return line;
        }
        match end.exit_code {
            Some(code) => format!("lohuwika exited with code {code}"),
            None => "lohuwika ended without exit code".to_string(),
        }
    }

    fn read_source(&mut self) {
        match &mut self.source {
            Source::None => {}
            Source::Engine => {
                for line in self.engine.lines(LiveJob::Analysis) {
                    self.state.apply(&line);
                }
                if let Some(end) = self.engine.poll(LiveJob::Analysis) {
                    for line in self.engine.lines(LiveJob::Analysis) {
                        self.state.apply(&line);
                    }
                    self.ended(Self::engine_reason(&end));
                }
            }
            Source::Tcp(feed) => {
                let mut end = None;
                loop {
                    match feed.messages.try_recv() {
                        Ok(TcpMessage::Line(line)) => self.state.apply(&line),
                        Ok(TcpMessage::End(error)) => {
                            end = Some(error.unwrap_or_else(|| "connection closed".to_string()));
                            break;
                        }
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            end = Some("connection closed".to_string());
                            break;
                        }
                    }
                }
                if let Some(reason) = end {
                    self.ended(reason);
                }
            }
        }
        if let Some(error) = self.state.unsupported()
            && self.is_running()
        {
            // STU221: nothing is shown, so the stream is of no use.
            self.status = LiveStatus::Failed(error.clone());
            self.close_source();
        }
    }

    fn poll_rerun(&mut self) {
        let Some(file) = self.rerun.clone() else {
            return;
        };
        let _ = self.engine.lines(LiveJob::Rerun);
        let Some(end) = self.engine.poll(LiveJob::Rerun) else {
            return;
        };
        self.rerun = None;
        if file.is_file() {
            self.opened = Some(file);
        } else {
            self.rerun_error = Some(Error::RunFailed {
                line: Self::engine_reason(&end),
            });
        }
    }

    /// Reads the new lines and updates the view at most every interval
    /// (R4); at the end of the stream at once. Once per frame.
    pub fn poll(&mut self, now: Instant) {
        let was_running = self.is_running();
        self.read_source();
        self.poll_rerun();
        let changed = self.state.take_changed();
        let ended = was_running && !self.is_running();
        let due = self
            .last_update
            .is_none_or(|last| now.duration_since(last) >= self.interval);
        if ended || (changed && due) {
            self.publish(now);
        } else if changed {
            // Not shown yet: the next due poll takes it.
            self.state.changed = true;
        }
    }

    /// How long until the next poll is useful; `None` when nothing runs and
    /// nothing is highlighted.
    pub fn repaint_after(&self, now: Instant) -> Option<Duration> {
        if !self.is_running() && self.rerun.is_none() {
            // The highlight has to go off after the end of the stream too.
            let checks = self.appeared.keys();
            return checks.filter_map(|c| self.highlight_left(c, now)).min();
        }
        let since = self.last_update.map(|last| now.duration_since(last));
        let wait = since.map_or(Duration::ZERO, |since| self.interval.saturating_sub(since));
        Some(wait.max(MIN_REPAINT))
    }
}

impl Drop for LiveSession {
    fn drop(&mut self) {
        self.close_source();
        self.stop_rerun();
    }
}
