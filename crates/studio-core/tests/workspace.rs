// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use std::path::PathBuf;

use studio_core::{Action, FolderDialog, NEW_PROJECT_TITLE, OPEN_PROJECT_TITLE, Recent, Workspace};

#[derive(Default)]
struct FakeDialog {
    answer: Option<PathBuf>,
    titles: Vec<String>,
}

impl FolderDialog for FakeDialog {
    fn pick_folder(&mut self, title: &str) -> Option<PathBuf> {
        self.titles.push(title.to_string());
        self.answer.clone()
    }
}

#[test]
fn new_project_flow_sets_project_and_recent() {
    let parent = tempfile::tempdir().unwrap();
    let recent = parent.path().join("studio-recent.toml");
    let mut dialog = FakeDialog {
        answer: Some(parent.path().to_path_buf()),
        ..FakeDialog::default()
    };
    let mut workspace = Workspace::new(Some(recent.clone()));
    assert!(!workspace.is_available(Action::CloseProject));

    workspace.apply(Action::NewProject, &mut dialog).unwrap();
    assert_eq!(dialog.titles, [NEW_PROJECT_TITLE]);
    assert_eq!(workspace.new_project_parent(), Some(parent.path()));

    workspace.create_project("a/b");
    assert_eq!(workspace.error().map(|e| e.code()), Some("STU010"));
    assert!(workspace.project().is_none());
    assert_eq!(workspace.new_project_parent(), Some(parent.path()));

    workspace.create_project("p");
    assert_eq!(workspace.error(), None);
    assert_eq!(workspace.new_project_parent(), None);
    let dir = parent.path().join("p");
    assert_eq!(workspace.project().map(|p| p.dir()), Some(dir.as_path()));
    assert_eq!(Recent::load(&recent).paths(), [dir]);

    assert!(workspace.is_available(Action::CloseProject));
    workspace.apply(Action::CloseProject, &mut dialog).unwrap();
    assert!(workspace.project().is_none());
}

#[test]
fn cancelled_dialog_changes_nothing() {
    let mut dialog = FakeDialog::default();
    let mut workspace = Workspace::new(None);
    let before = workspace.clone();
    workspace.apply(Action::NewProject, &mut dialog).unwrap();
    workspace.apply(Action::OpenProject, &mut dialog).unwrap();
    assert_eq!(dialog.titles, [NEW_PROJECT_TITLE, OPEN_PROJECT_TITLE]);
    assert_eq!(workspace, before);
}

#[test]
fn close_project_without_project_is_rejected() {
    let mut dialog = FakeDialog::default();
    let mut workspace = Workspace::new(None);
    let before = workspace.clone();
    let error = workspace
        .apply(Action::CloseProject, &mut dialog)
        .unwrap_err();
    assert_eq!(error.code(), "STU003");
    assert_eq!(error.to_string(), "action 'Close project' is not available");
    assert_eq!(workspace, before);
    assert!(dialog.titles.is_empty());
}

#[test]
fn open_error_keeps_current_project() {
    let parent = tempfile::tempdir().unwrap();
    let mut dialog = FakeDialog {
        answer: Some(parent.path().to_path_buf()),
        ..FakeDialog::default()
    };
    let mut workspace = Workspace::new(None);
    workspace.apply(Action::NewProject, &mut dialog).unwrap();
    workspace.create_project("p");
    let project = workspace.project().cloned();

    workspace.apply(Action::OpenProject, &mut dialog).unwrap();
    assert_eq!(workspace.error().map(|e| e.code()), Some("STU012"));
    assert_eq!(workspace.project().cloned(), project);
}

#[test]
fn unwritable_recent_file_does_not_stop_create() {
    let parent = tempfile::tempdir().unwrap();
    let blocker = parent.path().join("file");
    std::fs::write(&blocker, b"x").unwrap();
    let mut dialog = FakeDialog {
        answer: Some(parent.path().to_path_buf()),
        ..FakeDialog::default()
    };
    let mut workspace = Workspace::new(Some(blocker.join("studio-recent.toml")));
    workspace.apply(Action::NewProject, &mut dialog).unwrap();
    workspace.create_project("p");
    assert_eq!(workspace.project().map(|p| p.name()), Some("p"));
    assert_eq!(workspace.error(), None);
    assert_eq!(std::fs::read(&blocker).unwrap(), b"x");
}

/// Chooser with one fixed answer per call; records titles.
struct FakeChooser {
    answers: Vec<Vec<PathBuf>>,
    titles: Vec<String>,
}

impl studio_core::FileChooser for FakeChooser {
    fn pick_files(&mut self, title: &str, _extensions: &[&str]) -> Vec<PathBuf> {
        self.titles.push(title.to_string());
        if self.answers.is_empty() {
            Vec::new()
        } else {
            self.answers.remove(0)
        }
    }
}

#[test]
fn import_results_accumulate_and_clear_on_close() {
    use studio_core::{IMPORT_RESULTS_MAX, ImportButton};

    let parent = tempfile::tempdir().unwrap();
    let source = parent.path().join("amp.cir");
    std::fs::write(&source, "* amp\n.end\n").unwrap();
    let mut dialog = FakeDialog {
        answer: Some(parent.path().to_path_buf()),
        ..FakeDialog::default()
    };
    let mut workspace = Workspace::new(None);
    workspace.apply(Action::NewProject, &mut dialog).unwrap();
    workspace.create_project("p");
    let mut chooser = FakeChooser {
        answers: vec![vec![source.clone()]; IMPORT_RESULTS_MAX + 1],
        titles: Vec::new(),
    };
    workspace.import(ImportButton::Case, &mut chooser).unwrap();
    workspace.import(ImportButton::Case, &mut chooser).unwrap();
    let lines: Vec<String> = workspace
        .import_results()
        .iter()
        .map(|r| r.line())
        .collect();
    assert_eq!(
        lines,
        ["amp.cir: imported", "amp.cir: renamed to amp (2).cir"]
    );
    assert_eq!(chooser.titles[0], ImportButton::Case.title());
    let cases = &workspace.tree()[3];
    assert_eq!(cases.0, "cases");
    assert_eq!(cases.1, ["amp (2).cir", "amp.cir"]);

    // Cap: the oldest results are dropped.
    for _ in 0..IMPORT_RESULTS_MAX - 1 {
        workspace.import(ImportButton::Case, &mut chooser).unwrap();
    }
    assert_eq!(workspace.import_results().len(), IMPORT_RESULTS_MAX);
    assert_eq!(
        workspace.import_results()[0].line(),
        "amp.cir: renamed to amp (2).cir"
    );

    workspace.apply(Action::CloseProject, &mut dialog).unwrap();
    assert!(workspace.import_results().is_empty());
    assert!(workspace.tree().is_empty());
    let error = workspace
        .import(ImportButton::Case, &mut chooser)
        .unwrap_err();
    assert_eq!(error.code(), "STU024");
    assert_eq!(
        error.to_string(),
        "cannot import: open or create a project first"
    );
}
