// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! PDF report (studio#021): checklist of `lohuwika report --list-checks`,
//! selection in the project file, export with `--pdf`, regeneration with
//! `--watch`. Studio holds no report logic: it lists, writes the `[report]`
//! table and starts the program.
//!
//! Interface: LoHuWiKa `docs/api/report.md` (LoHuWiKa#096, owned by
//! LoHuWiKa). Studio uses:
//!
//! - `lohuwika report <project> --list-checks`: `<name>\t<source>` per line.
//! - `lohuwika report <project> --pdf <file>`: `report: wrote <file> (...)`.
//! - `lohuwika report <project> --pdf <file> --watch`: one line per
//!   regeneration, runs until Studio ends it.
//! - Project file `<name>.lohuwika.toml`, table `[report]` with `checks`,
//!   `exclude` (names or patterns, `*` and `?`) and `sources`.
//!
//! LoHuWiKa reads result files only in the project folder itself and in
//! `[report] sources`. Studio results are in `results/`, so Studio keeps the
//! entries of `sources` that start with `results/`: the newest run report of
//! every case. Other entries stay as they are.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use toml_edit::{Array, DocumentMut, Item, Table, Value};

use crate::Error;
use crate::project_tests::{TESTS_FILE_SUFFIX, error_line, tests_file};
use crate::run::{cases, find_engine};
use crate::run_report::REPORT_EXTENSION;

/// Subcommand of `lohuwika` (LoHuWiKa#096).
pub const REPORT_COMMAND: &str = "report";

/// Panel text when LoHuWiKa finds no results (E1302).
pub const RUN_FIRST: &str = "Run the project first";

/// Panel text when no check is selected: export is disabled.
pub const SELECT_ONE: &str = "Select at least one check";

/// File name of the report in the `results` folder.
pub const REPORT_PDF: &str = "report.pdf";

/// Start of the `[report] sources` entries that Studio keeps.
pub const RESULTS_SOURCE_PREFIX: &str = "results/";

/// Code of LoHuWiKa for "no check results found; run the project first".
const NO_RESULTS_CODE: &str = "E1302";

/// One process of the report panel. Each kind runs at most once at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReportJob {
    /// `--list-checks`.
    List,
    /// `--pdf <file>`.
    Export,
    /// `--pdf <file> --watch`.
    Watch,
}

impl ReportJob {
    const ALL: [Self; 3] = [Self::List, Self::Export, Self::Watch];

    const fn index(self) -> usize {
        match self {
            Self::List => 0,
            Self::Export => 1,
            Self::Watch => 2,
        }
    }
}

/// Arguments of `lohuwika` for `job`. `project`: project file or folder.
pub fn report_args(job: ReportJob, project: &Path, pdf: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![REPORT_COMMAND.into(), project.into()];
    match job {
        ReportJob::List => args.push("--list-checks".into()),
        ReportJob::Export => args.extend(["--pdf".into(), pdf.into()]),
        ReportJob::Watch => args.extend(["--pdf".into(), pdf.into(), "--watch".into()]),
    }
    args
}

/// How a report process ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportEnd {
    /// `None`: ended by a signal.
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    /// Ended by [`ReportEngine::stop`].
    pub stopped: bool,
}

/// Starts the `lohuwika report` processes. Never blocks the caller.
pub trait ReportEngine {
    /// Starts `lohuwika <args>` as `job`. Errors leave the engine as it was.
    fn start(&mut self, job: ReportJob, args: &[OsString]) -> Result<(), Error>;
    /// Ends the process of `job`; it is gone when this returns.
    fn stop(&mut self, job: ReportJob);
    /// Output lines of `job` (stdout and stderr) since the last call.
    fn lines(&mut self, job: ReportJob) -> Vec<String>;
    /// `None` while running or idle; the end once, after it ended.
    fn poll(&mut self, job: ReportJob) -> Option<ReportEnd>;
    /// Version from `lohuwika --version` (`LoHuWiKa <version>`), for `STU210`.
    fn version(&mut self) -> Option<String>;
    /// New `lohuwika_path` setting, used from the next start.
    fn set_engine_setting(&mut self, _setting: Option<PathBuf>) {}
}

/// A running report process.
struct Process {
    child: Child,
    stdout: Option<JoinHandle<String>>,
    stderr: Option<JoinHandle<String>>,
    lines: Receiver<String>,
    /// Temporary file LoHuWiKa writes before the rename, removed after a stop.
    temp: Option<PathBuf>,
}

/// [`ReportEngine`] that starts the `lohuwika` program.
pub struct CliReportEngine {
    setting: Option<PathBuf>,
    env: Option<OsString>,
    path_var: Option<OsString>,
    active: [Option<Process>; 3],
    /// Lines that arrived after the end was taken.
    rest: [Vec<String>; 3],
}

impl CliReportEngine {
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
            active: [None, None, None],
            rest: [Vec::new(), Vec::new(), Vec::new()],
        }
    }

    fn engine(&self) -> Result<PathBuf, Error> {
        find_engine(
            self.setting.as_deref(),
            self.env.as_deref(),
            self.path_var.as_deref(),
        )
    }

    /// Whether the process of `job` runs now.
    pub const fn is_active(&self, job: ReportJob) -> bool {
        self.active[job.index()].is_some()
    }

    /// Process id of `job`, while it runs.
    pub fn process_id(&self, job: ReportJob) -> Option<u32> {
        self.active[job.index()].as_ref().map(|p| p.child.id())
    }
}

/// Reads a pipe line by line on its own thread: every line goes to `lines`,
/// the whole text is the thread's result. A full pipe would stop the engine.
pub(crate) fn spawn_line_reader(
    pipe: Option<impl Read + Send + 'static>,
    lines: Sender<String>,
) -> Option<JoinHandle<String>> {
    pipe.map(|pipe| {
        std::thread::spawn(move || {
            let mut all = String::new();
            let mut reader = BufReader::new(pipe);
            let mut bytes = Vec::new();
            while reader.read_until(b'\n', &mut bytes).is_ok_and(|n| n > 0) {
                let line = String::from_utf8_lossy(&bytes).into_owned();
                all.push_str(&line);
                let _ = lines.send(line.trim_end().to_string());
                bytes.clear();
            }
            all
        })
    })
}

pub(crate) fn joined(thread: Option<JoinHandle<String>>) -> String {
    thread.and_then(|t| t.join().ok()).unwrap_or_default()
}

/// `<dir>/.<name>.<pid>.tmp`: where LoHuWiKa writes the PDF before the rename.
fn temp_pdf(args: &[OsString], pid: u32) -> Option<PathBuf> {
    let at = args.iter().position(|a| a == "--pdf")?;
    let pdf = PathBuf::from(args.get(at + 1)?);
    let name = pdf.file_name()?.to_string_lossy().into_owned();
    Some(pdf.with_file_name(format!(".{name}.{pid}.tmp")))
}

impl ReportEngine for CliReportEngine {
    fn start(&mut self, job: ReportJob, args: &[OsString]) -> Result<(), Error> {
        if self.is_active(job) {
            return Err(Error::RunActive);
        }
        let engine = self.engine()?;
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
        let stdout = spawn_line_reader(child.stdout.take(), send.clone());
        let stderr = spawn_line_reader(child.stderr.take(), send);
        let temp = temp_pdf(args, child.id());
        self.rest[job.index()].clear();
        self.active[job.index()] = Some(Process {
            child,
            stdout,
            stderr,
            lines,
            temp,
        });
        Ok(())
    }

    fn stop(&mut self, job: ReportJob) {
        let Some(mut process) = self.active[job.index()].take() else {
            return;
        };
        // Ends the process at once and waits for it: no orphan (R4: within 2 s).
        let _ = process.child.kill();
        let _ = process.child.wait();
        let _ = joined(process.stdout);
        let _ = joined(process.stderr);
        // Killed while writing: the temporary file of LoHuWiKa would stay.
        if let Some(temp) = process.temp {
            let _ = fs::remove_file(temp);
        }
    }

    fn lines(&mut self, job: ReportJob) -> Vec<String> {
        let mut lines = std::mem::take(&mut self.rest[job.index()]);
        if let Some(process) = &self.active[job.index()] {
            lines.extend(process.lines.try_iter());
        }
        lines
    }

    fn poll(&mut self, job: ReportJob) -> Option<ReportEnd> {
        let process = self.active[job.index()].as_mut()?;
        let code = match process.child.try_wait() {
            Ok(None) => return None,
            Ok(Some(status)) => status.code(),
            Err(_) => None,
        };
        let process = self.active[job.index()].take()?;
        let stdout = joined(process.stdout);
        let stderr = joined(process.stderr);
        // Both readers ended: every line is in the channel now.
        self.rest[job.index()].extend(process.lines.try_iter());
        Some(ReportEnd {
            exit_code: code,
            stdout,
            stderr,
            stopped: false,
        })
    }

    fn version(&mut self) -> Option<String> {
        let output = Command::new(self.engine().ok()?)
            .arg("--version")
            .stdin(Stdio::null())
            .output()
            .ok()?;
        version_of(&String::from_utf8_lossy(&output.stdout))
    }

    fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        self.setting = setting;
    }
}

impl Drop for CliReportEngine {
    /// Studio closed: end every report process, no orphan.
    fn drop(&mut self) {
        for job in ReportJob::ALL {
            self.stop(job);
        }
    }
}

/// Version in the output of `lohuwika --version` (`LoHuWiKa 0.1.0-dev`).
pub fn version_of(text: &str) -> Option<String> {
    let line = text.lines().next()?;
    let mut words = line.split_whitespace();
    let _program = words.next()?;
    words.next().map(str::to_string)
}

/// One selectable check of `--list-checks`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReportCheck {
    pub name: String,
    /// Source file as LoHuWiKa shows it, e.g. `results/amp-...json`.
    pub source: String,
}

/// Lines `<name>\t<source>` of `--list-checks`. Empty lines are skipped; a
/// line without a tab has no source.
pub fn parse_check_list(text: &str) -> Vec<ReportCheck> {
    text.lines()
        .map(str::trim_end)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (name, source) = line.split_once('\t').unwrap_or((line, ""));
            ReportCheck {
                name: name.to_string(),
                source: source.to_string(),
            }
        })
        .collect()
}

/// Checks grouped by source, sources and names sorted (R1).
pub fn group_by_source(checks: &[ReportCheck]) -> Vec<(String, Vec<String>)> {
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    let mut sorted: Vec<&ReportCheck> = checks.iter().collect();
    sorted.sort_by(|a, b| (&a.source, &a.name).cmp(&(&b.source, &b.name)));
    for check in sorted {
        match groups.last_mut() {
            Some((source, names)) if *source == check.source => names.push(check.name.clone()),
            _ => groups.push((check.source.clone(), vec![check.name.clone()])),
        }
    }
    groups
}

/// Whether `name` contains `search`, ignoring case. Empty search: all.
pub fn matches_search(name: &str, search: &str) -> bool {
    let search = search.trim();
    search.is_empty() || name.to_lowercase().contains(&search.to_lowercase())
}

/// Whether `name` matches `pattern` as LoHuWiKa#096 defines it
/// (`docs/api/report.md`): `*` any text (also empty), `?` one character,
/// every other character literally, case sensitive.
pub fn glob(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    let (mut i, mut j) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while j < n.len() {
        if i < p.len() && (p[i] == '?' || p[i] == n[j]) {
            i += 1;
            j += 1;
        } else if i < p.len() && p[i] == '*' {
            star = Some((i, j));
            i += 1;
        } else if let Some((si, sj)) = star {
            i = si + 1;
            j = sj + 1;
            star = Some((si, sj + 1));
        } else {
            return false;
        }
    }
    p[i..].iter().all(|c| *c == '*')
}

fn has_wildcard(pattern: &str) -> bool {
    pattern.contains(['*', '?'])
}

/// `[report] checks` and `exclude` of the project file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// `None`: key not set, all checks.
    pub checks: Option<Vec<String>>,
    pub exclude: Vec<String>,
}

impl Selection {
    /// Whether `name` goes into the report: included and not excluded.
    pub fn selects(&self, name: &str) -> bool {
        let included = self
            .checks
            .as_ref()
            .is_none_or(|checks| checks.iter().any(|p| glob(p, name)));
        included && !self.exclude.iter().any(|p| glob(p, name))
    }

    /// The selection that chooses exactly `chosen` of `all`, kept as close
    /// to `self` as possible:
    ///
    /// - `checks`: entries that still match a chosen check stay (literal
    ///   names of checks that are not chosen go); chosen checks not matched
    ///   are added by name. Not set stays not set.
    /// - `exclude`: entries that match no chosen check stay; checks that are
    ///   not chosen and not excluded yet are added by name.
    ///
    /// Names are added in sorted order.
    #[must_use]
    pub fn choose(&self, all: &[String], chosen: &BTreeSet<String>) -> Self {
        let mut all = all.to_vec();
        all.sort();
        all.dedup();
        let checks = self.checks.as_ref().map(|checks| {
            let mut kept: Vec<String> = checks
                .iter()
                .filter(|p| has_wildcard(p) || chosen.contains(p.as_str()))
                .filter(|p| chosen.iter().any(|name| glob(p, name)) || chosen.is_empty())
                .cloned()
                .collect();
            for name in all.iter().filter(|n| chosen.contains(n.as_str())) {
                if !kept.iter().any(|p| glob(p, name)) {
                    kept.push(name.clone());
                }
            }
            kept
        });
        let mut exclude: Vec<String> = self
            .exclude
            .iter()
            .filter(|p| !chosen.iter().any(|name| glob(p, name)))
            .cloned()
            .collect();
        let next = Self {
            checks,
            exclude: exclude.clone(),
        };
        for name in all.iter().filter(|n| !chosen.contains(n.as_str())) {
            if next.selects(name) && !exclude.contains(name) {
                exclude.push(name.clone());
            }
        }
        Self {
            checks: next.checks,
            exclude,
        }
    }
}

/// Project file of the report: the only `*.lohuwika.toml` in `project_dir`
/// (as for the tests, studio#019), else `<project_dir>/<name>.lohuwika.toml`
/// (not made here). Several: `STU190`, as LoHuWiKa (E1303).
pub fn report_file(project_dir: &Path, name: &str) -> Result<PathBuf, Error> {
    Ok(tests_file(project_dir)?
        .unwrap_or_else(|| project_dir.join(format!("{name}{TESTS_FILE_SUFFIX}"))))
}

fn unreadable(file: &Path, reason: impl ToString) -> Error {
    Error::ReportSelectionUnreadable {
        path: file.to_path_buf(),
        reason: reason.to_string(),
    }
}

/// The project file as TOML document; a missing file is an empty one.
fn read_document(file: &Path) -> Result<DocumentMut, Error> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(unreadable(file, error)),
    };
    text.parse::<DocumentMut>()
        .map_err(|error| unreadable(file, error.message()))
}

fn strings(file: &Path, key: &str, item: &Item) -> Result<Vec<String>, Error> {
    let bad = || unreadable(file, format!("[report] {key} must be a list of strings"));
    item.as_array()
        .ok_or_else(bad)?
        .iter()
        .map(|value| value.as_str().map(str::to_string).ok_or_else(bad))
        .collect()
}

/// `[report] checks` and `exclude` of `file`. Missing file or table: all
/// checks. Invalid TOML or values: `STU212`.
pub fn read_selection(file: &Path) -> Result<Selection, Error> {
    let doc = read_document(file)?;
    let Some(report) = doc.get("report") else {
        return Ok(Selection::default());
    };
    let table = report
        .as_table_like()
        .ok_or_else(|| unreadable(file, "report must be a table"))?;
    let checks = table
        .get("checks")
        .map(|item| strings(file, "checks", item))
        .transpose()?;
    let exclude = table
        .get("exclude")
        .map(|item| strings(file, "exclude", item))
        .transpose()?
        .unwrap_or_default();
    Ok(Selection { checks, exclude })
}

fn string_array(values: &[String]) -> Item {
    let mut array = Array::new();
    for value in values {
        array.push(value.as_str());
    }
    Item::Value(Value::Array(array))
}

/// `[report]` of `doc`, made when missing.
fn report_table<'a>(file: &Path, doc: &'a mut DocumentMut) -> Result<&'a mut Table, Error> {
    let item = doc
        .entry("report")
        .or_insert_with(|| Item::Table(Table::new()));
    // An inline table `report = { ... }` becomes a normal table; keys stay.
    if let Some(inline) = item.as_inline_table().cloned() {
        *item = Item::Table(inline.into_table());
    }
    item.as_table_mut()
        .ok_or_else(|| unreadable(file, "report must be a table"))
}

/// Sets `key` of `table` to `values`; an empty list removes the key.
fn set_list(table: &mut Table, key: &str, values: &[String]) {
    if values.is_empty() {
        table.remove(key);
    } else {
        table.insert(key, string_array(values));
    }
}

/// Removes an empty `[report]` table, then writes `doc` as
/// [`write_if_changed`] does.
fn write_report(file: &Path, before: &str, mut doc: DocumentMut) -> Result<bool, Error> {
    if doc
        .get("report")
        .and_then(Item::as_table)
        .is_some_and(Table::is_empty)
    {
        doc.remove("report");
    }
    write_if_changed(file, before, &doc)
}

/// Writes `doc` when its text differs from `before`. `true` if written.
fn write_if_changed(file: &Path, before: &str, doc: &DocumentMut) -> Result<bool, Error> {
    let text = doc.to_string();
    if text == before {
        return Ok(false);
    }
    fs::write(file, text).map_err(|error| Error::cannot_write(file, &error))?;
    Ok(true)
}

fn text_of(file: &Path) -> String {
    fs::read_to_string(file).unwrap_or_default()
}

/// Saves `selection` as `[report] checks` and `exclude` (R2). An empty
/// `exclude` and a `checks` of `None` remove the key; an empty `[report]`
/// table goes too. All other keys and comments stay. Makes the file when
/// missing.
pub fn save_selection(file: &Path, selection: &Selection) -> Result<bool, Error> {
    let before = text_of(file);
    let mut doc = read_document(file)?;
    let table = report_table(file, &mut doc)?;
    match &selection.checks {
        Some(checks) => {
            table.insert("checks", string_array(checks));
        }
        None => {
            table.remove("checks");
        }
    }
    set_list(table, "exclude", &selection.exclude);
    write_report(file, &before, doc)
}

/// `(stamp, n)` of `<stem>-<YYYYMMDDTHHMMSSZ>[-<n>].json`, the name
/// `reserve_result` gives a run of the case `<stem>`.
fn run_key(file_name: &str, stem: &str) -> Option<(String, u32)> {
    let rest = file_name
        .strip_suffix(&format!(".{REPORT_EXTENSION}"))?
        .strip_prefix(stem)?
        .strip_prefix('-')?;
    let (stamp, n) = match rest.split_once('-') {
        Some((stamp, n)) => (stamp, n.parse::<u32>().ok().filter(|n| *n >= 2)?),
        None => (rest, 1),
    };
    let b = stamp.as_bytes();
    let digits =
        |r: std::ops::Range<usize>| b.get(r).is_some_and(|d| d.iter().all(u8::is_ascii_digit));
    let ok = b.len() == 16 && digits(0..8) && b[8] == b'T' && digits(9..15) && b[15] == b'Z';
    ok.then(|| (stamp.to_string(), n))
}

/// Newest run report (`results/<case stem>-<time>.json`) of every case in
/// `cases/`, in case order. Cases without a report are left out.
pub fn latest_reports(project_dir: &Path) -> Vec<PathBuf> {
    let results_dir = project_dir.join("results");
    let names: Vec<String> = fs::read_dir(&results_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    cases(&project_dir.join("cases"))
        .iter()
        .filter_map(|case| {
            let stem = case.file_stem()?.to_string_lossy().into_owned();
            names
                .iter()
                .filter_map(|name| run_key(name, &stem).map(|key| (key, name)))
                .max()
                .map(|(_, name)| results_dir.join(name))
        })
        .collect()
}

/// Puts the newest run reports (see [`latest_reports`]) into `[report]
/// sources` of `file` as `results/<name>`. Entries that do not start with
/// `results/` stay, in front. Writes only on a change; makes the file only
/// when there is a report. `true` if written.
pub fn sync_sources(file: &Path, project_dir: &Path) -> Result<bool, Error> {
    let reports: Vec<String> = latest_reports(project_dir)
        .iter()
        .filter_map(|p| p.file_name())
        .map(|n| format!("{RESULTS_SOURCE_PREFIX}{}", n.to_string_lossy()))
        .collect();
    if reports.is_empty() && !file.is_file() {
        return Ok(false);
    }
    let before = text_of(file);
    let mut doc = read_document(file)?;
    let old = match doc.get("report").and_then(|r| r.as_table_like()) {
        Some(table) => table
            .get("sources")
            .map(|item| strings(file, "sources", item))
            .transpose()?
            .unwrap_or_default(),
        None => Vec::new(),
    };
    let mut sources: Vec<String> = old
        .into_iter()
        .filter(|s| !s.starts_with(RESULTS_SOURCE_PREFIX) && !s.starts_with("results\\"))
        .collect();
    sources.extend(reports);
    let table = report_table(file, &mut doc)?;
    set_list(table, "sources", &sources);
    write_report(file, &before, doc)
}

/// Text after `error_line`: the engine's error line, or the last line.
fn engine_line(end: &ReportEnd) -> String {
    let line = error_line(&end.stderr);
    if line.is_empty() {
        let code = end
            .exit_code
            .map_or_else(|| "none".to_string(), |c| c.to_string());
        format!("exit code {code}")
    } else {
        line
    }
}

/// What a failed report process means for the panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportProblem {
    /// E1302: no results yet ([`RUN_FIRST`]).
    NoResults,
    /// `STU210`, `STU211`.
    Error(Error),
}

/// Whether the engine has no `report` command: its usage error (exit 2)
/// names the unknown command `report`.
pub fn lacks_report(end: &ReportEnd) -> bool {
    end.exit_code == Some(2)
        && end
            .stderr
            .contains(&format!("unknown command '{REPORT_COMMAND}'"))
}

/// Meaning of an end that is not exit 0. `version`: of the engine, asked only
/// for `STU210`.
pub fn problem_of(end: &ReportEnd, version: impl FnOnce() -> Option<String>) -> ReportProblem {
    if lacks_report(end) {
        return ReportProblem::Error(Error::ReportCommandMissing {
            version: version().unwrap_or_else(|| "(unknown version)".to_string()),
        });
    }
    if end
        .stderr
        .lines()
        .any(|line| line.contains(&format!("error {NO_RESULTS_CODE}:")))
    {
        return ReportProblem::NoResults;
    }
    ReportProblem::Error(Error::ReportFailed {
        line: engine_line(end),
    })
}

/// Lines of the engine that say what a report run did (R3, R4).
pub fn is_status_line(line: &str) -> bool {
    line.starts_with("report: ")
}

/// State of the checklist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListState {
    /// No project, or not read yet.
    Empty,
    Reading,
    Ready,
    NoResults,
    Failed(Error),
}

/// State of "Export PDF".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportState {
    Idle,
    Running,
    /// Exit 0: the `report: wrote ...` line.
    Done {
        line: String,
    },
    NoResults,
    Failed(Error),
}

/// State of "Auto-regenerate".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WatchState {
    Off,
    /// Running; the last `report: ...` line, if one came.
    On {
        last: Option<String>,
    },
    /// The watch process ended by itself (first report failed).
    NoResults,
    Failed(Error),
}

/// The report of the open project as the panel shows it.
pub struct ReportSession {
    engine: Box<dyn ReportEngine>,
    project: Option<(PathBuf, String)>,
    checks: Vec<ReportCheck>,
    selection: Selection,
    list: ListState,
    export: ExportState,
    watch: WatchState,
    /// Error of the last save or sync of the project file (`STU014`, `STU190`, `STU212`).
    file_error: Option<Error>,
    /// The list is read again when the running one ends.
    list_again: bool,
}

impl ReportSession {
    pub fn new(engine: Box<dyn ReportEngine>) -> Self {
        Self {
            engine,
            project: None,
            checks: Vec::new(),
            selection: Selection::default(),
            list: ListState::Empty,
            export: ExportState::Idle,
            watch: WatchState::Off,
            file_error: None,
            list_again: false,
        }
    }

    /// Opens the report of `project` (folder and name; `None`: no project).
    /// Ends the processes of the former project. Does not read the list.
    pub fn load(&mut self, project: Option<(&Path, &str)>) {
        for job in ReportJob::ALL {
            self.engine.stop(job);
            let _ = self.engine.lines(job);
        }
        self.project = project.map(|(dir, name)| (dir.to_path_buf(), name.to_string()));
        self.checks.clear();
        self.selection = Selection::default();
        self.list = ListState::Empty;
        self.export = ExportState::Idle;
        self.watch = WatchState::Off;
        self.file_error = None;
        self.list_again = false;
    }

    /// Folder of the open project.
    pub fn project_dir(&self) -> Option<&Path> {
        self.project.as_ref().map(|(dir, _)| dir.as_path())
    }

    /// Project file of the report (may not exist yet).
    pub fn file(&self) -> Option<Result<PathBuf, Error>> {
        self.project
            .as_ref()
            .map(|(dir, name)| report_file(dir, name))
    }

    /// Where the PDF goes: `<project>/results/report.pdf`.
    pub fn pdf(&self) -> Option<PathBuf> {
        self.project_dir()
            .map(|dir| dir.join("results").join(REPORT_PDF))
    }

    pub fn checks(&self) -> &[ReportCheck] {
        &self.checks
    }

    pub const fn selection(&self) -> &Selection {
        &self.selection
    }

    pub const fn list_state(&self) -> &ListState {
        &self.list
    }

    pub const fn export_state(&self) -> &ExportState {
        &self.export
    }

    pub const fn watch_state(&self) -> &WatchState {
        &self.watch
    }

    pub const fn file_error(&self) -> Option<&Error> {
        self.file_error.as_ref()
    }

    pub fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        self.engine.set_engine_setting(setting);
    }

    /// Whether `name` is in the report.
    pub fn is_selected(&self, name: &str) -> bool {
        self.selection.selects(name)
    }

    /// Number of selected checks of the list.
    pub fn selected_count(&self) -> usize {
        self.checks
            .iter()
            .filter(|c| self.selection.selects(&c.name))
            .count()
    }

    pub fn is_watching(&self) -> bool {
        matches!(self.watch, WatchState::On { .. })
    }

    /// Whether "Export PDF" can start: checks listed, one selected, no
    /// export or watch running.
    pub fn can_export(&self) -> bool {
        self.list == ListState::Ready
            && self.selected_count() > 0
            && self.export != ExportState::Running
            && !self.is_watching()
    }

    /// Whether "Auto-regenerate" can be turned on (same as export).
    pub fn can_watch(&self) -> bool {
        self.can_export()
    }

    /// Project argument for `lohuwika report`: the project file, made by
    /// [`sync_sources`] when there are results; else the project folder.
    fn prepare(&mut self) -> Option<PathBuf> {
        let (dir, _) = self.project.clone()?;
        let file = match self.file()? {
            Ok(file) => file,
            Err(error) => {
                self.file_error = Some(error);
                return None;
            }
        };
        if let Err(error) = sync_sources(&file, &dir) {
            self.file_error = Some(error);
            return None;
        }
        Some(if file.is_file() { file } else { dir })
    }

    /// Reads the checklist again: `--list-checks` (R1) and the selection of
    /// the project file (R2). While a list runs, it is read again after it.
    pub fn refresh(&mut self) {
        if self.project.is_none() {
            return;
        }
        if self.list == ListState::Reading {
            self.list_again = true;
            return;
        }
        self.file_error = None;
        let Some(project) = self.prepare() else {
            self.list = ListState::Empty;
            return;
        };
        let pdf = self.pdf().unwrap_or_default();
        match self.engine.start(
            ReportJob::List,
            &report_args(ReportJob::List, &project, &pdf),
        ) {
            Ok(()) => self.list = ListState::Reading,
            Err(error) => {
                self.checks.clear();
                self.list = ListState::Failed(error);
            }
        }
    }

    /// Selects or deselects `names` and saves the selection (R2).
    pub fn set_selected(&mut self, names: &[String], on: bool) {
        let Some(Ok(file)) = self.file() else {
            return;
        };
        let all: Vec<String> = self.checks.iter().map(|c| c.name.clone()).collect();
        let mut chosen: BTreeSet<String> = all
            .iter()
            .filter(|n| self.selection.selects(n))
            .cloned()
            .collect();
        for name in names {
            if on {
                chosen.insert(name.clone());
            } else {
                chosen.remove(name);
            }
        }
        // The file may have changed since the list was read. Invalid: no write.
        let current = match read_selection(&file) {
            Ok(current) => current,
            Err(error) => {
                self.file_error = Some(error);
                return;
            }
        };
        let next = current.choose(&all, &chosen);
        match save_selection(&file, &next) {
            Ok(_) => {
                self.selection = next;
                self.file_error = None;
            }
            Err(error) => self.file_error = Some(error),
        }
    }

    /// "Export PDF" (R3).
    pub fn export(&mut self) {
        if !self.can_export() {
            return;
        }
        let (Some(project), Some(pdf)) = (self.prepare(), self.pdf()) else {
            return;
        };
        self.export = match self.engine.start(
            ReportJob::Export,
            &report_args(ReportJob::Export, &project, &pdf),
        ) {
            Ok(()) => ExportState::Running,
            Err(error) => ExportState::Failed(error),
        };
    }

    /// "Auto-regenerate" on or off (R4). Off ends the process before it returns.
    pub fn set_watch(&mut self, on: bool) {
        if !on {
            self.engine.stop(ReportJob::Watch);
            let _ = self.engine.lines(ReportJob::Watch);
            self.watch = WatchState::Off;
            return;
        }
        if self.is_watching() || !self.can_watch() {
            return;
        }
        let (Some(project), Some(pdf)) = (self.prepare(), self.pdf()) else {
            return;
        };
        self.watch = match self.engine.start(
            ReportJob::Watch,
            &report_args(ReportJob::Watch, &project, &pdf),
        ) {
            Ok(()) => WatchState::On { last: None },
            Err(error) => WatchState::Failed(error),
        };
    }

    /// A run of the project finished: its checks may be new. Reads the list
    /// again; while watching, the new run report goes into `sources`, so
    /// LoHuWiKa makes the report again.
    pub fn after_run(&mut self) {
        if self.project.is_none() || (self.list == ListState::Empty && !self.is_watching()) {
            return;
        }
        self.refresh();
    }

    /// Takes the ends and lines of the processes; call once per frame.
    pub fn poll(&mut self) {
        if let Some(end) = self.engine.poll(ReportJob::List) {
            let _ = self.engine.lines(ReportJob::List);
            self.list_ended(&end);
            if std::mem::take(&mut self.list_again) {
                self.refresh();
            }
        }
        let _ = self.engine.lines(ReportJob::Export);
        if let Some(end) = self.engine.poll(ReportJob::Export) {
            let _ = self.engine.lines(ReportJob::Export);
            self.export = if end.exit_code == Some(0) {
                ExportState::Done {
                    line: end
                        .stdout
                        .lines()
                        .map(str::trim_end)
                        .rfind(|l| is_status_line(l))
                        .unwrap_or_default()
                        .to_string(),
                }
            } else {
                match self.problem(&end) {
                    ReportProblem::NoResults => ExportState::NoResults,
                    ReportProblem::Error(error) => ExportState::Failed(error),
                }
            };
        }
        if self.is_watching() {
            let mut lines = self.engine.lines(ReportJob::Watch);
            let end = self.engine.poll(ReportJob::Watch);
            lines.extend(self.engine.lines(ReportJob::Watch));
            if let Some(line) = lines.into_iter().rfind(|l| is_status_line(l)) {
                self.watch = WatchState::On { last: Some(line) };
            }
            if let Some(end) = end {
                self.watch = match self.problem(&end) {
                    _ if end.exit_code == Some(0) => WatchState::Off,
                    ReportProblem::NoResults => WatchState::NoResults,
                    ReportProblem::Error(error) => WatchState::Failed(error),
                };
            }
        }
    }

    fn problem(&mut self, end: &ReportEnd) -> ReportProblem {
        let engine = &mut self.engine;
        problem_of(end, || engine.version())
    }

    fn list_ended(&mut self, end: &ReportEnd) {
        self.checks.clear();
        if end.stopped {
            self.list = ListState::Empty;
            return;
        }
        if end.exit_code == Some(0) {
            self.checks = parse_check_list(&end.stdout);
            self.list = if self.checks.is_empty() {
                ListState::NoResults
            } else {
                ListState::Ready
            };
        } else {
            self.list = match self.problem(end) {
                ReportProblem::NoResults => ListState::NoResults,
                ReportProblem::Error(error) => ListState::Failed(error),
            };
        }
        if let Some(Ok(file)) = self.file() {
            match read_selection(&file) {
                Ok(selection) => self.selection = selection,
                Err(error) => self.file_error = Some(error),
            }
        }
    }

    /// Whether any report process runs (the window redraws while one does).
    pub fn is_busy(&self) -> bool {
        self.list == ListState::Reading || self.export == ExportState::Running || self.is_watching()
    }
}

impl Drop for ReportSession {
    fn drop(&mut self) {
        for job in ReportJob::ALL {
            self.engine.stop(job);
        }
    }
}

/// Program and arguments that open `file` with the system viewer ("Open").
pub fn open_command(file: &Path) -> (OsString, Vec<OsString>) {
    let program = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    (program.into(), vec![file.as_os_str().to_os_string()])
}

/// Opens `file` with the system viewer. Does not wait for the viewer.
pub fn open_with_system(file: &Path) -> Result<(), Error> {
    if !file.is_file() {
        return Err(Error::ReportFailed {
            line: format!("report '{}' not found", file.display()),
        });
    }
    let (program, args) = open_command(file);
    let mut child = Command::new(&program)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| Error::CannotStartEngine {
            path: PathBuf::from(&program),
            reason: error.to_string(),
        })?;
    // Reaps the opener when it ends; the viewer itself runs on.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_keys() {
        assert_eq!(
            run_key("amp-20261225T101500Z.json", "amp"),
            Some(("20261225T101500Z".to_string(), 1))
        );
        assert_eq!(
            run_key("amp-20261225T101500Z-12.json", "amp"),
            Some(("20261225T101500Z".to_string(), 12))
        );
        assert_eq!(run_key("amp-b-20261225T101500Z.json", "amp"), None);
        assert_eq!(run_key("amp-20261225T101500Z.csv", "amp"), None);
        assert_eq!(run_key("amp-20261225T101500Z-1.json", "amp"), None);
        assert_eq!(run_key("amp-2026122XT101500Z.json", "amp"), None);
    }

    #[test]
    fn temp_pdf_name() {
        let args = report_args(ReportJob::Watch, Path::new("p"), Path::new("r/report.pdf"));
        assert_eq!(
            temp_pdf(&args, 42),
            Some(PathBuf::from("r/.report.pdf.42.tmp"))
        );
        let list = report_args(ReportJob::List, Path::new("p"), Path::new("r/report.pdf"));
        assert_eq!(temp_pdf(&list, 42), None);
    }
}
