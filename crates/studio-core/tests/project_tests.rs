// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! studio#019: project tests. Process handling with the test helper
//! `fake-engine` (`test` command); verdicts of the real `lohuwika test`
//! (`LOHUWIKA_BIN`) in the ignored test.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use studio_core::{
    CliTestEngine, Error, NO_TESTS, TestRequest, TestSession, TestStatus, error_line, last_line,
    parse_test_report, project_tests, project_threads, test_args, tests_file,
};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-engine");

/// Project-like folder with `results/` and optionally `studio-project.toml`.
struct Folder {
    dir: tempfile::TempDir,
}

impl Folder {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("results")).unwrap();
        Self { dir }
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn log(&self) -> PathBuf {
        self.path().join("args.log")
    }

    /// `board.lohuwika.toml` with `(name, fake)` tests and the argument log.
    fn tests(&self, tests: &[(&str, &str)]) -> PathBuf {
        let mut text = format!(
            "netlist = \"board.cir\"\nfake_args_log = {:?}\n",
            self.log().display().to_string()
        );
        for (name, fake) in tests {
            text.push_str(&format!(
                "\n[[tests]]\nname = {name:?}\nfake = {fake:?}\nexpect = [{{ probe = \"v(out)\", at = \"0.5 ms\", max = \"2 V\" }}, {{ probe = \"v(in)\", over = \"0..1 ms\", min = \"4 V\" }}]\n"
            ));
        }
        let file = self.path().join("board.lohuwika.toml");
        fs::write(&file, text).unwrap();
        file
    }

    fn threads(&self, line: &str) {
        fs::write(
            self.path().join("studio-project.toml"),
            format!("studio_project_format = \"1.0\"\nname = \"P\"\n{line}\n"),
        )
        .unwrap();
    }

    fn logged(&self) -> Vec<Vec<String>> {
        fs::read_to_string(self.log())
            .unwrap_or_default()
            .lines()
            .map(|l| l.split('\t').map(str::to_string).collect())
            .collect()
    }

    fn results(&self) -> Vec<PathBuf> {
        let mut list: Vec<PathBuf> = fs::read_dir(self.path().join("results"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        list.sort();
        list
    }
}

fn session(f: &Folder) -> TestSession {
    let mut s = TestSession::new(Box::new(CliTestEngine::with_lookup(
        Some(PathBuf::from(FAKE)),
        None,
        None,
    )));
    s.load(Some(f.path()));
    s
}

/// Polls until no test runs, at most `limit`.
fn wait_done(s: &mut TestSession, limit: Duration) -> Duration {
    let start = Instant::now();
    loop {
        s.poll();
        if !s.is_running() {
            return start.elapsed();
        }
        assert!(
            start.elapsed() < limit,
            "tests did not end within {limit:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn statuses(s: &TestSession) -> Vec<TestStatus> {
    s.rows().iter().map(|r| r.status).collect()
}

const THREE: [(&str, &str); 3] = [
    ("supply ok", "pass"),
    ("output limit", "fail 5e-4 2.5"),
    ("start up", "sleep 50"),
];

/// C1: three tests listed in file order, with their probes.
#[test]
fn lists_three_tests() {
    let f = Folder::new();
    let file = f.tests(&THREE);
    let tests = project_tests(f.path()).unwrap();
    let names: Vec<&str> = tests.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["supply ok", "output limit", "start up"]);
    assert!(tests.iter().all(|t| t.file == file));
    assert_eq!(tests[0].probes, ["v(out)", "v(in)"]);
    assert_eq!(tests_file(f.path()).unwrap(), Some(file));
}

/// C1: run all: three rows with final statuses, durations, the failure.
#[test]
fn run_all_three_final() {
    let f = Folder::new();
    f.tests(&THREE);
    let mut s = session(&f);
    assert_eq!(statuses(&s), [TestStatus::NotRun; 3]);
    s.run_all();
    assert!(s.is_running());
    assert_eq!(s.rows()[0].status, TestStatus::Running);
    assert_eq!(s.rows()[1].status, TestStatus::Queued);
    wait_done(&mut s, Duration::from_secs(10));
    assert_eq!(
        statuses(&s),
        [TestStatus::Pass, TestStatus::Fail, TestStatus::Pass]
    );
    let fail = &s.rows()[1];
    assert_eq!(fail.duration, Some(Duration::from_millis(12)));
    let failure = fail.failure.as_ref().unwrap();
    assert_eq!(failure.check, "v(out) max");
    assert_eq!(failure.probe.as_deref(), Some("v(out)"));
    assert_eq!(failure.value, Some(2.5));
    assert_eq!(failure.unit, "V");
    assert_eq!(failure.time, Some(5e-4));
    let (result, time) = fail.failing_time().unwrap();
    assert_eq!(time, 5e-4);
    assert!(result.is_file());
    assert_eq!(fail.signals(), ["v(out)", "v(in)"]);
    assert!(s.rows()[0].failing_time().is_none());
    // One result CSV per pass and fail run.
    assert_eq!(f.results().len(), 3);
    assert!(
        s.rows()
            .iter()
            .all(|r| r.result.as_ref().unwrap().is_file())
    );
}

/// R1: "Run selected" runs only those rows.
#[test]
fn run_selected_only() {
    let f = Folder::new();
    f.tests(&THREE);
    let mut s = session(&f);
    s.run(&[2, 0]);
    wait_done(&mut s, Duration::from_secs(10));
    assert_eq!(
        statuses(&s),
        [TestStatus::Pass, TestStatus::NotRun, TestStatus::Pass]
    );
    let names: Vec<String> = f.logged().iter().map(|a| a[3].clone()).collect();
    assert_eq!(names, ["supply ok", "start up"]);
}

/// C2: no project file, or one without `[[tests]]`: empty list.
#[test]
fn no_tests_empty() {
    let f = Folder::new();
    assert!(project_tests(f.path()).unwrap().is_empty());
    assert_eq!(tests_file(f.path()).unwrap(), None);
    f.tests(&[]);
    assert!(project_tests(f.path()).unwrap().is_empty());
    let mut s = session(&f);
    assert!(s.rows().is_empty());
    assert!(s.error().is_none());
    s.run_all();
    assert!(!s.is_running());
    assert_eq!(NO_TESTS, "No [[tests]] in this project");
}

/// Bad project files: STU190 with the reason.
#[test]
fn bad_tests_file_stu190() {
    let f = Folder::new();
    let file = f.path().join("a.lohuwika.toml");
    for (text, reason) in [
        ("[[tests]]\nfake = \"pass\"\n", "test 1 has no name"),
        (
            "[[tests]]\nname = \"x\"\n[[tests]]\nname = \"x\"\n",
            "test name 'x' given twice",
        ),
        ("tests = 3\n", "'tests' must be [[tests]] tables"),
    ] {
        fs::write(&file, text).unwrap();
        let error = project_tests(f.path()).unwrap_err();
        assert_eq!(error.code(), "STU190");
        assert_eq!(
            error.to_string(),
            format!("cannot read tests in {}: {reason}", file.display())
        );
    }
    fs::write(&file, "[[tests]\n").unwrap();
    assert_eq!(project_tests(f.path()).unwrap_err().code(), "STU190");
    fs::write(&file, "").unwrap();
    fs::write(f.path().join("b.lohuwika.toml"), "").unwrap();
    assert_eq!(
        project_tests(f.path()).unwrap_err().to_string(),
        format!(
            "cannot read tests in {}: several project files (a.lohuwika.toml, b.lohuwika.toml)",
            f.path().display()
        )
    );
    let mut s = session(&f);
    s.load(Some(f.path()));
    assert_eq!(s.error().unwrap().code(), "STU190");
    assert!(s.rows().is_empty());
}

/// C3: same verdict per test as one `lohuwika test --json` of all tests.
#[test]
fn verdicts_equal_cli_json() {
    let f = Folder::new();
    let file = f.tests(&[
        ("a", "pass"),
        ("b", "fail 1e-4 9"),
        ("c", "error E1013 simulation failed: timestep too small"),
        ("d", "pass"),
    ]);
    let out = Command::new(FAKE)
        .arg("test")
        .arg(&file)
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "a test in error: exit 1");
    let cli = parse_test_report(&String::from_utf8(out.stdout).unwrap()).unwrap();
    let mut s = session(&f);
    s.run_all();
    wait_done(&mut s, Duration::from_secs(10));
    assert_eq!(cli.len(), s.rows().len());
    for (verdict, row) in cli.iter().zip(s.rows()) {
        assert_eq!(verdict.name, row.test.name);
        assert_eq!(verdict.status, row.status, "{}", verdict.name);
    }
    assert_eq!(
        statuses(&s),
        [
            TestStatus::Pass,
            TestStatus::Fail,
            TestStatus::Error,
            TestStatus::Pass
        ]
    );
}

/// C4: engine crashes on test 2: row 2 `error` with exit code and last
/// stderr line; tests 1 and 3 finish.
#[test]
fn crash_on_test_2_others_finish() {
    let f = Folder::new();
    f.tests(&[
        ("one", "pass"),
        ("two", "crash 101 thread 'main' panicked at solver.rs:7"),
        ("three", "fail 2e-4 3"),
    ]);
    let mut s = session(&f);
    s.run_all();
    wait_done(&mut s, Duration::from_secs(10));
    assert_eq!(
        statuses(&s),
        [TestStatus::Pass, TestStatus::Error, TestStatus::Fail]
    );
    let two = &s.rows()[1];
    assert_eq!(
        two.detail.as_deref(),
        Some("exit code 101: thread 'main' panicked at solver.rs:7")
    );
    assert!(two.result.is_none());
    assert!(two.duration.is_some());
    // No CSV of the crashed test is kept.
    assert_eq!(f.results().len(), 2);
}

/// Exit 1 with a valid report (a test in `error`, e.g. E1442): JSON wins,
/// the row shows the engine message; no CSV kept; the next test runs.
#[test]
fn error_test_exit_1_reads_json() {
    let f = Folder::new();
    f.tests(&[
        ("bus", "error E1442 unknown probe 'v(vbus)' in test 'bus'"),
        ("after", "pass"),
    ]);
    let mut s = session(&f);
    s.run_all();
    wait_done(&mut s, Duration::from_secs(10));
    assert_eq!(statuses(&s), [TestStatus::Error, TestStatus::Pass]);
    let bus = &s.rows()[0];
    assert_eq!(
        bus.detail.as_deref(),
        Some("E1442 unknown probe 'v(vbus)' in test 'bus'")
    );
    assert_eq!(bus.duration, Some(Duration::from_millis(1)));
    assert!(bus.result.is_none());
    assert_eq!(f.results().len(), 1, "only the CSV of 'after'");
}

/// Exit 2 (command line error): the error line is the one before
/// `Run 'lohuwika --help' for usage.`. Here E1441: the test was removed from
/// the file after the list was read.
#[test]
fn exit_2_shows_error_line() {
    let f = Folder::new();
    f.tests(&[("gone", "pass"), ("kept", "pass")]);
    let mut s = session(&f);
    f.tests(&[("kept", "pass")]);
    s.run(&[0, 1]);
    wait_done(&mut s, Duration::from_secs(10));
    assert_eq!(statuses(&s), [TestStatus::Error, TestStatus::Pass]);
    assert_eq!(
        s.rows()[0].detail.as_deref(),
        Some("exit code 2: lohuwika: error E1441 unknown test 'gone'")
    );
    assert_eq!(f.results().len(), 1);
}

/// Exit 0 without JSON: `error` with STU191; version 2: STU192.
#[test]
fn bad_output_is_error_row() {
    let f = Folder::new();
    f.tests(&[("quiet", "quiet"), ("after", "pass")]);
    let mut s = session(&f);
    s.run_all();
    wait_done(&mut s, Duration::from_secs(10));
    assert_eq!(statuses(&s), [TestStatus::Error, TestStatus::Pass]);
    assert!(
        s.rows()[0]
            .detail
            .as_deref()
            .unwrap()
            .starts_with("error STU191: output of lohuwika test cannot be read: invalid JSON: "),
        "{:?}",
        s.rows()[0].detail
    );
    assert_eq!(f.results().len(), 1, "CSV of the unreadable test removed");
    assert_eq!(
        parse_test_report("").unwrap_err().code(),
        "STU191",
        "empty stdout"
    );
    let v2 = parse_test_report(r#"{"test_report_version":"2.0","tests":[]}"#).unwrap_err();
    assert_eq!(
        v2,
        Error::TestReportVersion {
            version: "2.0".to_string()
        }
    );
    assert_eq!(v2.to_string(), "test report version 2.0 not supported");
    let unknown = parse_test_report(
        r#"{"test_report_version":"1.0","tests":[{"name":"a","status":"skipped"}]}"#,
    )
    .unwrap_err();
    assert_eq!(
        unknown.to_string(),
        "output of lohuwika test cannot be read: unknown status 'skipped'"
    );
    let missing = parse_test_report(r#"{"test_report_version":"1.0"}"#).unwrap_err();
    assert_eq!(
        missing.to_string(),
        "output of lohuwika test cannot be read: field 'tests' missing or wrong type"
    );
}

/// Minor version 1.1 with unknown fields is read.
#[test]
fn minor_version_read() {
    let tests = parse_test_report(
        r#"{"test_report_version":"1.1","new":1,"tests":[{"name":"a","status":"pass","duration_ms":null,"failure":null,"extra":true}]}"#,
    )
    .unwrap();
    assert_eq!(tests.len(), 1);
    assert_eq!(tests[0].status, TestStatus::Pass);
    assert_eq!(tests[0].duration, None);
}

/// C6: stop during the run: ends within 3 s, the process is gone, later
/// tests do not start.
#[test]
fn stop_within_3_s_no_orphan() {
    let f = Folder::new();
    let tick = f.path().join("tick.txt");
    let tick_cmd = format!("tick {}", tick.display());
    f.tests(&[("long", tick_cmd.as_str()), ("next", "pass")]);
    let mut s = session(&f);
    s.run_all();
    let start = Instant::now();
    while !tick.is_file() {
        assert!(start.elapsed() < Duration::from_secs(10), "no tick");
        std::thread::sleep(Duration::from_millis(5));
    }
    s.stop();
    let took = wait_done(&mut s, Duration::from_secs(3));
    assert!(took < Duration::from_secs(3));
    assert_eq!(statuses(&s), [TestStatus::Stopped, TestStatus::NotRun]);
    // The process is gone: the file stops growing.
    std::thread::sleep(Duration::from_millis(100));
    let size = fs::metadata(&tick).unwrap().len();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(fs::metadata(&tick).unwrap().len(), size);
    assert_eq!(f.logged().len(), 1, "test 'next' must not start");
    assert!(f.results().is_empty(), "stopped result removed");
}

/// Dropping the session ends a running test (Studio closed).
#[test]
fn drop_ends_process() {
    let f = Folder::new();
    let tick = f.path().join("tick.txt");
    let tick_cmd = format!("tick {}", tick.display());
    f.tests(&[("long", tick_cmd.as_str())]);
    let mut s = session(&f);
    s.run_all();
    let start = Instant::now();
    while !tick.is_file() {
        assert!(start.elapsed() < Duration::from_secs(10), "no tick");
        std::thread::sleep(Duration::from_millis(5));
    }
    drop(s);
    std::thread::sleep(Duration::from_millis(100));
    let size = fs::metadata(&tick).unwrap().len();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(fs::metadata(&tick).unwrap().len(), size);
}

/// C7 (deferred): project CPU limit 2 is read, but `lohuwika test` has no
/// `--threads` yet (docs/api/test.md "Not yet", LoHuWiKa#008) and ends with
/// exit 2 on it: Studio does not pass it, the tests still run.
#[test]
fn project_limit_read_not_passed() {
    let f = Folder::new();
    f.threads("threads = 2");
    f.tests(&[("a", "pass"), ("b", "pass")]);
    assert_eq!(project_threads(f.path()), Some(2));
    let mut s = session(&f);
    s.run_all();
    wait_done(&mut s, Duration::from_secs(10));
    assert_eq!(statuses(&s), [TestStatus::Pass, TestStatus::Pass]);
    let calls = f.logged();
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|a| !a.iter().any(|a| a == "--threads")));
    let out = Command::new(FAKE)
        .args(["test", "x.lohuwika.toml", "--threads", "2"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "engine rejects --threads");
}

/// C8: no project limit (missing, `"auto"`, invalid): no `--threads`.
#[test]
fn no_limit_no_threads_argument() {
    for line in [
        "",
        "threads = \"auto\"",
        "threads = 0",
        "threads = -1",
        "threads = 1.5",
    ] {
        let f = Folder::new();
        f.threads(line);
        f.tests(&[("a", "pass")]);
        assert_eq!(project_threads(f.path()), None, "{line}");
        let mut s = session(&f);
        s.run_all();
        wait_done(&mut s, Duration::from_secs(10));
        let calls = f.logged();
        assert_eq!(calls.len(), 1);
        assert!(!calls[0].iter().any(|a| a == "--threads"), "{line}");
    }
    let f = Folder::new();
    assert_eq!(project_threads(f.path()), None, "no project file");
}

/// Command line of one test.
#[test]
fn args_of_one_test() {
    let request = TestRequest {
        file: PathBuf::from("p/board.lohuwika.toml"),
        name: "fan starts within 2 s".to_string(),
        result: PathBuf::from("p/results/x.csv"),
        libraries: Vec::new(),
    };
    let text = |r: &TestRequest| -> Vec<String> {
        test_args(r)
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    };
    assert_eq!(
        text(&request),
        [
            "test",
            "p/board.lohuwika.toml",
            "--test",
            "fan starts within 2 s",
            "--json",
            "-o",
            "p/results/x.csv"
        ]
    );
}

/// Engine missing: row `error` with STU030, the others still run.
#[test]
fn engine_missing_error_rows() {
    let f = Folder::new();
    f.tests(&[("a", "pass"), ("b", "pass")]);
    let mut s = TestSession::new(Box::new(CliTestEngine::with_lookup(None, None, None)));
    s.load(Some(f.path()));
    s.run_all();
    wait_done(&mut s, Duration::from_secs(3));
    assert_eq!(statuses(&s), [TestStatus::Error, TestStatus::Error]);
    assert!(
        s.rows()[0]
            .detail
            .as_deref()
            .unwrap()
            .starts_with("error STU030: ")
    );
    assert!(f.results().is_empty());
}

#[test]
fn last_stderr_line() {
    assert_eq!(last_line("first\nlast\n\n"), "last");
    assert_eq!(last_line("only\r\n"), "only");
    assert_eq!(last_line(""), "");
    let usage =
        "lohuwika: error E1443 -o needs exactly one --test\nRun 'lohuwika --help' for usage.\n";
    assert_eq!(
        error_line(usage),
        "lohuwika: error E1443 -o needs exactly one --test"
    );
    assert_eq!(error_line("first\nlast\n\n"), "last");
    assert_eq!(error_line(""), "");
}

/// Old project file ending `.mspice.toml` is found; with a new one next to // alter-name-fallback
/// it: several project files (STU190), as `lohuwika test` (E1303).
#[test]
fn old_project_file_found() {
    let f = Folder::new();
    let old = f.path().join("board.mspice.toml"); // alter-name-fallback
    fs::write(&old, "[[tests]]\nname = \"a\"\n").unwrap();
    assert_eq!(tests_file(f.path()).unwrap(), Some(old));
    assert_eq!(project_tests(f.path()).unwrap().len(), 1);
    fs::write(f.path().join("board.lohuwika.toml"), "").unwrap();
    assert_eq!(project_tests(f.path()).unwrap_err().code(), "STU190");
}

/// C3 with the real engine: Studio's verdicts equal `lohuwika test --json`
/// of all tests in one call (LoHuWiKa `docs/api/test.md`). Needs
/// `LOHUWIKA_BIN` with `lohuwika test` (LoHuWiKa#141): fails without it,
/// never skipped silently.
#[test]
#[ignore = "needs LOHUWIKA_BIN with `lohuwika test` (LoHuWiKa#141)"]
fn needs_engine_test_verdicts() {
    let engine = std::env::var_os("LOHUWIKA_BIN").expect("set LOHUWIKA_BIN");
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/tests");
    let f = Folder::new();
    for name in ["rc.cir", "rc.lohuwika.toml"] {
        fs::copy(data.join(name), f.path().join(name)).unwrap();
    }
    let out = Command::new(&engine)
        .arg("test")
        .arg(f.path().join("rc.lohuwika.toml"))
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "one test in error: exit 1");
    let cli = parse_test_report(&String::from_utf8_lossy(&out.stdout)).unwrap();
    let mut s = TestSession::new(Box::new(CliTestEngine::with_lookup(
        Some(PathBuf::from(engine)),
        None,
        None,
    )));
    s.load(Some(f.path()));
    s.run_all();
    wait_done(&mut s, Duration::from_secs(120));
    assert_eq!(cli.len(), s.rows().len());
    for (verdict, row) in cli.iter().zip(s.rows()) {
        assert_eq!(verdict.name, row.test.name);
        assert_eq!(verdict.status, row.status, "{}", verdict.name);
        assert_eq!(verdict.failure, row.failure, "{}", verdict.name);
        assert_eq!(verdict.message, row.detail, "{}", verdict.name);
    }
    assert_eq!(
        statuses(&s),
        [
            TestStatus::Pass,
            TestStatus::Fail,
            TestStatus::Pass,
            TestStatus::Error
        ]
    );
    // Failing time of the real result CSV: 2 ms, v(out) first.
    let fail = &s.rows()[1];
    let (result, time) = fail.failing_time().unwrap();
    assert_eq!(time, 0.002);
    assert!(
        fs::read_to_string(result)
            .unwrap()
            .starts_with("time,v(in),v(out)")
    );
    assert_eq!(fail.signals()[0], "v(out)");
    assert_eq!(f.results().len(), 3, "no CSV for the error test");
}

// ----- studio#046: part library for projects with devices -----

/// Project with devices (`fake_needs_library`); with `own_library`, a part
/// library `libraries/` in the project folder.
fn devices_project(own_library: bool) -> Folder {
    let f = Folder::new();
    let file = f.tests(&[("fan runs", "pass")]);
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, format!("fake_needs_library = true\n{text}")).unwrap();
    if own_library {
        fs::create_dir(f.path().join("libraries")).unwrap();
        fs::write(f.path().join("libraries/library.toml"), "").unwrap();
    }
    f
}

/// R1: the library of the project goes to `lohuwika test` as `--library`;
/// the test runs. Failed before studio#046 (E1516 row).
#[test]
fn project_library_is_passed_to_test() {
    let f = devices_project(true);
    let mut s = session(&f);
    s.run_all();
    wait_done(&mut s, Duration::from_secs(10));
    assert_eq!(statuses(&s), [TestStatus::Pass]);
    let library = f.path().join("libraries").display().to_string();
    let call = &f.logged()[0];
    let at = call.iter().position(|a| a == "--library").unwrap();
    assert_eq!(call[at + 1], library);
    assert_eq!(call.iter().filter(|a| *a == "--library").count(), 1);
}

/// R3: no library for a project with devices: the engine error with its code
/// in the row, as for other engine errors.
#[test]
fn missing_library_shows_engine_error() {
    let f = devices_project(false);
    let mut s = session(&f);
    s.run_all();
    wait_done(&mut s, Duration::from_secs(10));
    assert_eq!(statuses(&s), [TestStatus::Error]);
    let file = f.path().join("board.lohuwika.toml").display().to_string();
    assert_eq!(
        s.rows()[0].detail.as_deref(),
        Some(
            format!(
                "exit code 1: {file}:1: error E1516: devices: devices need a part library: give --library <dir>"
            )
            .as_str()
        )
    );
    assert!(!f.logged()[0].contains(&"--library".to_string()));
}

/// R1, R2: arguments with libraries, in order; without, as before.
#[test]
fn args_with_libraries() {
    let request = TestRequest {
        file: PathBuf::from("p/fan.lohuwika.toml"),
        name: "fan runs".to_string(),
        result: PathBuf::from("p/results/x.csv"),
        libraries: vec![
            PathBuf::from("lohuwika/library"),
            PathBuf::from("p/libraries"),
        ],
    };
    let args: Vec<String> = test_args(&request)
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        args,
        [
            "test",
            "p/fan.lohuwika.toml",
            "--test",
            "fan runs",
            "--library",
            "lohuwika/library",
            "--library",
            "p/libraries",
            "--json",
            "-o",
            "p/results/x.csv"
        ]
    );
}

/// R1 with the real engine: the fan-board example of LoHuWiKa#335 passes in
/// the test runner, with the LoHuWiKa library next to `LOHUWIKA_BIN`.
#[test]
#[ignore = "needs LOHUWIKA_BIN of a LoHuWiKa checkout with library/ and #335"]
fn needs_engine_devices_test_passes() {
    let engine = std::env::var_os("LOHUWIKA_BIN").expect("set LOHUWIKA_BIN");
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/stimuli");
    let f = Folder::new();
    for name in ["board.cir", "fan-board.net", "fan-board.lohuwika.toml"] {
        fs::copy(data.join(name), f.path().join(name)).unwrap();
    }
    let mut s = TestSession::new(Box::new(CliTestEngine::with_lookup(
        Some(PathBuf::from(engine)),
        None,
        None,
    )));
    s.load(Some(f.path()));
    s.run_all();
    wait_done(&mut s, Duration::from_secs(120));
    assert_eq!(statuses(&s), [TestStatus::Pass], "{:?}", s.rows()[0].detail);
}
