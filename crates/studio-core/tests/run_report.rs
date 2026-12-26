// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! studio#014: check reports of `lohuwika run --report json` (LoHuWiKa#055).
//! `tests/data/reports/*.json` are real reports of LoHuWiKa `dev` (2026-12-14)
//! for the netlists next to them.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use studio_core::{
    CliRunner, RunEvent, RunRequest, Runner, Verdict, measure_times, parse_report, read_report,
    report_path, spice_number,
};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-engine");

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/reports")
        .join(name)
}

fn text(name: &str) -> String {
    fs::read_to_string(data(name)).unwrap()
}

// ---- reading the report -------------------------------------------------

/// C1, C8: passing report, all rows, `1/1 checks passed`.
#[test]
fn pass_report_all_rows() {
    let report = read_report(&data("pass.json")).unwrap();
    assert_eq!(report.report_version, "1.0");
    assert_eq!(report.netlist, "pass.cir");
    assert_eq!(report.status, "ok");
    let names: Vec<&str> = report
        .measurements
        .iter()
        .map(|m| m.name.as_str())
        .collect();
    assert_eq!(names, ["vmax", "vmid", "rise"]);
    let vmax = &report.measurements[0];
    assert_eq!(vmax.value, Some(4.999_382_996_903_921));
    assert_eq!(vmax.unit, "V");
    assert_eq!((vmax.min, vmax.max), (Some(4.9), Some(5.1)));
    assert_eq!(vmax.verdict, Verdict::Pass);
    let rise = &report.measurements[2];
    assert_eq!(rise.unit, "s");
    assert_eq!((rise.min, rise.max), (None, None));
    assert_eq!(rise.verdict, Verdict::Unchecked);
    assert_eq!((report.passed(), report.checked()), (1, 1));
    assert_eq!(report.summary(), "1/1 checks passed");
    assert!(report.errors.is_empty());
}

/// C2: failing report, `0/1 checks passed`, E1001 listed.
#[test]
fn fail_report_counts_and_error() {
    let report = read_report(&data("fail.json")).unwrap();
    assert_eq!(report.status, "failed");
    assert_eq!(report.measurements[0].verdict, Verdict::Fail);
    assert_eq!(report.measurements[0].min, Some(5.5));
    assert_eq!(report.measurements[0].max, None);
    assert_eq!(report.summary(), "0/1 checks passed");
    assert_eq!(
        report.errors,
        [("E1001".to_string(), "1 of 1 checks failed".to_string())]
    );
}

#[test]
fn error_report_has_no_measurements() {
    let report = read_report(&data("error.json")).unwrap();
    assert_eq!(report.status, "error");
    assert!(report.measurements.is_empty());
    assert_eq!(report.summary(), "0/0 checks passed");
    assert_eq!(report.errors[0].0, "E1012");
}

#[test]
fn verdict_texts() {
    assert_eq!(Verdict::Pass.as_str(), "PASS");
    assert_eq!(Verdict::Fail.as_str(), "FAIL");
    assert_eq!(Verdict::Unchecked.as_str(), "-");
}

/// C6: missing report: STU120 with the reason of the OS.
#[test]
fn missing_report_is_stu120() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("gone.json");
    let reason = fs::read(&path).unwrap_err().to_string();
    let error = read_report(&path).unwrap_err();
    assert_eq!(error.code(), "STU120");
    assert_eq!(
        error.to_string(),
        format!("check report {} cannot be read: {reason}", path.display())
    );
}

fn stu120(text: &str) -> String {
    let error = parse_report(text, Path::new("r.json")).unwrap_err();
    assert_eq!(error.code(), "STU120", "{error}");
    error.to_string()
}

#[test]
fn bad_reports_are_stu120() {
    assert!(
        stu120("{").starts_with("check report r.json cannot be read: invalid JSON: "),
        "{}",
        stu120("{")
    );
    assert_eq!(
        stu120("{}"),
        "check report r.json cannot be read: field 'report_version' missing or wrong type"
    );
    let no_list = text("pass.json").replace("\"measurements\"", "\"other\"");
    assert_eq!(
        stu120(&no_list),
        "check report r.json cannot be read: field 'measurements' missing or wrong type"
    );
    let bad_result = text("pass.json").replace("\"PASS\"", "\"MAYBE\"");
    assert_eq!(
        stu120(&bad_result),
        "check report r.json cannot be read: unknown result 'MAYBE'"
    );
    let bad_value = text("pass.json").replace("\"max\": 5.1", "\"max\": \"5.1\"");
    assert_eq!(
        stu120(&bad_value),
        "check report r.json cannot be read: field 'max' missing or wrong type"
    );
}

/// C7: another MAJOR: STU121, also when the other fields differ.
#[test]
fn version_2_is_stu121() {
    let error = parse_report(r#"{"report_version": "2.0"}"#, Path::new("r.json")).unwrap_err();
    assert_eq!(error.code(), "STU121");
    assert_eq!(error.to_string(), "check report version 2.0 not supported");
    let error = parse_report(
        &text("pass.json").replace("\"1.0\"", "\"10.0\""),
        Path::new("r.json"),
    )
    .unwrap_err();
    assert_eq!(error.to_string(), "check report version 10.0 not supported");
}

#[test]
fn minor_version_read() {
    let report = parse_report(
        &text("pass.json").replace("\"1.0\"", "\"1.3\""),
        Path::new("r.json"),
    )
    .unwrap();
    assert_eq!(report.summary(), "1/1 checks passed");
}

#[test]
fn report_next_to_result() {
    assert_eq!(
        report_path(Path::new("p/results/rc-20261214T120000Z.csv")),
        Path::new("p/results/rc-20261214T120000Z.json")
    );
}

// ---- times of measurements (R3) ------------------------------------------

/// C3 (core): `find ... at=` has its time; C9: `max` and `trig/targ` none.
#[test]
fn times_of_real_netlist() {
    assert_eq!(
        measure_times(&text("pass.cir")),
        [("vmid".to_string(), 3e-3)]
    );
}

#[test]
fn times_forms() {
    let netlist = "title .meas tran first find v(a) at=1\n\
                   .MEASURE TRAN Up FIND v(a) AT = 2u\n\
                   * .meas tran gone find v(a) at=3m\n\
                   .meas tran split find v(a)\n\
                   + at=4ms ; comment\n\
                   .meas tran par find v(a) at={t1}\n\
                   .meas tran hi max v(a) from=1m to=2m\n\
                   .meas tran tt trig v(a) val=1 rise=1 targ v(a) val=2 rise=1\n";
    assert_eq!(
        measure_times(netlist),
        [("up".to_string(), 2e-6), ("split".to_string(), 4e-3)]
    );
}

/// 037 C1: more than one space or a tab around `=` (bug found by 034 F21).
#[test]
fn times_at_with_wide_spaces() {
    for netlist in [
        "t\n.meas tran x find v(a) at  =  3m\n",
        "t\n.meas tran x find v(a) at\t=\t3m\n",
        "t\n.meas tran x find v(a) at \t= \t 3m\n",
    ] {
        assert_eq!(
            measure_times(netlist),
            [("x".to_string(), 3e-3)],
            "{netlist:?}"
        );
    }
}

/// 037 C2: the old forms are unchanged.
#[test]
fn times_at_narrow_forms_unchanged() {
    for netlist in [
        "t\n.meas tran x find v(a) at=3m\n",
        "t\n.meas tran x find v(a) at = 3m\n",
        "t\n.meas tran x find v(a) at =3m\n",
        "t\n.meas tran x find v(a) at= 3m\n",
    ] {
        assert_eq!(
            measure_times(netlist),
            [("x".to_string(), 3e-3)],
            "{netlist:?}"
        );
    }
}

/// 037 C3: `at =` without a value, with wide spaces too, gives no time.
#[test]
fn times_at_without_value() {
    for netlist in [
        "t\n.meas tran x find v(a) at =\n",
        "t\n.meas tran x find v(a) at  =  \n",
        "t\n.meas tran x find v(a) at\t=\t\n",
        "t\n.meas tran x max v(a) at  =  3m\n",
    ] {
        assert_eq!(measure_times(netlist), [], "{netlist:?}");
    }
}

#[test]
fn spice_numbers() {
    for (text, value) in [
        ("3m", 3e-3),
        ("10ms", 10e-3),
        ("1e-3", 1e-3),
        ("2.5u", 2.5e-6),
        ("1meg", 1e6),
        ("-2k", -2e3),
        (".5", 0.5),
        ("4", 4.0),
        ("1.5e-3n", 1.5e-12),
        ("7S", 7.0),
    ] {
        assert_eq!(spice_number(text), Some(value), "{text}");
    }
    for text in ["", "m", "abc", "1k2", "{t1}", "1mil", "1e999", "1-2"] {
        assert_eq!(spice_number(text), None, "{text}");
    }
}

// ---- runner: --report and exit code 3 (R1, R4) ----------------------------

struct Run {
    _dir: tempfile::TempDir,
    runner: CliRunner,
    result: PathBuf,
}

/// Runs a fake-engine case `command`; waits for the end (10 s at most).
fn run(command: &str) -> (Run, RunEvent) {
    let dir = tempfile::tempdir().unwrap();
    let case = dir.path().join("rc.cir");
    fs::write(&case, format!("{command}\n")).unwrap();
    let mut runner = CliRunner::with_lookup(Some(PathBuf::from(FAKE)), None, None);
    let result = runner
        .start(RunRequest {
            case,
            results_dir: dir.path().to_path_buf(),
        })
        .unwrap()
        .result;
    let start = Instant::now();
    let event = loop {
        let event = runner.poll();
        if event != RunEvent::Running {
            break event;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "run hangs");
        std::thread::sleep(Duration::from_millis(10));
    };
    (
        Run {
            _dir: dir,
            runner,
            result,
        },
        event,
    )
}

/// R1, C8: report written next to the result and named by the runner.
#[test]
fn runner_asks_for_report() {
    let source = data("pass.json");
    let (run, event) = run(&format!("report 0 {}", source.display()));
    assert_eq!(
        event,
        RunEvent::Finished {
            result: run.result.clone()
        }
    );
    let report = report_path(&run.result);
    assert_eq!(run.runner.report(), Some(report.clone()));
    assert_eq!(fs::read(&report).unwrap(), fs::read(&source).unwrap());
    assert_eq!(read_report(&report).unwrap().summary(), "1/1 checks passed");
}

/// C4: exit 3 is `Finished`, result and report kept.
#[test]
fn exit_3_is_finished() {
    let (run, event) = run(&format!("report 3 {}", data("fail.json").display()));
    assert_eq!(
        event,
        RunEvent::Finished {
            result: run.result.clone()
        }
    );
    assert!(run.result.is_file());
    let report = read_report(&run.runner.report().unwrap()).unwrap();
    assert_eq!(report.summary(), "0/1 checks passed");
}

/// C5: exit 1 stays `Failed` (studio#004); result and report removed.
#[test]
fn exit_1_is_failed() {
    let (run, event) = run("fail 1 boom");
    let RunEvent::Failed { error } = event else {
        panic!("expected Failed, got {event:?}");
    };
    assert_eq!(error.to_string(), "simulation failed: boom");
    assert_eq!(run.runner.report(), None);
    assert!(!run.result.exists());
    assert!(!report_path(&run.result).exists());
}

/// Only code 3 changed: exit 2 and 4 stay `Failed`.
#[test]
fn other_codes_are_failed() {
    for code in [2, 4] {
        let (run, event) = run(&format!("report {code} {}", data("fail.json").display()));
        assert!(
            matches!(event, RunEvent::Failed { .. }),
            "{code}: {event:?}"
        );
        assert_eq!(run.runner.report(), None);
        assert!(!report_path(&run.result).exists(), "{code}");
    }
}

/// C6 with the real process: exit 0 without report gives a path that cannot
/// be read (STU120), the result stays.
#[test]
fn finished_without_report_is_stu120() {
    let (run, event) = run("ok");
    assert!(matches!(event, RunEvent::Finished { .. }));
    let report = run.runner.report().unwrap();
    assert!(run.result.is_file());
    assert_eq!(read_report(&report).unwrap_err().code(), "STU120");
}

/// Real `lohuwika` (LoHuWiKa#055): report of a failing check, exit 3 = Finished.
#[test]
#[ignore = "needs the lohuwika program in LOHUWIKA_BIN"]
fn needs_engine_report() {
    let engine = std::env::var_os("LOHUWIKA_BIN").expect("LOHUWIKA_BIN");
    let dir = tempfile::tempdir().unwrap();
    let case = dir.path().join("fail.cir");
    fs::copy(data("fail.cir"), &case).unwrap();
    let mut runner = CliRunner::with_lookup(Some(PathBuf::from(engine)), None, None);
    let result = runner
        .start(RunRequest {
            case: case.clone(),
            results_dir: dir.path().to_path_buf(),
        })
        .unwrap()
        .result;
    let start = Instant::now();
    while runner.poll() == RunEvent::Running {
        assert!(start.elapsed() < Duration::from_secs(60), "run hangs");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(runner.poll(), RunEvent::Finished { result });
    let report = read_report(&runner.report().unwrap()).unwrap();
    assert_eq!(report.summary(), "0/1 checks passed");
    assert_eq!(report.netlist, case.display().to_string());
    assert_eq!(
        measure_times(&fs::read_to_string(&case).unwrap())[0].0,
        "vmid"
    );
}

// ---- report 1.1: time per measurement (studio#031) -----------------------
// `ramp.json`: real report 1.1 of LoHuWiKa `dev` (2026-12-15, LoHuWiKa#142)
// for `ramp.cir`; `ramp.csv` its CSV.

/// C1, C2 (core): `time` of trig/targ (targ crossing), max, min, find;
/// `null` for avg and an undefined value.
#[test]
fn report_1_1_times() {
    let report = read_report(&data("ramp.json")).unwrap();
    assert_eq!(report.report_version, "1.1");
    assert!(report.has_times());
    let times: Vec<(&str, Option<f64>)> = report
        .measurements
        .iter()
        .map(|m| (m.name.as_str(), m.time))
        .collect();
    assert_eq!(
        times,
        [
            ("rise", Some(0.0015)),
            ("vmax", Some(0.002)),
            ("vlow", Some(0.0012)),
            ("vavg", None),
            ("vmid", Some(0.003)),
            ("never", None),
        ]
    );
    assert_eq!(report.measurements[5].value, None);
    assert_eq!(report.summary(), "1/1 checks passed");
}

/// C4 (core): report 1.0 has no times; a `time` there is ignored.
#[test]
fn report_1_0_has_no_times() {
    let report = read_report(&data("pass.json")).unwrap();
    assert!(!report.has_times());
    assert!(report.measurements.iter().all(|m| m.time.is_none()));
    let with_time = text("pass.json").replace("\"name\"", "\"time\": 0.001,\n      \"name\"");
    let report = parse_report(&with_time, Path::new("r.json")).unwrap();
    assert!(!report.has_times());
    assert!(report.measurements.iter().all(|m| m.time.is_none()));
}

/// Later MINOR keeps `time`; no or bad MINOR: 1.0 rules.
#[test]
fn minor_with_times() {
    for (version, times) in [
        ("1.1", true),
        ("1.2", true),
        ("1.10", true),
        ("1.0", false),
        ("1", false),
        ("1.x", false),
    ] {
        let report = parse_report(
            &text("ramp.json").replace("\"1.1\"", &format!("\"{version}\"")),
            Path::new("r.json"),
        )
        .unwrap();
        assert_eq!(report.has_times(), times, "{version}");
        assert_eq!(report.measurements[0].time.is_some(), times, "{version}");
    }
}

/// Negative: `time` not a number or `null`: STU120, nothing read.
#[test]
fn report_1_1_bad_time_is_stu120() {
    for bad in ["\"1.5m\"", "true", "[0.0015]"] {
        let text = text("ramp.json").replace("\"time\": 0.0015", &format!("\"time\": {bad}"));
        assert_eq!(
            stu120(&text),
            "check report r.json cannot be read: field 'time' missing or wrong type",
            "{bad}"
        );
    }
}

/// C5 (core): version 2.0 with times: STU121.
#[test]
fn report_2_0_with_times_is_stu121() {
    let error = parse_report(
        &text("ramp.json").replace("\"1.1\"", "\"2.0\""),
        Path::new("r.json"),
    )
    .unwrap_err();
    assert_eq!(error.code(), "STU121");
    assert_eq!(error.to_string(), "check report version 2.0 not supported");
}

/// C6: real `lohuwika run --report json` of today's `dev` writes 1.1 or a
/// later 1.x with times; Studio reads it.
#[test]
#[ignore = "needs the lohuwika program in LOHUWIKA_BIN"]
fn needs_engine_report_1_1() {
    let engine = std::env::var_os("LOHUWIKA_BIN").expect("LOHUWIKA_BIN");
    let dir = tempfile::tempdir().unwrap();
    let case = dir.path().join("ramp.cir");
    fs::copy(data("ramp.cir"), &case).unwrap();
    let mut runner = CliRunner::with_lookup(Some(PathBuf::from(engine)), None, None);
    let result = runner
        .start(RunRequest {
            case,
            results_dir: dir.path().to_path_buf(),
        })
        .unwrap()
        .result;
    let start = Instant::now();
    while runner.poll() == RunEvent::Running {
        assert!(start.elapsed() < Duration::from_secs(60), "run hangs");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(runner.poll(), RunEvent::Finished { result });
    let report = read_report(&runner.report().unwrap()).unwrap();
    // TC-033-1: was `== "1.1"`. LoHuWiKa writes 1.4 since LoHuWiKa#177
    // (TC-177-1); a new MINOR only adds fields (LoHuWiKa `docs/api/report.md`).
    // Times exist from 1.1 on, so: MAJOR 1, MINOR at least 1.
    let (major, minor) = report.report_version.split_once('.').unwrap();
    assert_eq!(major, "1", "{}", report.report_version);
    assert!(
        minor.parse::<u32>().unwrap() >= 1,
        "{}",
        report.report_version
    );
    assert!(report.has_times());
    let stored = read_report(&data("ramp.json")).unwrap();
    for (got, want) in report.measurements.iter().zip(&stored.measurements) {
        assert_eq!((&got.name, got.time), (&want.name, want.time));
    }
    assert_eq!(report.measurements.len(), stored.measurements.len());
}
