// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Version check in the window (studio#007, eval C7, C8): dialog, badge,
//! Details, Run disabled, "Check again". The fake prober answers in process.

use lohuwika_studio::{CHECK_AGAIN, COMPAT_HEADING, DETAILS};
use studio_core::{Compat, CompatCheck, CompatState, EmuInfo, EngineInfo, Probe, Prober, Version};

use super::*;

/// Engine answer the test can change; emu not found.
struct SwitchProber {
    api: Mutex<Option<Version>>,
    probes: AtomicUsize,
}

impl Prober for SwitchProber {
    fn probe_engine(&self) -> Probe<EngineInfo> {
        self.probes.fetch_add(1, Ordering::SeqCst);
        match *self.api.lock().unwrap() {
            Some(api) => Probe::Found(EngineInfo {
                version: format!("{}.{}.0", api.major, api.minor),
                api,
            }),
            None => Probe::NotFound,
        }
    }

    fn probe_emu(&self) -> Probe<EmuInfo> {
        Probe::NotFound
    }
}

const SENTENCE: &str = "LoHuWiKa engine 2.0 is not compatible with this LoHuWiKa Studio. \
                        Studio supports engine API 1.x.";

/// Project "Runs" with case `rc.cir` selected; supported API 1.0, engine
/// API `api`.
fn compat_harness(
    api: Version,
) -> (
    tempfile::TempDir,
    Harness<'static, App>,
    Arc<SwitchProber>,
    Arc<Mutex<Calls>>,
) {
    let parent = tempfile::tempdir().unwrap();
    let calls = Arc::new(Mutex::new(Calls::default()));
    let prober = Arc::new(SwitchProber {
        api: Mutex::new(Some(api)),
        probes: AtomicUsize::new(0),
    });
    let compat = Compat {
        engine_api: Version { major: 1, minor: 0 },
        ..Compat::CURRENT
    };
    let app = App::new(
        Box::new(FakeDialog {
            answer: Some(parent.path().to_path_buf()),
        }),
        None,
        None,
        Box::new(FakeRunner::new(calls.clone())),
    )
    .with_compat_check(CompatCheck::new(
        compat,
        Arc::clone(&prober) as Arc<dyn Prober>,
    ));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    (parent, harness, prober, calls)
}

fn close_dialog(harness: &mut Harness<'_, App>) {
    click(harness, "Close");
    assert!(harness.query_by_label(COMPAT_HEADING).is_none());
}

fn open_project_with_case(harness: &mut Harness<'_, App>, parent: &Path) {
    new_project(harness, "Runs");
    fs::write(parent.join("Runs").join("cases").join("rc.cir"), "* rc\n").unwrap();
    harness.run();
    harness.get_by_label("rc.cir").click();
    harness.run();
}

fn labels_starting(harness: &Harness<'_, App>, start: &str) -> usize {
    harness
        .query_all_by(|node| {
            // egui labels carry the text as value; the TextRun child repeats it.
            node.role() == Role::Label && node.value().is_some_and(|text| text.starts_with(start))
        })
        .count()
}

#[test]
fn incompat_dialog_text_badge_and_details() {
    let (_parent, mut harness, _prober, _calls) = compat_harness(Version { major: 2, minor: 0 });
    harness.get_by_label(COMPAT_HEADING);
    // Dialog line and status-bar badge.
    assert_eq!(labels_starting(&harness, SENTENCE), 2);
    // Exact text in dialog and badge.
    let full = harness.get_all_by_label(
        "LoHuWiKa engine 2.0 is not compatible with this LoHuWiKa Studio. Studio supports \
         engine API 1.x. Please install a matching LoHuWiKa or update LoHuWiKa Studio. (STU060)",
    );
    assert_eq!(full.count(), 2);
    assert!(
        harness
            .query_by_label("LoHuWiKa engine: found 2.0.0 (API 2.0), supported engine API 1.x")
            .is_none()
    );
    click(&mut harness, DETAILS);
    harness.get_by_label("LoHuWiKa engine: found 2.0.0 (API 2.0), supported engine API 1.x");
    harness.get_by_label("lohuwika-emu: found not found, supported protocol 0");
    close_dialog(&mut harness);
    // Badge stays after the dialog is closed.
    assert_eq!(labels_starting(&harness, SENTENCE), 1);
    assert_eq!(
        harness.state().engine_status().state,
        CompatState::Incompatible
    );
}

#[test]
fn incompat_dialog_disables_run_until_check_again() {
    let (parent, mut harness, prober, calls) = compat_harness(Version { major: 2, minor: 0 });
    close_dialog(&mut harness);
    open_project_with_case(&mut harness, parent.path());
    assert!(!enabled(&harness, "Run"), "Run while Incompatible");
    harness.get_by_role_and_label(Role::Button, "Run").click();
    harness.run();
    assert!(calls.lock().unwrap().starts.is_empty());
    *prober.api.lock().unwrap() = Some(Version { major: 1, minor: 2 });
    let before = prober.probes.load(Ordering::SeqCst);
    click(&mut harness, CHECK_AGAIN);
    assert_eq!(prober.probes.load(Ordering::SeqCst), before + 1);
    assert!(enabled(&harness, "Run"));
    assert_eq!(labels_starting(&harness, "LoHuWiKa engine 2.0"), 0);
    click(&mut harness, "Run");
    assert_eq!(calls.lock().unwrap().starts.len(), 1);
}

#[test]
fn incompat_dialog_after_check_before_run() {
    let (parent, mut harness, prober, calls) = compat_harness(Version { major: 1, minor: 0 });
    assert!(harness.query_by_label(COMPAT_HEADING).is_none());
    open_project_with_case(&mut harness, parent.path());
    assert!(enabled(&harness, "Run"));
    // Engine replaced after the start: the check before the run finds it.
    *prober.api.lock().unwrap() = Some(Version { major: 2, minor: 0 });
    click(&mut harness, "Run");
    assert!(calls.lock().unwrap().starts.is_empty());
    harness.get_by_label(COMPAT_HEADING);
    assert_eq!(labels_starting(&harness, SENTENCE), 2);
    close_dialog(&mut harness);
    assert!(!enabled(&harness, "Run"));
}

#[test]
fn incompat_dialog_not_shown_for_missing_programs() {
    let (_parent, mut harness, prober, _calls) = compat_harness(Version { major: 1, minor: 0 });
    *prober.api.lock().unwrap() = None;
    click(&mut harness, CHECK_AGAIN);
    assert!(harness.query_by_label(COMPAT_HEADING).is_none());
    harness.get_by_label("LoHuWiKa engine not found. Set its path in Settings. (STU062)");
    harness.get_by_label(
        "lohuwika-emu not found. Firmware simulation is not available; circuit simulation \
         still works. (STU062)",
    );
}

#[test]
fn incompat_dialog_about_box_shows_versions() {
    let (_parent, mut harness, _prober, _calls) = compat_harness(Version { major: 1, minor: 2 });
    harness.get_by_label("Help").click();
    harness.run();
    click(&mut harness, "About");
    harness.get_by_label("LoHuWiKa engine: 1.2.0 (API 1.2)");
    harness.get_by_label("lohuwika-emu: not connected");
}
