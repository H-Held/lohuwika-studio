// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! studio#006: CPU core setting per project. `threads` in
//! `studio-project.toml`, `lohuwika run --threads <n|auto>`, `STU050`, `STU051`.
//! Process handling with the test helper `fake-engine`; equality with the real
//! `lohuwika` (`LOHUWIKA_BIN`, LoHuWiKa#008).

use std::fs;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use studio_core::{
    CliRunner, Error, PROJECT_FILE, Project, RunControl, RunEvent, RunRequest, Runner, Threads,
};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-engine");
const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/rc.cir");
const FAKE_RESULT: &str = "time,v(a)\n0,0\n1e-06,1\n";

fn count(n: u32) -> Threads {
    Threads::Count(NonZeroU32::new(n).unwrap())
}

fn project_file(project: &Project) -> PathBuf {
    project.dir().join(PROJECT_FILE)
}

/// Project file with the given `threads` line.
fn project_with(line: &str) -> (tempfile::TempDir, PathBuf) {
    let parent = tempfile::tempdir().unwrap();
    let dir = parent.path().join("P");
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join(PROJECT_FILE),
        format!("studio_project_format = \"1.0\"\nname = \"P\"\n{line}\n"),
    )
    .unwrap();
    (parent, dir)
}

/// Folder with `cases/` and `results/`.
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

    /// Case whose fake-engine command is `command`; the engine logs its
    /// arguments to `args.log`.
    fn case(&self, command: &str) -> PathBuf {
        let path = self.dir.path().join("cases").join("rc.cir");
        fs::write(&path, format!("{command}\nargs {}\n", self.log().display())).unwrap();
        path
    }

    fn log(&self) -> PathBuf {
        self.dir.path().join("args.log")
    }

    /// Argument lists of all engine calls so far.
    fn calls(&self) -> Vec<Vec<String>> {
        fs::read_to_string(self.log())
            .unwrap_or_default()
            .lines()
            .map(|line| line.split('\t').map(str::to_string).collect())
            .collect()
    }

    fn request(&self, case: &Path) -> RunRequest {
        RunRequest {
            case: case.to_path_buf(),
            results_dir: self.dir.path().join("results"),
        }
    }
}

fn fake_runner() -> CliRunner {
    CliRunner::with_lookup(Some(PathBuf::from(FAKE)), None, None)
}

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

/// Value after `--threads`; panics if the option is missing or given twice.
fn threads_arg(args: &[String]) -> String {
    let at: Vec<usize> = args
        .iter()
        .enumerate()
        .filter(|(_, a)| *a == "--threads")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(at.len(), 1, "exactly one --threads in {args:?}");
    args[at[0] + 1].clone()
}

/// C1: 4 is written as `threads = 4` and read back; Auto writes no key.
#[test]
fn saves_and_loads() {
    let parent = tempfile::tempdir().unwrap();
    let mut project = Project::create(parent.path(), "P").unwrap();
    assert_eq!(project.threads(), Threads::Auto);
    assert!(
        !fs::read_to_string(project_file(&project))
            .unwrap()
            .contains("threads")
    );
    project.set_threads(count(4)).unwrap();
    let text = fs::read_to_string(project_file(&project)).unwrap();
    assert!(text.lines().any(|l| l == "threads = 4"), "{text}");
    assert!(
        text.contains("studio_project_format = \"1.0\""),
        "format stays 1.0"
    );
    assert!(text.contains("name = \"P\""), "other keys stay");
    let reopened = Project::open(project.dir()).unwrap();
    assert_eq!(reopened.threads(), count(4));
    assert_eq!(reopened.threads_error(), None);
    project.set_threads(Threads::Auto).unwrap();
    let text = fs::read_to_string(project_file(&project)).unwrap();
    assert!(!text.contains("threads"), "{text}");
    assert_eq!(
        Project::open(project.dir()).unwrap().threads(),
        Threads::Auto
    );
}

/// C1: `"auto"` and a missing key read as Auto; a comment stays when saving.
#[test]
fn saves_and_loads_auto_text_and_comments() {
    let (_parent, dir) = project_with("threads = \"auto\"");
    let project = Project::open(&dir).unwrap();
    assert_eq!(project.threads(), Threads::Auto);
    assert_eq!(project.threads_error(), None);
    let (_parent, dir) = project_with("# my note");
    let mut project = Project::open(&dir).unwrap();
    assert_eq!(project.threads(), Threads::Auto);
    project.set_threads(count(2)).unwrap();
    let text = fs::read_to_string(dir.join(PROJECT_FILE)).unwrap();
    assert!(text.contains("# my note"), "{text}");
    assert!(text.lines().any(|l| l == "threads = 2"), "{text}");
}

/// C2: invalid values give the exact `STU051` text, open with Auto, and leave
/// the file unchanged.
#[test]
fn rejects_invalid() {
    for (line, shown) in [
        ("threads = 0", "0"),
        ("threads = -1", "-1"),
        ("threads = \"abc\"", "abc"),
        ("threads = 1.5", "1.5"),
        ("threads = \"AUTO\"", "AUTO"),
        ("threads = true", "true"),
        ("threads = 4294967296", "4294967296"),
    ] {
        let (_parent, dir) = project_with(line);
        let before = fs::read(dir.join(PROJECT_FILE)).unwrap();
        let project = Project::open(&dir).unwrap();
        assert_eq!(project.threads(), Threads::Auto, "{line}");
        let error = project.threads_error().expect(line);
        assert_eq!(error.code(), "STU051");
        assert_eq!(
            error.to_string(),
            format!(
                "invalid threads value '{shown}' in studio-project.toml: use \"auto\" or a whole number from 1"
            )
        );
        assert_eq!(fs::read(dir.join(PROJECT_FILE)).unwrap(), before, "{line}");
    }
}

/// STU014: a read-only project file keeps its bytes; the value is used for
/// this session.
#[test]
fn rejects_invalid_read_only_file() {
    let (_parent, dir) = project_with("threads = 2");
    let file = dir.join(PROJECT_FILE);
    let before = fs::read(&file).unwrap();
    let mut permissions = fs::metadata(&file).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file, permissions.clone()).unwrap();
    // As root (Docker, many CI runners) a read-only file stays writable;
    // the save error cannot occur there (as studio#023).
    if fs::OpenOptions::new().append(true).open(&file).is_ok() {
        println!("skipped: file writable (root?)");
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(&file, permissions).unwrap();
        return;
    }
    let mut project = Project::open(&dir).unwrap();
    let error = project.set_threads(count(3)).unwrap_err();
    assert_eq!(error.code(), "STU014");
    assert!(
        error
            .to_string()
            .starts_with(&format!("cannot write '{}': ", file.display())),
        "{error}"
    );
    assert_eq!(project.threads(), count(3), "used for this session");
    assert_eq!(fs::read(&file).unwrap(), before);
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    fs::set_permissions(&file, permissions).unwrap();
}

/// C3: the fake engine gets `--threads 4`; with Auto `--threads auto`.
#[test]
fn passes_option() {
    let f = Folder::new();
    let case = f.case("ok");
    let mut runner = fake_runner();
    runner.set_threads(count(4));
    runner.start(f.request(&case)).unwrap();
    assert!(matches!(
        wait_end(&mut runner, Duration::from_secs(10)),
        RunEvent::Finished { .. }
    ));
    runner.set_threads(Threads::Auto);
    runner.start(f.request(&case)).unwrap();
    wait_end(&mut runner, Duration::from_secs(10));
    let calls = f.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(threads_arg(&calls[0]), "4");
    assert_eq!(threads_arg(&calls[1]), "auto");
    assert_eq!(calls[0][0], "run");
    assert_eq!(calls[0].last(), Some(&case.display().to_string()));
}

/// C4: no run without `--threads`: new runner, Auto, 1, 64, and through
/// `RunControl`.
#[test]
fn never_omits() {
    let f = Folder::new();
    let case = f.case("ok");
    let mut runner = fake_runner();
    runner.start(f.request(&case)).unwrap();
    wait_end(&mut runner, Duration::from_secs(10));
    for threads in [Threads::Auto, count(1), count(64)] {
        runner.set_threads(threads);
        runner.start(f.request(&case)).unwrap();
        wait_end(&mut runner, Duration::from_secs(10));
    }
    let mut control = RunControl::new(Box::new(fake_runner()));
    control.run(&case, &f.dir.path().join("results"));
    let start = Instant::now();
    while control.poll() == &RunEvent::Running {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
    }
    let values: Vec<String> = f.calls().iter().map(|args| threads_arg(args)).collect();
    assert_eq!(values, ["auto", "auto", "1", "64", "auto"]);
}

/// C10: an engine without `--threads` (exit 2, `unknown option`): `STU050`,
/// state `Failed`, no result kept.
#[test]
fn old_engine() {
    let f = Folder::new();
    let case = f.case("fail 2 lohuwika: error: unknown option '--threads'");
    let mut runner = fake_runner();
    let result = runner.start(f.request(&case)).unwrap().result;
    let end = wait_end(&mut runner, Duration::from_secs(10));
    assert_eq!(
        end,
        RunEvent::Failed {
            error: Error::ThreadsUnsupported
        }
    );
    assert_eq!(Error::ThreadsUnsupported.code(), "STU050");
    assert_eq!(
        Error::ThreadsUnsupported.to_string(),
        "this LoHuWiKa engine does not support --threads. Update LoHuWiKa to a version with core control"
    );
    assert!(!result.exists());
}

/// C10: another unknown option or exit code stays `STU031`.
#[test]
fn old_engine_other_errors_stay_stu031() {
    for command in [
        "fail 2 lohuwika: error: unknown option '--bogus'",
        "fail 1 lohuwika: error: unknown option '--threads'",
    ] {
        let f = Folder::new();
        let case = f.case(command);
        let mut runner = fake_runner();
        runner.start(f.request(&case)).unwrap();
        let RunEvent::Failed { error } = wait_end(&mut runner, Duration::from_secs(10)) else {
            panic!("{command}: not failed");
        };
        assert_eq!(error.code(), "STU031", "{command}");
    }
}

/// C15: an engine that accepts `--threads`: no `STU050`, state `Finished`.
#[test]
fn new_engine_no_error() {
    let f = Folder::new();
    let case = f.case("ok");
    let mut control = RunControl::new(Box::new(fake_runner()));
    control.set_threads(count(4));
    control.run(&case, &f.dir.path().join("results"));
    assert_eq!(control.error(), None);
    let start = Instant::now();
    while control.poll() == &RunEvent::Running {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(matches!(control.state(), RunEvent::Finished { .. }));
    assert_eq!(control.error(), None);
    assert_eq!(threads_arg(&f.calls()[0]), "4");
}

/// C14: with `--threads 4` the result is exactly what the engine wrote, and
/// Studio adds nothing to the engine's output.
#[test]
fn engine_output_unchanged() {
    let f = Folder::new();
    let case = f.case("ok");
    let mut runner = fake_runner();
    runner.set_threads(count(4));
    let result = runner.start(f.request(&case)).unwrap().result;
    assert_eq!(
        wait_end(&mut runner, Duration::from_secs(10)),
        RunEvent::Finished {
            result: result.clone()
        }
    );
    assert_eq!(fs::read(&result).unwrap(), FAKE_RESULT.as_bytes());
    assert_eq!(runner.stderr(), "");
}

/// Words that mean thread work in Studio's own code (R5).
const THREAD_POOL_WORDS: [&str; 4] = ["rayon", "ThreadPool", "threadpool", "thread_pool"];

/// Files under `dir` (Rust sources and `Cargo.toml`) that contain a word of
/// [`THREAD_POOL_WORDS`].
fn thread_pool_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if name != "tests" && name != "target" {
                    stack.push(path);
                }
            } else if name.ends_with(".rs") || name == "Cargo.toml" {
                let text = fs::read_to_string(&path).unwrap();
                if THREAD_POOL_WORDS.iter().any(|word| text.contains(word)) {
                    found.push(path);
                }
            }
        }
    }
    found
}

/// C9: Studio's sources hold no thread pool; a copy that adds one is found.
#[test]
fn no_thread_code() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    assert!(crates.join("studio-app").join("src").is_dir());
    assert_eq!(thread_pool_files(crates), Vec::<PathBuf>::new());
    let root = crates.parent().unwrap();
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(!THREAD_POOL_WORDS.iter().any(|w| manifest.contains(w)));
    // Temporary copy with one added pool: the check must find it.
    let copy = tempfile::tempdir().unwrap();
    let src = copy.path().join("studio-core").join("src");
    fs::create_dir_all(&src).unwrap();
    let run = fs::read_to_string(crates.join("studio-core/src/run.rs")).unwrap();
    fs::write(src.join("run.rs"), &run).unwrap();
    assert_eq!(thread_pool_files(copy.path()), Vec::<PathBuf>::new());
    fs::write(src.join("run.rs"), format!("use rayon::prelude::*;\n{run}")).unwrap();
    assert_eq!(thread_pool_files(copy.path()), [src.join("run.rs")]);
}

/// C11: real `lohuwika` (LoHuWiKa#008): a run with 2 finishes and gives the
/// same bytes as a run with `auto`.
#[test]
#[ignore = "needs the lohuwika program in LOHUWIKA_BIN"]
fn needs_engine_threads() {
    let engine = std::env::var_os("LOHUWIKA_BIN").expect("LOHUWIKA_BIN");
    let f = Folder::new();
    let case = f.dir.path().join("cases").join("rc.cir");
    fs::copy(EXAMPLE, &case).unwrap();
    let mut runner = CliRunner::with_lookup(Some(PathBuf::from(&engine)), None, None);
    let mut results = Vec::new();
    for threads in [count(2), Threads::Auto] {
        runner.set_threads(threads);
        let result = runner.start(f.request(&case)).unwrap().result;
        assert_eq!(
            wait_end(&mut runner, Duration::from_secs(60)),
            RunEvent::Finished {
                result: result.clone()
            },
            "{threads}: {}",
            runner.stderr()
        );
        results.push(fs::read(&result).unwrap());
    }
    assert!(results[0].len() > 100, "result has data");
    assert!(
        results[0] == results[1],
        "result with 2 threads differs from auto"
    );
}
