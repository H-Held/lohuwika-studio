// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Project tests (studio#019): the `[[tests]]` of the project file
//! `<name>.lohuwika.toml`, run one by one with `lohuwika test`. Studio only lists
//! the tests and reads the verdicts; checking, measuring and PASS/FAIL come
//! from LoHuWiKa.
//!
//! Interface: LoHuWiKa `docs/api/test.md` (LoHuWiKa#141, owned by LoHuWiKa).
//! Studio uses:
//!
//! - `lohuwika test <project file> --test <name> --json -o <result.csv>`: one
//!   call per test, because `-o` needs exactly one `--test` (E1443).
//! - stdout: test report 1.0, one JSON line. Read first, whatever the exit
//!   code: exit 1 with a test in `error` still has a valid report.
//! - No JSON: exit 0 or 3 is `STU191`; other codes are a crash or an engine
//!   error, shown with the error line of stderr ([`error_line`]).
//! - No `--threads`: the engine has none yet (test.md "Not yet", LoHuWiKa#008)
//!   and rejects it with exit 2.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::Error;
use crate::project::{PROJECT_FILE, now_seconds};
use crate::report::joined;
use crate::run::{EXIT_CHECKS_FAILED, find_engine, reserve_result};
use crate::run_report::{array_field, missing, number_field, text_field};

/// Ending of the project file that holds `[[tests]]` (as LoHuWiKa#096 reads it).
pub const TESTS_FILE_SUFFIX: &str = ".lohuwika.toml";

/// Ending before the rename; still found, as by `lohuwika test`.
pub const TESTS_FILE_SUFFIX_OLD: &str = ".mspice.toml"; // alter-name-fallback

/// Panel text of a project without tests (edge case of studio#019).
pub const NO_TESTS: &str = "No [[tests]] in this project";

/// Test report format MAJOR that Studio reads.
pub const TEST_REPORT_MAJOR: &str = "1";

/// One `[[tests]]` entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectTest {
    /// Project file the test is in.
    pub file: PathBuf,
    pub name: String,
    /// `probe` of every `expect` entry, in file order, each once.
    pub probes: Vec<String>,
}

/// The only project file (`*.lohuwika.toml`, old ending also) in
/// `project_dir`; `None` if there is none. Several: `STU190`, as
/// `lohuwika report` and `lohuwika test` (E1303).
pub fn tests_file(project_dir: &Path) -> Result<Option<PathBuf>, Error> {
    let mut files: Vec<PathBuf> = fs::read_dir(project_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| {
            path.file_name().is_some_and(|n| {
                let n = n.to_string_lossy();
                // The check copy of the stimulus editor (studio#020) is no project file.
                !n.starts_with(crate::CHECK_COPY_PREFIX)
                    && (n.ends_with(TESTS_FILE_SUFFIX) || n.ends_with(TESTS_FILE_SUFFIX_OLD))
            })
        })
        .collect();
    files.sort();
    if files.len() > 1 {
        let names: Vec<String> = files.iter().map(|f| file_name(f)).collect();
        return Err(Error::TestsUnreadable {
            path: project_dir.to_path_buf(),
            reason: format!("several project files ({})", names.join(", ")),
        });
    }
    Ok(files.pop())
}

/// Tests of the project in `project_dir`, in file order. No project file, or
/// no `[[tests]]`: empty list. Unreadable or invalid file: `STU190`.
pub fn project_tests(project_dir: &Path) -> Result<Vec<ProjectTest>, Error> {
    let Some(file) = tests_file(project_dir)? else {
        return Ok(Vec::new());
    };
    let bad = |reason: String| Error::TestsUnreadable {
        path: file.clone(),
        reason,
    };
    let text = fs::read_to_string(&file).map_err(|e| bad(e.to_string()))?;
    parse_tests(&file, &text).map_err(bad)
}

fn parse_tests(file: &Path, text: &str) -> Result<Vec<ProjectTest>, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| e.message().to_string())?;
    let Some(entries) = table.get("tests") else {
        return Ok(Vec::new());
    };
    let entries = entries
        .as_array()
        .ok_or_else(|| "'tests' must be [[tests]] tables".to_string())?;
    let mut tests: Vec<ProjectTest> = Vec::new();
    for (n, entry) in entries.iter().enumerate() {
        let number = n + 1;
        let name = entry
            .get("name")
            .and_then(toml::Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .ok_or_else(|| format!("test {number} has no name"))?;
        if tests.iter().any(|t| t.name == name) {
            return Err(format!("test name '{name}' given twice"));
        }
        let mut probes: Vec<String> = Vec::new();
        let expects = entry.get("expect").and_then(toml::Value::as_array);
        for probe in expects
            .into_iter()
            .flatten()
            .filter_map(|e| e.get("probe").and_then(toml::Value::as_str))
        {
            if !probes.iter().any(|p| p == probe) {
                probes.push(probe.to_string());
            }
        }
        tests.push(ProjectTest {
            file: file.to_path_buf(),
            name: name.to_string(),
            probes,
        });
    }
    Ok(tests)
}

/// CPU limit of the project: `threads = <n>` (n from 1) in
/// `studio-project.toml`. `"auto"`, missing or invalid: `None` (all cores).
/// Parsed as studio#006 does ([`crate::Threads::from_value`]).
/// Not passed to `lohuwika test` yet: it has no `--threads` (LoHuWiKa#008);
/// tests run on all cores until then.
pub fn project_threads(project_dir: &Path) -> Option<u32> {
    let text = fs::read_to_string(project_dir.join(PROJECT_FILE)).ok()?;
    let table: toml::Table = text.parse().ok()?;
    crate::Threads::from_value(table.get(crate::THREADS_KEY))
        .ok()?
        .count()
}

/// One test to run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestRequest {
    pub file: PathBuf,
    pub name: String,
    /// Result CSV for the waveform, reserved by the caller.
    pub result: PathBuf,
    /// Part libraries, one `--library` each (studio#046): devices of the
    /// project file need them (E1516 without).
    pub libraries: Vec<PathBuf>,
}

/// Arguments of `lohuwika` for `request`.
pub fn test_args(request: &TestRequest) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![
        "test".into(),
        request.file.clone().into(),
        "--test".into(),
        request.name.clone().into(),
    ];
    for library in &request.libraries {
        args.push("--library".into());
        args.push(library.clone().into());
    }
    args.extend(["--json".into(), "-o".into(), request.result.clone().into()]);
    args
}

/// How the engine process ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestEnd {
    /// `None`: ended by a signal.
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    /// Ended by [`TestEngine::stop`].
    pub stopped: bool,
    /// Wall time from start to end.
    pub elapsed: Duration,
}

/// Runs one test at a time as its own process. Never blocks the caller.
pub trait TestEngine {
    /// Starts a test. Errors leave the engine as it was.
    fn start(&mut self, request: &TestRequest) -> Result<(), Error>;
    /// Ends the running process; the next `poll` gives its end.
    fn stop(&mut self);
    /// `None` while running or idle; the end once, after it ended.
    fn poll(&mut self) -> Option<TestEnd>;
    /// New `lohuwika_path` setting, used from the next `start`.
    fn set_engine_setting(&mut self, _setting: Option<PathBuf>) {}
    /// Part libraries for the tests of `project_dir`; none by default.
    fn libraries(&self, _project_dir: &Path) -> Vec<PathBuf> {
        Vec::new()
    }
}

struct Process {
    child: Child,
    stdout: Option<JoinHandle<String>>,
    stderr: Option<JoinHandle<String>>,
    started: Instant,
    stopping: bool,
}

/// [`TestEngine`] that starts the `lohuwika` program.
pub struct CliTestEngine {
    setting: Option<PathBuf>,
    env: Option<OsString>,
    path_var: Option<OsString>,
    active: Option<Process>,
}

impl CliTestEngine {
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
        }
    }

    /// Whether a process is running now (also while it is being stopped).
    pub const fn is_active(&self) -> bool {
        self.active.is_some()
    }
}

/// Reads a pipe to its end on its own thread: a full pipe would stop the engine.
fn drain(pipe: Option<impl Read + Send + 'static>) -> Option<JoinHandle<String>> {
    pipe.map(|mut pipe| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = pipe.read_to_end(&mut bytes);
            String::from_utf8_lossy(&bytes).into_owned()
        })
    })
}

impl TestEngine for CliTestEngine {
    fn start(&mut self, request: &TestRequest) -> Result<(), Error> {
        if self.active.is_some() {
            return Err(Error::RunActive);
        }
        let engine = find_engine(
            self.setting.as_deref(),
            self.env.as_deref(),
            self.path_var.as_deref(),
        )?;
        let mut child = Command::new(&engine)
            .args(test_args(request))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| Error::CannotStartEngine {
                path: engine,
                reason: error.to_string(),
            })?;
        let stdout = drain(child.stdout.take());
        let stderr = drain(child.stderr.take());
        self.active = Some(Process {
            child,
            stdout,
            stderr,
            started: Instant::now(),
            stopping: false,
        });
        Ok(())
    }

    fn stop(&mut self) {
        if let Some(active) = self.active.as_mut()
            && !active.stopping
        {
            // Ends the process at once, as a run (studio#004).
            let _ = active.child.kill();
            active.stopping = true;
        }
    }

    fn poll(&mut self) -> Option<TestEnd> {
        let active = self.active.as_mut()?;
        let status = match active.child.try_wait() {
            Ok(None) => return None,
            Ok(Some(status)) => status.code(),
            Err(_) => None,
        };
        let active = self.active.take()?;
        Some(TestEnd {
            exit_code: status,
            stdout: joined(active.stdout),
            stderr: joined(active.stderr),
            stopped: active.stopping,
            elapsed: active.started.elapsed(),
        })
    }

    fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        self.setting = setting;
    }

    /// The lookup of the stimulus editor (studio#020), with this engine's
    /// setting, `LOHUWIKA_BIN` and `PATH`.
    fn libraries(&self, project_dir: &Path) -> Vec<PathBuf> {
        crate::project_libraries_with(
            project_dir,
            self.setting.as_deref(),
            self.env.as_deref(),
            self.path_var.as_deref(),
        )
    }
}

impl Drop for CliTestEngine {
    /// Studio closed while a test runs: end the process, no orphan.
    fn drop(&mut self) {
        if let Some(mut active) = self.active.take() {
            let _ = active.child.kill();
            let _ = active.child.wait();
        }
    }
}

/// Status of a test row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestStatus {
    NotRun,
    Queued,
    Running,
    Pass,
    Fail,
    /// The engine crashed or its output cannot be read.
    Error,
    Stopped,
}

impl TestStatus {
    /// Text in the status column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotRun => "not run",
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Error => "error",
            Self::Stopped => "stopped",
        }
    }

    /// Final status: the test ran to an end.
    pub const fn is_final(self) -> bool {
        matches!(self, Self::Pass | Self::Fail | Self::Error | Self::Stopped)
    }
}

/// First failing check of a test, as LoHuWiKa reports it.
#[derive(Clone, Debug, PartialEq)]
pub struct TestFailure {
    pub check: String,
    /// Probed signal of the check, if any.
    pub probe: Option<String>,
    /// `None`: undefined.
    pub value: Option<f64>,
    pub unit: String,
    /// Time of the failure in s; `None`: none (e.g. a limit over the whole run).
    pub time: Option<f64>,
}

/// One test of a test report.
#[derive(Clone, Debug, PartialEq)]
pub struct TestVerdict {
    pub name: String,
    /// `Pass`, `Fail` or `Error`.
    pub status: TestStatus,
    pub duration: Option<Duration>,
    pub failure: Option<TestFailure>,
    /// Engine message of an `error` test.
    pub message: Option<String>,
}

/// Reads the JSON on stdout of `lohuwika test --json`. Unreadable: `STU191`;
/// MAJOR not 1: `STU192`.
pub fn parse_test_report(text: &str) -> Result<Vec<TestVerdict>, Error> {
    let bad = |reason: String| Error::TestOutputUnreadable { reason };
    let root: Value =
        serde_json::from_str(text).map_err(|error| bad(format!("invalid JSON: {error}")))?;
    let version = text_field(&root, "test_report_version").map_err(&bad)?;
    if version.split('.').next() != Some(TEST_REPORT_MAJOR) {
        return Err(Error::TestReportVersion { version });
    }
    array_field(&root, "tests")
        .map_err(&bad)?
        .iter()
        .map(verdict)
        .collect::<Result<Vec<_>, String>>()
        .map_err(bad)
}

fn verdict(value: &Value) -> Result<TestVerdict, String> {
    let status = match text_field(value, "status")?.as_str() {
        "pass" => TestStatus::Pass,
        "fail" => TestStatus::Fail,
        "error" => TestStatus::Error,
        other => return Err(format!("unknown status '{other}'")),
    };
    let duration = match value.get("duration_ms") {
        None | Some(Value::Null) => None,
        Some(ms) => Some(Duration::from_secs_f64(
            ms.as_f64()
                .filter(|ms| ms.is_finite() && *ms >= 0.0)
                .ok_or_else(|| missing("duration_ms"))?
                / 1000.0,
        )),
    };
    let failure = match value.get("failure") {
        None | Some(Value::Null) => None,
        Some(f) => Some(TestFailure {
            check: text_field(f, "check")?,
            probe: f.get("probe").and_then(Value::as_str).map(str::to_string),
            value: number_field(f, "value")?,
            unit: f
                .get("unit")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            time: match f.get("time") {
                None => None,
                Some(_) => number_field(f, "time")?,
            },
        }),
    };
    Ok(TestVerdict {
        name: text_field(value, "name")?,
        status,
        duration,
        failure,
        message: value
            .get("message")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}

/// Last non-empty line of the engine's standard error.
pub fn last_line(text: &str) -> String {
    text.lines()
        .rev()
        .map(str::trim_end)
        .find(|line| !line.is_empty())
        .unwrap_or("")
        .to_string()
}

/// Error line of the engine's standard error: the last non-empty line, but
/// for a command line error (exit 2) the line before the closing
/// `Run '<program> --help' for usage.`.
pub fn error_line(text: &str) -> String {
    text.lines()
        .rev()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .find(|line| !(line.starts_with("Run '") && line.ends_with("--help' for usage.")))
        .unwrap_or("")
        .to_string()
}

/// Row of the test table.
#[derive(Clone, Debug, PartialEq)]
pub struct TestRow {
    pub test: ProjectTest,
    pub status: TestStatus,
    pub duration: Option<Duration>,
    pub failure: Option<TestFailure>,
    /// Error text of an `error` row: `exit code <n>: <last stderr line>` or an
    /// error line.
    pub detail: Option<String>,
    /// Result CSV of a `pass` or `fail` run.
    pub result: Option<PathBuf>,
}

impl TestRow {
    const fn new(test: ProjectTest) -> Self {
        Self {
            test,
            status: TestStatus::NotRun,
            duration: None,
            failure: None,
            detail: None,
            result: None,
        }
    }

    fn reset(&mut self, status: TestStatus) {
        self.status = status;
        self.duration = None;
        self.failure = None;
        self.detail = None;
        self.result = None;
    }

    /// Where the waveform opens on a click (R3): result and failing time, only
    /// for `fail` with a time.
    pub fn failing_time(&self) -> Option<(&Path, f64)> {
        if self.status != TestStatus::Fail {
            return None;
        }
        let time = self.failure.as_ref()?.time?;
        Some((self.result.as_deref()?, time))
    }

    /// Signals to show for a failure: the failing probe first, then the
    /// test's other probes.
    pub fn signals(&self) -> Vec<String> {
        let mut list: Vec<String> = self
            .failure
            .as_ref()
            .and_then(|f| f.probe.clone())
            .into_iter()
            .collect();
        for probe in &self.test.probes {
            if !list.iter().any(|p| p.eq_ignore_ascii_case(probe)) {
                list.push(probe.clone());
            }
        }
        list
    }
}

/// Sets `row` from the end of its process; removes the result when it is of no use.
fn finish_row(row: &mut TestRow, end: &TestEnd, result: Option<PathBuf>) {
    let drop_result = |result: Option<PathBuf>| {
        if let Some(path) = result {
            let _ = fs::remove_file(path);
        }
    };
    if end.stopped {
        row.reset(TestStatus::Stopped);
        drop_result(result);
        return;
    }
    // JSON first: exit 1 with a test in `error` has a valid report too.
    let report = parse_test_report(&end.stdout);
    let ran = end
        .exit_code
        .is_some_and(|code| code == 0 || code == EXIT_CHECKS_FAILED);
    if !ran && report.is_err() {
        row.reset(TestStatus::Error);
        row.duration = Some(end.elapsed);
        let code = end
            .exit_code
            .map_or_else(|| "none".to_string(), |c| c.to_string());
        row.detail = Some(format!("exit code {code}: {}", error_line(&end.stderr)));
        drop_result(result);
        return;
    }
    let found = report.and_then(|tests| {
        tests
            .into_iter()
            .find(|t| t.name == row.test.name)
            .ok_or_else(|| Error::TestOutputUnreadable {
                reason: format!("no result for test '{}'", row.test.name),
            })
    });
    match found {
        Ok(verdict) => {
            row.reset(verdict.status);
            row.duration = verdict.duration.or(Some(end.elapsed));
            row.failure = verdict.failure;
            row.detail = verdict.message;
            if verdict.status == TestStatus::Error {
                drop_result(result);
            } else {
                row.result = result;
            }
        }
        Err(error) => {
            row.reset(TestStatus::Error);
            row.duration = Some(end.elapsed);
            row.detail = Some(format!("error {}: {error}", error.code()));
            drop_result(result);
        }
    }
}

/// File name part for a test result: letters, digits, `-`, `_`; others `_`.
fn result_stem(name: &str) -> String {
    let slug: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(40)
        .collect();
    format!("test-{slug}")
}

/// Tests of the open project and their run, as the GUI shows them. One test
/// process at a time; a crashed test does not stop the others.
pub struct TestSession {
    engine: Box<dyn TestEngine>,
    project: Option<PathBuf>,
    rows: Vec<TestRow>,
    error: Option<Error>,
    queue: VecDeque<usize>,
    /// Row running now and its reserved result.
    current: Option<(usize, PathBuf)>,
}

impl TestSession {
    pub fn new(engine: Box<dyn TestEngine>) -> Self {
        Self {
            engine,
            project: None,
            rows: Vec::new(),
            error: None,
            queue: VecDeque::new(),
            current: None,
        }
    }

    /// Reads the tests of `project_dir` (`None`: no project). Stops a run
    /// of the former list.
    pub fn load(&mut self, project_dir: Option<&Path>) {
        self.stop();
        self.finish_stop();
        self.project = project_dir.map(Path::to_path_buf);
        self.rows.clear();
        self.error = None;
        if let Some(dir) = project_dir {
            match project_tests(dir) {
                Ok(tests) => self.rows = tests.into_iter().map(TestRow::new).collect(),
                Err(error) => self.error = Some(error),
            }
        }
    }

    /// Project the list belongs to.
    pub fn project(&self) -> Option<&Path> {
        self.project.as_deref()
    }

    pub fn rows(&self) -> &[TestRow] {
        &self.rows
    }

    /// `STU190` of the project file.
    pub const fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    pub fn is_running(&self) -> bool {
        self.current.is_some() || !self.queue.is_empty()
    }

    /// New `lohuwika_path` setting for the next test.
    pub fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        self.engine.set_engine_setting(setting);
    }

    /// "Run all".
    pub fn run_all(&mut self) {
        let all: Vec<usize> = (0..self.rows.len()).collect();
        self.run(&all);
    }

    /// Runs rows `indices` in list order; ignored while a run is going.
    pub fn run(&mut self, indices: &[usize]) {
        if self.is_running() {
            return;
        }
        let mut indices: Vec<usize> = indices
            .iter()
            .copied()
            .filter(|i| *i < self.rows.len())
            .collect();
        indices.sort_unstable();
        indices.dedup();
        for &i in &indices {
            if let Some(row) = self.rows.get_mut(i) {
                row.reset(TestStatus::Queued);
            }
        }
        self.queue = indices.into();
        self.start_next();
    }

    /// "Stop": ends the running test, queued tests do not start.
    pub fn stop(&mut self) {
        for i in self.queue.drain(..) {
            if let Some(row) = self.rows.get_mut(i) {
                row.reset(TestStatus::NotRun);
            }
        }
        if self.current.is_some() {
            self.engine.stop();
        }
    }

    /// Waits for a stopped process (bounded by the kill), for `load`.
    fn finish_stop(&mut self) {
        let start = Instant::now();
        while self.current.is_some() && start.elapsed() < Duration::from_secs(3) {
            self.poll();
            if self.current.is_some() {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    /// Updates the rows and starts the next test; call once per frame.
    pub fn poll(&mut self) {
        if let Some((index, _)) = &self.current {
            let index = *index;
            let Some(end) = self.engine.poll() else {
                return;
            };
            let result = self.current.take().map(|(_, r)| r);
            if let Some(row) = self.rows.get_mut(index) {
                finish_row(row, &end, result);
            }
        }
        self.start_next();
    }

    fn start_next(&mut self) {
        while self.current.is_none() {
            let Some(index) = self.queue.pop_front() else {
                return;
            };
            let Some(project) = self.project.clone() else {
                return;
            };
            let Some(row) = self.rows.get_mut(index) else {
                continue;
            };
            let stem = result_stem(&row.test.name);
            let started = reserve_result(
                &project.join("results"),
                Path::new(&format!("{stem}.csv")),
                now_seconds(),
            )
            .and_then(|result| {
                let request = TestRequest {
                    file: row.test.file.clone(),
                    name: row.test.name.clone(),
                    result: result.clone(),
                    libraries: self.engine.libraries(&project),
                };
                match self.engine.start(&request) {
                    Ok(()) => Ok(result),
                    Err(error) => {
                        let _ = fs::remove_file(&result);
                        Err(error)
                    }
                }
            });
            match started {
                Ok(result) => {
                    row.status = TestStatus::Running;
                    self.current = Some((index, result));
                }
                Err(error) => {
                    row.reset(TestStatus::Error);
                    row.detail = Some(format!("error {}: {error}", error.code()));
                }
            }
        }
    }
}

impl Drop for TestSession {
    fn drop(&mut self) {
        self.stop();
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}
