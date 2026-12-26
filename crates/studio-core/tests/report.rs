// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! studio#021: report view. Process handling with the test helper
//! `fake-engine` (`report` command); the real `lohuwika report` (LoHuWiKa#096,
//! `LOHUWIKA_BIN`) in the ignored test.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use studio_core::{
    CliReportEngine, Error, ExportState, ListState, ReportCheck, ReportEnd, ReportJob,
    ReportProblem, ReportSession, Selection, WatchState, glob, group_by_source, latest_reports,
    matches_search, parse_check_list, problem_of, read_selection, report_args, report_file,
    save_selection, sync_sources, version_of,
};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-engine");

const LIST: &str = "ripple\tresults/a-20261225T100000Z.json\nvmax\tresults/a-20261225T100000Z.json\nlayout.drc\tboard.json\n";

/// Expected report path with the separators of the OS, as Studio passes it to
/// `--pdf` and LoHuWiKa echoes it in `report: wrote <file>`.
/// TC-035-1: was `join("results/report.pdf")`; on Windows `display()` kept the
/// `/` (`C:\\...\\results/report.pdf`) and the exact line check failed.
fn pdf_path(project_dir: &Path) -> PathBuf {
    project_dir.join("results").join("report.pdf")
}

/// Studio-like project: `cases/a.cir`, one run report, project file `P.lohuwika.toml`.
struct Project {
    dir: tempfile::TempDir,
}

impl Project {
    fn new(keys: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        for folder in ["cases", "results"] {
            fs::create_dir(dir.path().join(folder)).unwrap();
        }
        fs::write(dir.path().join("cases/a.cir"), "* a\n").unwrap();
        fs::write(dir.path().join("results/a-20261225T100000Z.json"), "{}").unwrap();
        let project = Self { dir };
        if !keys.is_empty() {
            fs::write(project.file(), keys).unwrap();
        }
        project
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn file(&self) -> PathBuf {
        self.path().join("P.lohuwika.toml")
    }

    fn text(&self) -> String {
        fs::read_to_string(self.file()).unwrap()
    }

    fn session(&self) -> ReportSession {
        let engine = CliReportEngine::with_lookup(Some(PathBuf::from(FAKE)), None, None);
        let mut session = ReportSession::new(Box::new(engine));
        session.load(Some((self.path(), "P")));
        session
    }
}

fn keys(extra: &str) -> String {
    format!("netlist = \"cases/a.cir\"\nfake_list = {LIST:?}\n{extra}")
}

/// Polls `session` until `done` holds; 10 s at most.
fn wait(session: &mut ReportSession, done: impl Fn(&ReportSession) -> bool) {
    let start = Instant::now();
    loop {
        session.poll();
        if done(session) {
            return;
        }
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "timeout: list {:?}, export {:?}, watch {:?}",
            session.list_state(),
            session.export_state(),
            session.watch_state()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn listed(project: &Project) -> ReportSession {
    let mut session = project.session();
    session.refresh();
    wait(&mut session, |s| s.list_state() != &ListState::Reading);
    session
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

// R1

#[test]
fn checklist_equals_list_checks_grouped_by_source() {
    let project = Project::new(&keys(""));
    let session = listed(&project);
    assert_eq!(session.list_state(), &ListState::Ready);
    assert_eq!(session.checks(), parse_check_list(LIST).as_slice());
    assert_eq!(
        group_by_source(session.checks()),
        vec![
            ("board.json".to_string(), names(&["layout.drc"])),
            (
                "results/a-20261225T100000Z.json".to_string(),
                names(&["ripple", "vmax"])
            ),
        ]
    );
    assert_eq!(session.selected_count(), 3);
    assert!(session.can_export());
}

#[test]
fn list_checks_error_gives_message_and_empty_list() {
    let project = Project::new(&keys(
        "fake_fail = \"error E1304: invalid project file P.lohuwika.toml:3: unknown key 'x' in [report]\"\n",
    ));
    let session = listed(&project);
    assert_eq!(
        session.list_state(),
        &ListState::Failed(Error::ReportFailed {
            line:
                "error E1304: invalid project file P.lohuwika.toml:3: unknown key 'x' in [report]"
                    .to_string()
        })
    );
    let ListState::Failed(error) = session.list_state() else {
        unreachable!()
    };
    assert_eq!(error.code(), "STU211");
    assert_eq!(
        error.to_string(),
        "lohuwika report failed: error E1304: invalid project file P.lohuwika.toml:3: unknown key 'x' in [report]"
    );
    assert!(session.checks().is_empty());
    assert!(!session.can_export());
}

#[test]
fn list_arguments() {
    let args = report_args(
        ReportJob::List,
        Path::new("p.lohuwika.toml"),
        Path::new("r.pdf"),
    );
    assert_eq!(args, ["report", "p.lohuwika.toml", "--list-checks"]);
    let args = report_args(ReportJob::Export, Path::new("p"), Path::new("r.pdf"));
    assert_eq!(args, ["report", "p", "--pdf", "r.pdf"]);
    let args = report_args(ReportJob::Watch, Path::new("p"), Path::new("r.pdf"));
    assert_eq!(args, ["report", "p", "--pdf", "r.pdf", "--watch"]);
}

#[test]
fn search_ignores_case_and_empty_search_shows_all() {
    assert!(matches_search("Vout_max", "vout"));
    assert!(matches_search("vmax", "  "));
    assert!(!matches_search("ripple", "vout"));
}

#[test]
fn list_lines_without_tab_or_empty() {
    assert_eq!(
        parse_check_list("a\n\nb\tx.json\n"),
        vec![
            ReportCheck {
                name: "a".into(),
                source: String::new()
            },
            ReportCheck {
                name: "b".into(),
                source: "x.json".into()
            },
        ]
    );
    assert!(parse_check_list("\n \n").is_empty());
}

// R2

#[test]
fn deselect_two_writes_exclude_and_keeps_other_keys() {
    let project = Project::new(&keys("# my comment\n\n[report]\ntitle = \"Buck\"\n"));
    let mut session = listed(&project);
    session.set_selected(&names(&["ripple", "layout.drc"]), false);
    assert_eq!(session.file_error(), None);
    let text = project.text();
    assert!(text.contains("# my comment"), "{text}");
    assert!(text.contains("title = \"Buck\""), "{text}");
    assert!(text.contains("netlist = \"cases/a.cir\""), "{text}");
    assert_eq!(
        read_selection(&project.file()).unwrap(),
        Selection {
            checks: None,
            exclude: names(&["layout.drc", "ripple"]),
        }
    );
    assert!(!session.is_selected("ripple"));
    assert!(session.is_selected("vmax"));
    assert_eq!(session.selected_count(), 1);
}

#[test]
fn select_all_again_removes_exclude_only() {
    let project = Project::new(&keys("[report]\ntitle = \"Buck\"\n"));
    let mut session = listed(&project);
    session.set_selected(&names(&["ripple", "vmax"]), false);
    let before = project.text();
    assert!(before.contains("exclude"), "{before}");
    let all: Vec<String> = session.checks().iter().map(|c| c.name.clone()).collect();
    session.set_selected(&all, true);
    let after = project.text();
    assert!(!after.contains("exclude"), "{after}");
    assert_eq!(
        after,
        before.replace("exclude = [\"ripple\", \"vmax\"]\n", "")
    );
    assert!(after.contains("title = \"Buck\""));
    assert!(after.contains("sources = [\"results/a-20261225T100000Z.json\"]"));
    assert_eq!(session.selected_count(), 3);
}

#[test]
fn invalid_project_file_is_stu212_and_unchanged() {
    let project = Project::new(&keys(""));
    let mut session = listed(&project);
    let bad = "fake_list = \"vmax\"\n[report]\nexclude = [1]\n";
    fs::write(project.file(), bad).unwrap();
    session.set_selected(&names(&["vmax"]), false);
    let error = session.file_error().unwrap();
    assert_eq!(error.code(), "STU212");
    assert_eq!(
        error.to_string(),
        format!(
            "cannot read the report selection in {}: [report] exclude must be a list of strings",
            project.file().display()
        )
    );
    assert_eq!(project.text(), bad);
}

#[test]
fn selection_keeps_patterns_and_adds_names() {
    let all = names(&["vout_max", "vout_min", "ripple", "layout.drc"]);
    let old = Selection {
        checks: Some(names(&["vout_*", "ripple"])),
        exclude: names(&["layout.*"]),
    };
    // Deselect ripple (literal: leaves `checks`), select layout.drc (pattern
    // `layout.*` goes, name added to `checks`).
    let chosen: BTreeSet<String> = ["vout_max", "vout_min", "layout.drc"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    let next = old.choose(&all, &chosen);
    assert_eq!(
        next,
        Selection {
            checks: Some(names(&["vout_*", "layout.drc"])),
            exclude: Vec::new(),
        }
    );
    for name in &all {
        assert_eq!(next.selects(name), chosen.contains(name), "{name}");
    }
}

#[test]
fn selection_never_selects_a_deselected_check() {
    let all = names(&["vout_max", "vout_min"]);
    let old = Selection {
        checks: Some(names(&["vout_*"])),
        exclude: Vec::new(),
    };
    let chosen: BTreeSet<String> = std::iter::once("vout_min".to_string()).collect();
    let next = old.choose(&all, &chosen);
    assert!(!next.selects("vout_max"));
    assert!(next.selects("vout_min"));
    assert_eq!(next.exclude, names(&["vout_max"]));
}

#[test]
fn glob_as_lohuwika() {
    assert!(glob("vout_*", "vout_pp"));
    assert!(glob(
        "layout.kelvin.*",
        "layout.kelvin.kelvin_asymmetric.R5"
    ));
    assert!(glob("v?", "va"));
    assert!(glob("*", ""));
    assert!(glob("a*b*c", "aXbYbc"));
    assert!(!glob("vout_*", "vin"));
    assert!(!glob("v?", "v"));
    assert!(!glob("layout.kelvin.*", "layout.kelvin"));
    assert!(!glob("abc", "abcd"));
    assert!(!glob("Vmax", "vmax"));
}

#[test]
fn save_empty_selection_removes_report_table() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("p.lohuwika.toml");
    fs::write(
        &file,
        "netlist = \"a.cir\"\n\n[report]\nexclude = [\"x\"]\n",
    )
    .unwrap();
    assert!(save_selection(&file, &Selection::default()).unwrap());
    assert_eq!(fs::read_to_string(&file).unwrap(), "netlist = \"a.cir\"\n");
    // No change: not written again.
    assert!(!save_selection(&file, &Selection::default()).unwrap());
}

#[test]
fn report_file_is_the_only_project_file_else_a_new_name() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        report_file(dir.path(), "Buck").unwrap(),
        dir.path().join("Buck.lohuwika.toml")
    );
    fs::write(dir.path().join("board.lohuwika.toml"), "").unwrap();
    assert_eq!(
        report_file(dir.path(), "Buck").unwrap(),
        dir.path().join("board.lohuwika.toml")
    );
    fs::write(dir.path().join("other.lohuwika.toml"), "").unwrap();
    assert_eq!(
        report_file(dir.path(), "Buck").unwrap_err().code(),
        "STU190"
    );
}

// Sources of the Studio results

#[test]
fn newest_report_of_every_case_goes_into_sources() {
    let project = Project::new("[report]\nsources = [\"../board.json\", \"results/old.json\"]\n");
    fs::write(project.path().join("cases/b.cir"), "* b\n").unwrap();
    fs::write(project.path().join("cases/c.cir"), "* c\n").unwrap();
    for name in [
        "a-20261225T090000Z.json",
        "a-20261225T100000Z-2.json",
        "a-20261225T100000Z-10.json",
        "a-20261225T110000Z.csv",
        "b-20261224T235959Z.json",
        "test-x-20261226T000000Z.json",
    ] {
        fs::write(project.path().join("results").join(name), "{}").unwrap();
    }
    let results = project.path().join("results");
    assert_eq!(
        latest_reports(project.path()),
        vec![
            results.join("a-20261225T100000Z-10.json"),
            results.join("b-20261224T235959Z.json"),
        ]
    );
    assert!(sync_sources(&project.file(), project.path()).unwrap());
    assert!(
        project.text().contains(
            "sources = [\"../board.json\", \"results/a-20261225T100000Z-10.json\", \"results/b-20261224T235959Z.json\"]"
        ),
        "{}",
        project.text()
    );
    // Same state: not written again.
    assert!(!sync_sources(&project.file(), project.path()).unwrap());
}

#[test]
fn no_results_no_project_file_is_made() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("cases")).unwrap();
    fs::write(dir.path().join("cases/a.cir"), "* a\n").unwrap();
    let file = dir.path().join("P.lohuwika.toml");
    assert!(!sync_sources(&file, dir.path()).unwrap());
    assert!(!file.exists());
}

// R3 and edge cases

#[test]
fn export_writes_pdf_and_status_shows_path() {
    let project = Project::new(&keys(""));
    let mut session = listed(&project);
    session.export();
    assert_eq!(session.export_state(), &ExportState::Running);
    wait(&mut session, |s| s.export_state() != &ExportState::Running);
    let pdf = pdf_path(project.path());
    assert_eq!(session.pdf(), Some(pdf.clone()));
    assert!(fs::read_to_string(&pdf).unwrap().starts_with("%PDF-1.7"));
    assert_eq!(
        session.export_state(),
        &ExportState::Done {
            line: format!("report: wrote {} (3 checks, 0 FAIL)", pdf.display())
        }
    );
}

#[test]
fn no_results_disables_export() {
    let dir = tempfile::tempdir().unwrap();
    for folder in ["cases", "results"] {
        fs::create_dir(dir.path().join(folder)).unwrap();
    }
    let engine = CliReportEngine::with_lookup(Some(PathBuf::from(FAKE)), None, None);
    let mut session = ReportSession::new(Box::new(engine));
    session.load(Some((dir.path(), "P")));
    session.refresh();
    wait(&mut session, |s| s.list_state() != &ListState::Reading);
    assert_eq!(session.list_state(), &ListState::NoResults);
    assert_eq!(studio_core::RUN_FIRST, "Run the project first");
    assert!(!session.can_export());
    session.export();
    assert_eq!(session.export_state(), &ExportState::Idle);
    assert!(!dir.path().join("results/report.pdf").exists());
    assert!(!dir.path().join("P.lohuwika.toml").exists());
}

#[test]
fn nothing_selected_disables_export() {
    let project = Project::new(&keys(""));
    let mut session = listed(&project);
    let all: Vec<String> = session.checks().iter().map(|c| c.name.clone()).collect();
    session.set_selected(&all, false);
    assert_eq!(session.selected_count(), 0);
    assert!(!session.can_export());
    session.export();
    assert_eq!(session.export_state(), &ExportState::Idle);
}

#[test]
fn old_lohuwika_is_stu210() {
    let project = Project::new(&keys("fake_old = true\n"));
    let session = listed(&project);
    let ListState::Failed(error) = session.list_state() else {
        panic!("{:?}", session.list_state());
    };
    assert_eq!(error.code(), "STU210");
    assert_eq!(
        error.to_string(),
        "lohuwika 0.0.9-fake has no report command; need LoHuWiKa with ticket 096"
    );
}

#[test]
fn problem_mapping() {
    let end = |code: i32, stderr: &str| ReportEnd {
        exit_code: Some(code),
        stdout: String::new(),
        stderr: stderr.to_string(),
        stopped: false,
    };
    let old = end(
        2,
        "lohuwika: error: unknown command 'report'\nRun 'lohuwika --help' for usage.\n",
    );
    assert_eq!(
        problem_of(&old, || None),
        ReportProblem::Error(Error::ReportCommandMissing {
            version: "(unknown version)".into()
        })
    );
    assert_eq!(
        problem_of(
            &end(
                1,
                "error E1302: no check results found; run the project first\n"
            ),
            || None
        ),
        ReportProblem::NoResults
    );
    // Another usage error is no "too old".
    let usage = end(
        2,
        "lohuwika: error: unknown option '--x'\nRun 'lohuwika --help' for usage.\n",
    );
    assert_eq!(
        problem_of(&usage, || Some("1.0".into())),
        ReportProblem::Error(Error::ReportFailed {
            line: "lohuwika: error: unknown option '--x'".into()
        })
    );
    assert_eq!(
        problem_of(&end(1, ""), || None),
        ReportProblem::Error(Error::ReportFailed {
            line: "exit code 1".into()
        })
    );
    assert_eq!(version_of("LoHuWiKa 0.1.0-dev\n"), Some("0.1.0-dev".into()));
    assert_eq!(version_of(""), None);
}

// R4

#[test]
fn watch_shows_new_regeneration_line() {
    let project = Project::new(&keys(""));
    let mut session = listed(&project);
    session.set_watch(true);
    let pdf = pdf_path(project.path());
    let wrote = format!("report: wrote {} (3 checks, 0 FAIL)", pdf.display());
    wait(&mut session, |s| {
        s.watch_state()
            == &WatchState::On {
                last: Some(wrote.clone()),
            }
    });
    assert!(!session.can_export(), "no export while watching");
    // A new run of case a: Studio puts its report into `sources`.
    fs::write(project.path().join("results/a-20261225T120000Z.json"), "{}").unwrap();
    session.after_run();
    let again = format!("report: regenerated {} (3 checks, 0 FAIL)", pdf.display());
    wait(&mut session, |s| {
        s.watch_state()
            == &WatchState::On {
                last: Some(again.clone()),
            }
    });
    assert!(project.text().contains("results/a-20261225T120000Z.json"));
    session.set_watch(false);
}

#[test]
fn watch_off_ends_the_process_within_2_s() {
    let tick = tempfile::tempdir().unwrap();
    let tick_file = tick.path().join("tick");
    let project = Project::new(&keys(&format!(
        "fake_tick = {:?}\n",
        tick_file.display().to_string()
    )));
    let mut session = listed(&project);
    session.set_watch(true);
    let start = Instant::now();
    while !tick_file.exists() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "watch did not start"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let off = Instant::now();
    session.set_watch(false);
    assert!(off.elapsed() < Duration::from_secs(2));
    assert_eq!(session.watch_state(), &WatchState::Off);
    // No orphan: the tick file stops growing.
    let size = fs::metadata(&tick_file).unwrap().len();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(fs::metadata(&tick_file).unwrap().len(), size);
}

#[test]
fn watch_that_ends_by_itself_shows_why() {
    let project = Project::new(&keys(""));
    let mut session = listed(&project);
    // The results are gone before the first report.
    fs::write(project.file(), "netlist = \"cases/a.cir\"\n").unwrap();
    session.set_watch(true);
    wait(&mut session, |s| !s.is_watching());
    assert_eq!(session.watch_state(), &WatchState::NoResults);
}

#[test]
fn closing_the_project_ends_the_watch() {
    let tick = tempfile::tempdir().unwrap();
    let tick_file = tick.path().join("tick");
    let project = Project::new(&keys(&format!(
        "fake_tick = {:?}\n",
        tick_file.display().to_string()
    )));
    let mut session = listed(&project);
    session.set_watch(true);
    let start = Instant::now();
    while !tick_file.exists() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "watch did not start"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    session.load(None);
    assert_eq!(session.watch_state(), &WatchState::Off);
    let size = fs::metadata(&tick_file).unwrap().len();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(fs::metadata(&tick_file).unwrap().len(), size);
}

/// The real `lohuwika report` (LoHuWiKa#096): list, export, watch with a new run.
/// Needs `LOHUWIKA_BIN`.
#[test]
#[ignore = "needs LOHUWIKA_BIN with lohuwika report (LoHuWiKa#096)"]
fn needs_engine_report() {
    let bin = PathBuf::from(std::env::var_os("LOHUWIKA_BIN").expect("LOHUWIKA_BIN"));
    let dir = tempfile::tempdir().unwrap();
    for folder in ["cases", "results"] {
        fs::create_dir(dir.path().join(folder)).unwrap();
    }
    let case = dir.path().join("cases/rc.cir");
    let netlist = |limit: &str| {
        format!(
            "* rc\nV1 in 0 PULSE(0 1 0 1u 1u 1 2)\nR1 in out 1k\nC1 out 0 1u\n.tran 10u 5m\n.meas tran vmax MAX V(out)\n.check vmax min=0.9 max={limit}\n.meas tran vmin MIN V(out)\n.end\n"
        )
    };
    fs::write(&case, netlist("1.1")).unwrap();
    let run = |stamp: &str| {
        let result = dir.path().join(format!("results/rc-{stamp}.csv"));
        let status = std::process::Command::new(&bin)
            .arg("run")
            .arg("-o")
            .arg(&result)
            .args(["--report", "json"])
            .arg(result.with_extension("json"))
            .arg(&case)
            .status()
            .unwrap();
        assert!(matches!(status.code(), Some(0 | 3)), "{status}");
    };
    run("20261225T100000Z");
    let engine = CliReportEngine::with_lookup(Some(bin.clone()), None, None);
    let mut session = ReportSession::new(Box::new(engine));
    session.load(Some((dir.path(), "RC")));
    session.refresh();
    wait(&mut session, |s| s.list_state() != &ListState::Reading);
    assert_eq!(session.list_state(), &ListState::Ready);
    let listed: Vec<&str> = session.checks().iter().map(|c| c.name.as_str()).collect();
    assert_eq!(listed, ["vmax", "vmin"]);
    session.set_selected(&names(&["vmin"]), false);
    session.export();
    wait(&mut session, |s| s.export_state() != &ExportState::Running);
    let pdf = pdf_path(dir.path());
    assert_eq!(
        session.export_state(),
        &ExportState::Done {
            line: format!("report: wrote {} (1 checks, 0 FAIL)", pdf.display())
        }
    );
    assert!(fs::read(&pdf).unwrap().starts_with(b"%PDF-1.7"));
    session.set_watch(true);
    // Change a limit, run again: the new report has one FAIL.
    fs::write(&case, netlist("0.95")).unwrap();
    run("20261225T110000Z");
    session.after_run();
    let again = format!("report: regenerated {} (1 checks, 1 FAIL)", pdf.display());
    wait(&mut session, |s| {
        s.watch_state()
            == &WatchState::On {
                last: Some(again.clone()),
            }
    });
    let off = Instant::now();
    session.set_watch(false);
    assert!(off.elapsed() < Duration::from_secs(2));
}
