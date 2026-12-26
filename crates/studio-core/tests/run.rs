// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! studio#004: runs of the `lohuwika` program. Process handling with the test
//! helper `fake-engine`; equality with the real `lohuwika` (`LOHUWIKA_BIN`).

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use studio_core::{
    CliRunner, Error, RunControl, RunEvent, RunRequest, Runner, Settings, cases, find_engine,
    reserve_result, results,
};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-engine");

/// Project-like folder with `cases/` and `results/`.
struct Folder {
    dir: tempfile::TempDir,
}

impl Folder {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("cases")).unwrap();
        fs::create_dir(dir.path().join("results")).unwrap();
        Self { dir }
    }

    fn case(&self, name: &str, command: &str) -> PathBuf {
        let path = self.dir.path().join("cases").join(name);
        fs::write(&path, format!("{command}\n")).unwrap();
        path
    }

    fn results(&self) -> PathBuf {
        self.dir.path().join("results")
    }

    fn request(&self, case: &Path) -> RunRequest {
        RunRequest {
            case: case.to_path_buf(),
            results_dir: self.results(),
        }
    }

    fn result_files(&self) -> Vec<PathBuf> {
        results(&self.results())
    }
}

fn fake_runner() -> CliRunner {
    CliRunner::with_lookup(Some(PathBuf::from(FAKE)), None, None)
}

/// Polls until the run ends, at most `limit`; the end state.
fn wait_end(runner: &mut dyn Runner, limit: Duration) -> RunEvent {
    let start = Instant::now();
    loop {
        let event = runner.poll();
        if event != RunEvent::Running {
            return event;
        }
        assert!(start.elapsed() < limit, "run did not end within {limit:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

// TC-043-2: the `Running` check right after `start` moved to
// `running_while_engine_runs`. The `sleep 200` fake can end before the first
// `poll` on a busy machine; there the engine is alive for sure.
#[test]
fn fake_runs_ok() {
    let f = Folder::new();
    let case = f.case("rc.cir", "sleep 200");
    let mut runner = fake_runner();
    assert_eq!(runner.poll(), RunEvent::Idle);
    let handle = runner.start(f.request(&case)).unwrap();
    assert_eq!(
        wait_end(&mut runner, Duration::from_secs(10)),
        RunEvent::Finished {
            result: handle.result.clone()
        }
    );
    assert_eq!(
        fs::read_to_string(&handle.result).unwrap(),
        "time,v(a)\n0,0\n1e-06,1\n"
    );
    let name = handle.result.file_name().unwrap().to_string_lossy();
    assert!(name.starts_with("rc-") && name.ends_with("Z.csv"), "{name}");
    // The end state stays.
    assert!(matches!(runner.poll(), RunEvent::Finished { .. }));
}

/// TC-043-2: `Running` while the engine process is alive. `hang` writes its
/// partial file and then waits until it is killed, so once the file has
/// content the process runs for sure.
#[test]
fn running_while_engine_runs() {
    let f = Folder::new();
    let case = f.case("rc.cir", "hang");
    let mut runner = fake_runner();
    let result = runner.start(f.request(&case)).unwrap().result;
    let start = Instant::now();
    while fs::read(&result).map_or(true, |b| b.is_empty()) {
        assert!(start.elapsed() < Duration::from_secs(10), "no partial file");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(runner.poll(), RunEvent::Running);
    assert_eq!(runner.poll(), RunEvent::Running);
    runner.stop();
    assert_eq!(
        wait_end(&mut runner, Duration::from_secs(3)),
        RunEvent::Stopped
    );
}

/// Dependencies on engine crates in a `Cargo.toml` text or Rust source.
fn engine_deps(text: &str) -> Vec<&'static str> {
    [
        "lohuwika-core",
        "lohuwika_core",
        "lohuwika-spice",
        "lohuwika_spice",
        "lohuwika-libformat",
        "lohuwika_libformat",
    ]
    .into_iter()
    .filter(|name| text.contains(name))
    .collect()
}

#[test]
fn no_engine_logic() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    for krate in ["studio-core", "studio-app"] {
        let dir = root.join(krate);
        let mut files = vec![dir.join("Cargo.toml")];
        for e in fs::read_dir(dir.join("src")).unwrap().flatten() {
            if e.path().extension().is_some_and(|x| x == "rs") {
                files.push(e.path());
            }
        }
        for file in files {
            let text = fs::read_to_string(&file).unwrap();
            for name in engine_deps(&text) {
                found.push(format!("{}: {name}", file.display()));
            }
        }
    }
    assert_eq!(found, Vec::<String>::new());
    // A copy with an engine dependency is found.
    let toml = fs::read_to_string(root.join("studio-core/Cargo.toml")).unwrap();
    let changed = toml.replace(
        "[dependencies]\n",
        "[dependencies]\nlohuwika-core = { path = \"../../lohuwika/crates/lohuwika-core\" }\n",
    );
    assert_eq!(engine_deps(&changed), ["lohuwika-core"]);
}

#[test]
fn finds_by_env() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = dir.path().join(if cfg!(windows) {
        "lohuwika.exe"
    } else {
        "lohuwika"
    });
    fs::write(&in_path, "").unwrap();
    let path_var = OsString::from(dir.path());
    // LOHUWIKA_BIN wins over PATH, the setting over both.
    assert_eq!(
        find_engine(None, Some("/opt/x/lohuwika".as_ref()), Some(&path_var)),
        Ok(PathBuf::from("/opt/x/lohuwika"))
    );
    assert_eq!(
        find_engine(
            Some(Path::new("/set/lohuwika")),
            Some("/opt/x/lohuwika".as_ref()),
            Some(&path_var)
        ),
        Ok(PathBuf::from("/set/lohuwika"))
    );
    assert_eq!(find_engine(None, None, Some(&path_var)), Ok(in_path));
    // An empty LOHUWIKA_BIN counts as not set.
    assert!(find_engine(None, Some("".as_ref()), Some(&path_var)).is_ok());
}

#[test]
fn engine_missing() {
    let f = Folder::new();
    let case = f.case("rc.cir", "ok");
    let empty = tempfile::tempdir().unwrap();
    let mut runner = CliRunner::with_lookup(None, None, Some(empty.path().into()));
    let error = runner.start(f.request(&case)).unwrap_err();
    assert_eq!(error.code(), "STU030");
    assert_eq!(
        error.to_string(),
        "cannot find the LoHuWiKa engine program 'lohuwika'. Set its path in Settings or the environment variable LOHUWIKA_BIN"
    );
    assert_eq!(f.result_files(), Vec::<PathBuf>::new());
    assert_eq!(runner.poll(), RunEvent::Idle);
}

#[test]
fn result_name_unique() {
    let f = Folder::new();
    let case = f.case("rc.cir", "ok");
    let mut runner = fake_runner();
    let first = runner.start(f.request(&case)).unwrap().result;
    assert!(matches!(
        wait_end(&mut runner, Duration::from_secs(10)),
        RunEvent::Finished { .. }
    ));
    let first_bytes = fs::read(&first).unwrap();
    let second = runner.start(f.request(&case)).unwrap().result;
    assert!(matches!(
        wait_end(&mut runner, Duration::from_secs(10)),
        RunEvent::Finished { .. }
    ));
    assert_ne!(first, second);
    assert_eq!(fs::read(&first).unwrap(), first_bytes);
    assert_eq!(f.result_files().len(), 2);
}

#[test]
fn never_overwrites() {
    let f = Folder::new();
    let case = f.case("rc.cir", "ok");
    let seconds = 1_796_986_335;
    let old = f.results().join("rc-20261211T105215Z.csv");
    fs::write(&old, "old result").unwrap();
    let new = reserve_result(&f.results(), &case, seconds).unwrap();
    assert_eq!(new, f.results().join("rc-20261211T105215Z-2.csv"));
    assert_eq!(
        reserve_result(&f.results(), &case, seconds).unwrap(),
        f.results().join("rc-20261211T105215Z-3.csv")
    );
    assert_eq!(fs::read_to_string(&old).unwrap(), "old result");
}

#[test]
fn stop_removes_partial() {
    let f = Folder::new();
    let older = f.results().join("rc-20200101T000000Z.csv");
    fs::write(&older, "older").unwrap();
    let case = f.case("rc.cir", "hang");
    let mut runner = fake_runner();
    let result = runner.start(f.request(&case)).unwrap().result;
    // Wait until the engine has written its partial file.
    let start = Instant::now();
    while fs::read(&result).map_or(true, |b| b.is_empty()) {
        assert!(start.elapsed() < Duration::from_secs(10), "no partial file");
        std::thread::sleep(Duration::from_millis(10));
    }
    runner.stop();
    assert_eq!(
        wait_end(&mut runner, Duration::from_secs(3)),
        RunEvent::Stopped
    );
    assert!(!result.exists(), "partial result removed");
    assert_eq!(fs::read_to_string(&older).unwrap(), "older");
    assert_eq!(f.result_files(), [older]);
}

#[test]
fn stop_hanging() {
    let f = Folder::new();
    let case = f.case("rc.cir", "hang");
    let mut runner = fake_runner();
    runner.start(f.request(&case)).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let start = Instant::now();
    runner.stop();
    assert_eq!(
        wait_end(&mut runner, Duration::from_secs(3)),
        RunEvent::Stopped
    );
    assert!(start.elapsed() < Duration::from_secs(3));
    // A second stop after the end does nothing.
    runner.stop();
    assert_eq!(runner.poll(), RunEvent::Stopped);
}

#[test]
fn failure_reported() {
    let f = Folder::new();
    let case = f.case("rc.cir", "fail 2 boom");
    let mut runner = fake_runner();
    runner.start(f.request(&case)).unwrap();
    let event = wait_end(&mut runner, Duration::from_secs(10));
    let RunEvent::Failed { error } = event else {
        panic!("expected Failed, got {event:?}");
    };
    assert_eq!(error.code(), "STU031");
    assert_eq!(error.to_string(), "simulation failed: boom");
    assert_eq!(f.result_files(), Vec::<PathBuf>::new());
}

#[test]
fn start_error() {
    let f = Folder::new();
    let case = f.case("rc.cir", "ok");
    let engine = tempfile::tempdir().unwrap();
    let mut runner = CliRunner::with_lookup(Some(engine.path().to_path_buf()), None, None);
    let error = runner.start(f.request(&case)).unwrap_err();
    assert_eq!(error.code(), "STU033");
    let prefix = format!("cannot start '{}': ", engine.path().display());
    let text = error.to_string();
    assert!(
        text.starts_with(&prefix) && text.len() > prefix.len(),
        "{text}"
    );
    assert_eq!(runner.poll(), RunEvent::Idle);
    assert_eq!(f.result_files(), Vec::<PathBuf>::new());
}

#[test]
fn second_run_rejected() {
    let f = Folder::new();
    let case = f.case("rc.cir", "sleep 500");
    let mut runner = fake_runner();
    let first = runner.start(f.request(&case)).unwrap().result;
    let error = runner.start(f.request(&case)).unwrap_err();
    assert_eq!(
        (error.code(), error.to_string().as_str()),
        ("STU032", "a simulation is already running")
    );
    assert_eq!(
        wait_end(&mut runner, Duration::from_secs(10)),
        RunEvent::Finished {
            result: first.clone()
        }
    );
    assert_eq!(
        fs::read_to_string(&first).unwrap(),
        "time,v(a)\n0,0\n1e-06,1\n"
    );
    assert_eq!(f.result_files(), [first]);
}

#[test]
fn case_missing() {
    let f = Folder::new();
    let case = f.dir.path().join("cases").join("gone.cir");
    let tick = f.dir.path().join("tick.txt");
    let mut runner = fake_runner();
    let error = runner.start(f.request(&case)).unwrap_err();
    assert_eq!(error.code(), "STU034");
    assert_eq!(
        error.to_string(),
        format!("case '{}' not found", case.display())
    );
    assert_eq!(runner.poll(), RunEvent::Idle);
    assert!(!tick.exists());
    assert_eq!(f.result_files(), Vec::<PathBuf>::new());
}

// TC-043-1: no `Running` check right after the second start. The `ok` fake
// can end before the first `poll` (studio#005, #043). Instead the second run
// must end with its own new result file, so a runner that does not start
// again (old end state) still fails.
#[test]
fn run_after_finish() {
    let f = Folder::new();
    let case = f.case("rc.cir", "ok");
    let mut runner = fake_runner();
    let first = runner.start(f.request(&case)).unwrap().result;
    assert_eq!(
        wait_end(&mut runner, Duration::from_secs(10)),
        RunEvent::Finished {
            result: first.clone()
        }
    );
    let second = runner.start(f.request(&case)).unwrap().result;
    assert_ne!(second, first);
    assert_eq!(
        wait_end(&mut runner, Duration::from_secs(10)),
        RunEvent::Finished {
            result: second.clone()
        }
    );
    assert_eq!(
        fs::read_to_string(&second).unwrap(),
        "time,v(a)\n0,0\n1e-06,1\n"
    );
}

/// Size of `file` after it stopped growing for 300 ms, at most `limit`.
fn settled_len(file: &Path, limit: Duration) -> Option<u64> {
    let start = Instant::now();
    let mut last = fs::metadata(file).map(|m| m.len()).unwrap_or(0);
    loop {
        std::thread::sleep(Duration::from_millis(300));
        let now = fs::metadata(file).map(|m| m.len()).unwrap_or(0);
        if now == last {
            return Some(now);
        }
        if start.elapsed() > limit {
            return None;
        }
        last = now;
    }
}

#[test]
fn drop_while_running_ends_the_process() {
    let f = Folder::new();
    let tick = f.dir.path().join("tick.txt");
    let case = f.case("rc.cir", &format!("tick {}", tick.display()));
    let mut runner = fake_runner();
    let result = runner.start(f.request(&case)).unwrap().result;
    let start = Instant::now();
    while !tick.exists() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "engine did not start"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    drop(runner);
    // No process left: the tick file stops growing.
    assert!(
        settled_len(&tick, Duration::from_secs(3)).is_some(),
        "engine still runs"
    );
    assert!(!result.exists());
}

#[test]
fn run_control_keeps_start_errors_and_one_run() {
    let f = Folder::new();
    let case = f.case("rc.cir", "sleep 300");
    let mut control = RunControl::new(Box::new(fake_runner()));
    control.run(&f.dir.path().join("cases/none.cir"), &f.results());
    assert_eq!(control.error().map(Error::code), Some("STU034"));
    assert_eq!(control.state(), &RunEvent::Idle);
    control.run(&case, &f.results());
    assert!(control.is_running() && control.error().is_none());
    control.run(&case, &f.results());
    assert_eq!(control.error().map(Error::code), Some("STU032"));
    let start = Instant::now();
    while control.poll() == &RunEvent::Running {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(matches!(control.state(), RunEvent::Finished { .. }));
    assert_eq!(control.case(), Some(case.as_path()));
}

#[test]
fn cases_and_results_lists() {
    let f = Folder::new();
    f.case("b.cir", "ok");
    f.case("a.cir", "ok");
    f.case(".hidden", "ok");
    fs::write(f.results().join("a-20260101T000000Z.csv"), "").unwrap();
    fs::write(f.results().join("a-20260102T000000Z.csv"), "").unwrap();
    fs::write(f.results().join("notes.txt"), "").unwrap();
    let names = |list: Vec<PathBuf>| {
        list.iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(cases(&f.dir.path().join("cases"))),
        ["a.cir", "b.cir"]
    );
    assert_eq!(
        names(f.result_files()),
        ["a-20260102T000000Z.csv", "a-20260101T000000Z.csv"]
    );
    assert_eq!(cases(&f.dir.path().join("missing")), Vec::<PathBuf>::new());
}

#[test]
fn settings_roundtrip_and_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("cfg").join("studio-settings.toml");
    assert_eq!(Settings::load(&file), Settings::default());
    let s = Settings {
        lohuwika_path: Some(PathBuf::from("/opt/lohuwika/lohuwika")),
    };
    s.save(&file).unwrap();
    assert_eq!(Settings::load(&file), s);
    fs::write(&file, "lohuwika_path = [").unwrap();
    assert_eq!(Settings::load(&file), Settings::default());
    fs::write(&file, "lohuwika_path = \"  \"").unwrap();
    assert_eq!(Settings::load(&file).lohuwika_path, None);
}

/// First byte where `a` and `b` differ, or the shorter length.
fn first_difference(a: &[u8], b: &[u8]) -> Option<usize> {
    a.iter()
        .zip(b)
        .position(|(x, y)| x != y)
        .or_else(|| (a.len() != b.len()).then_some(a.len().min(b.len())))
}

#[test]
fn compare_detects_one_changed_byte() {
    let a = b"time,v(out)\n0,0\n".to_vec();
    assert_eq!(first_difference(&a, &a), None);
    let mut b = a.clone();
    b[5] ^= 1;
    assert_eq!(first_difference(&a, &b), Some(5));
    assert_eq!(first_difference(&a, &a[..4]), Some(4));
}

/// Example netlist of this repository, run by Studio and by `lohuwika run -o`.
const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/rc.cir");

#[test]
#[ignore = "needs the lohuwika program in LOHUWIKA_BIN"]
fn needs_engine_equals_cli() {
    let engine = std::env::var_os("LOHUWIKA_BIN").expect("LOHUWIKA_BIN");
    let f = Folder::new();
    let case = f.dir.path().join("cases").join("rc.cir");
    fs::copy(EXAMPLE, &case).unwrap();
    let mut runner = CliRunner::with_lookup(Some(PathBuf::from(&engine)), None, None);
    let result = runner.start(f.request(&case)).unwrap().result;
    assert_eq!(
        wait_end(&mut runner, Duration::from_secs(60)),
        RunEvent::Finished {
            result: result.clone()
        }
    );
    let direct = f.dir.path().join("direct.csv");
    let status = std::process::Command::new(&engine)
        .arg("run")
        .arg("-o")
        .arg(&direct)
        .arg(&case)
        .status()
        .unwrap();
    assert!(status.success());
    let studio = fs::read(&result).unwrap();
    let cli = fs::read(&direct).unwrap();
    assert!(studio.len() > 100, "result has data");
    assert_eq!(
        first_difference(&studio, &cli),
        None,
        "Studio result differs from lohuwika run"
    );
}

/// studio#005 C3: the engine gets `--progress=json --progress-interval 0.1`
/// before the case; its stderr lines reach the parser.
#[test]
fn progress_flag_passed() {
    let f = Folder::new();
    let log = f.dir.path().join("args.log");
    let lines = f.dir.path().join("lines.txt");
    fs::write(
        &lines,
        "{\"schema\":1,\"event\":\"start\",\"fraction\":0.0,\"t\":0.0}\n\
         {\"schema\":1,\"event\":\"progress\",\"fraction\":0.5,\"t\":0.001}\n",
    )
    .unwrap();
    let case = f.case(
        "rc.cir",
        &format!("progress 0 0 {}\nargs {}", lines.display(), log.display()),
    );
    let mut run = RunControl::new(Box::new(fake_runner()));
    run.run(&case, &f.results());
    let start = Instant::now();
    while run.poll() == &RunEvent::Running {
        assert!(start.elapsed() < Duration::from_secs(10), "run did not end");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(matches!(run.state(), RunEvent::Finished { .. }));
    let text = fs::read_to_string(&log).unwrap();
    let args: Vec<&str> = text.trim_end().split('\t').collect();
    let at = args.iter().position(|a| *a == "--progress=json").unwrap();
    assert_eq!(
        args[at + 1..],
        ["--progress-interval", "0.1", case.to_str().unwrap()]
    );
    assert_eq!(
        args.iter().filter(|a| a.starts_with("--progress")).count(),
        2
    );
    assert_eq!(run.progress().events(), 2);
    assert_eq!(run.progress().t(), Some(0.001));
    assert_eq!(run.progress().problems(), 0);
}
