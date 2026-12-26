// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Windows and widgets of LoHuWiKa Studio. Logic lives in `studio-core`.

mod checks;
mod editor;
mod library;
mod screenshot;
mod tests_panel;
mod waveform;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use studio_core::{
    Action, Error, FileChooser, FolderDialog, IMPORT_NEEDS_PROJECT, ImportButton, KICAD_NOTE,
    RunControl, RunEvent, Runner, Settings, Workspace, about_lines, cases, results,
};
use studio_core::{CORES_LABEL, CoreChoice, CoreCount, NEXT_RUN_NOTE, SystemCores};
use studio_core::{CaseChecker, CliCaseChecker, CliTestEngine, TestEngine};

pub use checks::{
    CHECKS_HEADING, ChecksPanel, NO_TIME, NO_TIME_REPORT, PASS_COLOR, UNDEFINED, short_value,
    verdict_color,
};
pub use editor::{
    CHECK_BUTTON, CaseEditor, FIND_LABEL, FIND_NEXT_BUTTON, KEEP_BUTTON, MESSAGES_HEADING,
    NETLIST_LABEL, NEW_CASE_BUTTON, RELOAD_BUTTON, SAVE_CASE_BUTTON, Token, layout_job,
    token_color, tokens,
};

pub use screenshot::{SoftwareRenderer, image_bytes};
pub use tests_panel::{
    OPEN_AT_FAILURE, RUN_ALL, RUN_SELECTED, STOP_TESTS, TEST_COLUMNS, TESTS_BUTTON, TESTS_HEADING,
    TestsPanel, duration_text,
};

pub use library::{
    CHOOSE_LIBRARY_TITLE, FOLDER_LABEL, IMPORT_TITLE, LIBRARY_BUTTON, LibraryPanel, SEARCH_LABEL,
    part_line,
};
pub use waveform::{
    CLOSE_RESULT, CURSOR_LABELS, EXPORT_PNG, EXPORT_TITLE, FIT_ALL, FOCUS_SPAN, NO_SIGNAL,
    NO_VALUE, NativeSaveDialog, OPEN_RESULT, OPEN_RESULT_TITLE, PaneMode, SaveDialog,
    WaveformPanel,
};

pub const TITLE: &str = "LoHuWiKa Studio";

/// Label of the project name field.
pub const NAME_LABEL: &str = "Project name";

/// Label of the engine path field in the settings.
pub const ENGINE_LABEL: &str = "LoHuWiKa program (empty: LOHUWIKA_BIN, then PATH)";

/// How often the window redraws while a run is going.
const RUN_REPAINT: Duration = Duration::from_millis(100);

/// Native folder dialog of the operating system.
pub struct NativeDialog;

impl FolderDialog for NativeDialog {
    fn pick_folder(&mut self, title: &str) -> Option<PathBuf> {
        rfd::FileDialog::new().set_title(title).pick_folder()
    }
}

/// Native file dialog of the operating system, several files allowed.
pub struct NativeChooser;

impl FileChooser for NativeChooser {
    fn pick_files(&mut self, title: &str, extensions: &[&str]) -> Vec<PathBuf> {
        rfd::FileDialog::new()
            .set_title(title)
            .add_filter(title, extensions)
            .pick_files()
            .unwrap_or_default()
    }
}

/// Heading of the import result list.
pub const IMPORT_RESULTS_HEADING: &str = "Import results";

/// The application window.
pub struct App {
    workspace: Workspace,
    dialog: Box<dyn FolderDialog>,
    chooser: Box<dyn FileChooser>,
    name: String,
    run: RunControl,
    case: Option<PathBuf>,
    settings: Settings,
    settings_file: Option<PathBuf>,
    /// Text of the engine path field while the settings are open.
    settings_edit: Option<String>,
    settings_error: Option<Error>,
    library: LibraryPanel,
    editor: CaseEditor,
    waveform: WaveformPanel,
    checks: ChecksPanel,
    tests: TestsPanel,
    /// Logical cores of this machine for the core slider (studio#006).
    cores: Box<dyn CoreCount>,
    /// Save error of the core setting (`STU014`) and its project folder;
    /// shown once per project, the value is used for this session.
    threads_error: Option<(PathBuf, Error)>,
}

impl App {
    /// `recent_file`, `settings_file`: where the recent-projects list and the
    /// settings are kept, `None` for none. `runner` starts the simulations.
    pub fn new(
        dialog: Box<dyn FolderDialog>,
        recent_file: Option<PathBuf>,
        settings_file: Option<PathBuf>,
        runner: Box<dyn Runner>,
    ) -> Self {
        let settings = settings_file
            .as_deref()
            .map(Settings::load)
            .unwrap_or_default();
        let checker = Arc::new(CliCaseChecker::new(settings.lohuwika_path.clone()));
        let library = LibraryPanel::with_lohuwika_path(settings.lohuwika_path.clone());
        let tests = TestsPanel::new(Box::new(CliTestEngine::new(settings.lohuwika_path.clone())));
        Self {
            workspace: Workspace::new(recent_file),
            dialog,
            chooser: Box::new(NativeChooser),
            name: String::new(),
            run: RunControl::new(runner),
            case: None,
            settings,
            settings_file,
            settings_edit: None,
            settings_error: None,
            library,
            editor: CaseEditor::new(checker),
            waveform: WaveformPanel::default(),
            checks: ChecksPanel::default(),
            tests,
            cores: Box::new(SystemCores),
            threads_error: None,
        }
    }

    /// Replaces the core count of this machine (tests: a fixed number).
    #[must_use]
    pub fn with_core_count(mut self, cores: Box<dyn CoreCount>) -> Self {
        self.cores = cores;
        self
    }

    /// Replaces the file dialog of the import buttons (tests: a fixed list).
    #[must_use]
    pub fn with_file_chooser(mut self, chooser: Box<dyn FileChooser>) -> Self {
        self.chooser = chooser;
        self
    }

    /// Replaces the engine asked by the Check button (tests: a fake).
    #[must_use]
    pub fn with_case_checker(mut self, checker: Arc<dyn CaseChecker>) -> Self {
        self.editor.set_checker(checker);
        self
    }

    /// Replaces the engine of the project tests (tests: a fake).
    #[must_use]
    pub fn with_test_engine(mut self, engine: Box<dyn TestEngine>) -> Self {
        self.tests.set_engine(engine);
        self
    }

    /// Project tests (studio#019).
    pub const fn tests(&self) -> &TestsPanel {
        &self.tests
    }

    /// Netlist editor (studio#015).
    pub const fn editor(&self) -> &CaseEditor {
        &self.editor
    }

    pub const fn workspace(&self) -> &Workspace {
        &self.workspace
    }

    pub const fn run(&self) -> &RunControl {
        &self.run
    }

    pub const fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Library panel and part editor (studio#018).
    pub const fn library(&self) -> &LibraryPanel {
        &self.library
    }

    pub const fn library_mut(&mut self) -> &mut LibraryPanel {
        &mut self.library
    }

    /// Waveform viewer (studio#008).
    pub const fn waveform(&self) -> &WaveformPanel {
        &self.waveform
    }

    pub const fn waveform_mut(&mut self) -> &mut WaveformPanel {
        &mut self.waveform
    }

    /// Check results (studio#014).
    pub const fn checks(&self) -> &ChecksPanel {
        &self.checks
    }

    /// Draws one frame. Used by `eframe` and by GUI tests.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        // Run state per frame; while running, redraw without input (never block).
        if self.run.poll() == &RunEvent::Running {
            ui.ctx().request_repaint_after(RUN_REPAINT);
        }
        self.editor.update_run(&self.run);
        self.editor.on_close_request(ui);
        let project_before = self.project_dir();
        let mut action = None;
        egui::Panel::top("menu").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    for item in [
                        Action::NewProject,
                        Action::OpenProject,
                        Action::CloseProject,
                        Action::Quit,
                    ] {
                        self.menu_item(ui, item, &mut action);
                    }
                    if ui.button("Settings").clicked() {
                        self.settings_edit = Some(
                            self.settings
                                .lohuwika_path
                                .as_ref()
                                .map(|p| p.display().to_string())
                                .unwrap_or_default(),
                        );
                        self.settings_error = None;
                        ui.close();
                    }
                });
                ui.menu_button("Help", |ui| {
                    self.menu_item(ui, Action::OpenAbout, &mut action);
                });
                if ui
                    .selectable_label(self.library.is_open(), LIBRARY_BUTTON)
                    .clicked()
                {
                    self.library.toggle();
                }
                if ui
                    .selectable_label(self.tests.is_open(), TESTS_BUTTON)
                    .clicked()
                {
                    let project = self.project_dir();
                    self.tests.toggle(project.as_deref());
                }
            });
        });
        let mut import = None;
        egui::Panel::top("import").show(ui, |ui| {
            ui.horizontal(|ui| {
                for button in ImportButton::ALL {
                    if ui
                        .add_enabled(
                            self.workspace.can_import(),
                            egui::Button::new(button.label()),
                        )
                        .on_disabled_hover_text(IMPORT_NEEDS_PROJECT)
                        .clicked()
                    {
                        import = Some(button);
                    }
                }
            });
        });
        if let Some(button) = import
            && let Err(error) = self.workspace.import(button, self.chooser.as_mut())
        {
            print_error(&error_line(&error));
        }
        let project_dir = self.project_dir();
        self.library
            .show(ui, self.dialog.as_mut(), project_dir.as_deref());
        self.tests.update(ui.ctx(), project_dir.as_deref());
        self.tests.show(ui, &mut self.waveform);
        if let RunEvent::Finished { result } = self.run.state() {
            let result = result.clone();
            self.waveform.open_after_run(&result);
            let report = self.run.report();
            self.checks
                .after_run(&result, report.as_deref(), self.run.case());
        }
        self.checks.follow(self.waveform.file());
        self.checks.show(ui, &mut self.waveform);
        self.waveform.show(ui);
        // After the waveform: the editor takes the right side above it.
        self.editor.show(ui, project_dir.as_deref());
        egui::CentralPanel::default().show(ui, |ui| {
            if self.workspace.project().is_some() {
                self.project_view(ui);
            } else {
                self.start_screen(ui, &mut action);
            }
        });
        if self.workspace.new_project_parent().is_some() {
            self.name_dialog(ui);
        }
        if self.settings_edit.is_some() {
            self.settings_dialog(ui);
        }
        if self.workspace.state().about_open() {
            let dialog = egui::Modal::new(egui::Id::unique("about")).show(ui.ctx(), |ui| {
                for line in about_lines() {
                    ui.label(line);
                }
                ui.button("Close").clicked()
            });
            if dialog.inner || dialog.should_close() {
                action = Some(Action::CloseAbout);
            }
        }
        if let Some(action) = action {
            if action == Action::NewProject {
                self.name.clear();
            }
            if action == Action::CloseProject {
                // No run without its project.
                self.run.stop();
                self.case = None;
                self.waveform.close();
            }
            // A modified case is saved first; on a save error it stays open.
            let kept = action == Action::CloseProject && !self.editor.close();
            if !kept && let Err(error) = self.workspace.apply(action, self.dialog.as_mut()) {
                print_error(&error_line(&error));
            }
        }
        self.after_project_switch(project_before.as_deref());
        if self.workspace.state().quit_requested() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn project_dir(&self) -> Option<PathBuf> {
        self.workspace.project().map(|p| p.dir().to_path_buf())
    }

    /// Another project became the open one (open or create, studio#026): its
    /// run and case belong to the old project. Stop and clear as for "Close
    /// project". Close itself does this before the switch.
    fn after_project_switch(&mut self, before: Option<&Path>) {
        let Some(before) = before else {
            return;
        };
        if self.project_dir().is_none_or(|now| now == before) {
            return;
        }
        self.run.stop();
        self.case = None;
        self.waveform.close();
        // Saves a modified case of the old project; on a save error the
        // editor keeps it open with the error.
        self.editor.close();
    }

    fn menu_item(&self, ui: &mut egui::Ui, item: Action, action: &mut Option<Action>) {
        let button = egui::Button::new(item.to_string());
        if ui
            .add_enabled(self.workspace.is_available(item), button)
            .clicked()
        {
            *action = Some(item);
            ui.close();
        }
    }

    fn start_screen(&mut self, ui: &mut egui::Ui, action: &mut Option<Action>) {
        ui.heading(TITLE);
        ui.horizontal(|ui| {
            for item in [Action::NewProject, Action::OpenProject] {
                if ui.button(item.to_string()).clicked() {
                    *action = Some(item);
                }
            }
        });
        if self.workspace.new_project_parent().is_none()
            && let Some(error) = self.workspace.error()
        {
            error_label(ui, error);
        }
        ui.separator();
        ui.label("Recent projects");
        let entries = self.workspace.recent_entries();
        if entries.is_empty() {
            ui.weak("none");
        }
        let mut open = None;
        let mut remove = None;
        for entry in entries {
            let text = entry.path.display().to_string();
            ui.horizontal(|ui| {
                if entry.found {
                    if ui.link(&text).clicked() {
                        open = Some(entry.path.clone());
                    }
                } else {
                    ui.weak(&text);
                    ui.weak("not found");
                    if ui.button("Remove").clicked() {
                        remove = Some(entry.path.clone());
                    }
                }
            });
        }
        if let Some(path) = open {
            self.workspace.open(&path);
        }
        if let Some(path) = remove {
            self.workspace.remove_recent(&path);
        }
    }

    fn project_view(&mut self, ui: &mut egui::Ui) {
        let Some(project) = self.workspace.project() else {
            return;
        };
        let dir = project.dir().to_path_buf();
        ui.heading(project.name());
        ui.weak(dir.display().to_string());
        // Failed open of another project (STU012, STU013): this one stays.
        if self.workspace.new_project_parent().is_none()
            && let Some(error) = self.workspace.error()
        {
            error_label(ui, error);
        }
        egui::CollapsingHeader::new(project.name())
            .id_salt("project_tree")
            .default_open(true)
            .show(ui, |ui| {
                for (folder, names) in self.workspace.tree() {
                    ui.label(*folder);
                    ui.indent(*folder, |ui| {
                        for name in names {
                            if *folder == ImportButton::Kicad.folder() {
                                ui.horizontal(|ui| {
                                    ui.label(name);
                                    // Running a schematic needs a netlist
                                    // case first (studio#003, R6).
                                    ui.add_enabled(false, egui::Button::new("Run"))
                                        .on_disabled_hover_text(KICAD_NOTE);
                                });
                            } else {
                                ui.label(name);
                            }
                        }
                        if *folder == ImportButton::Kicad.folder() && !names.is_empty() {
                            ui.weak(KICAD_NOTE);
                        }
                    });
                }
            });
        let results = self.workspace.import_results();
        if !results.is_empty() {
            ui.separator();
            ui.label(IMPORT_RESULTS_HEADING);
            for result in results {
                if result.outcome.is_ok() {
                    ui.label(result.line());
                } else {
                    ui.colored_label(ui.visuals().error_fg_color, result.line());
                }
            }
        }
        ui.separator();
        self.run_view(ui, &dir);
    }

    /// Case list, Run and Stop, state line, results.
    fn run_view(&mut self, ui: &mut egui::Ui, dir: &Path) {
        let results_dir = dir.join("results");
        ui.label("Cases");
        let list = cases(&dir.join("cases"));
        if list.is_empty() {
            ui.weak("none: put netlists into the folder cases");
        }
        for case in &list {
            let selected = self.case.as_deref() == Some(case.as_path());
            if ui.selectable_label(selected, file_name(case)).clicked() && self.editor.open(case) {
                self.case = Some(case.clone());
            }
        }
        if ui.button(NEW_CASE_BUTTON).clicked()
            && let Some(case) = self.editor.new_case(&dir.join("cases"))
        {
            self.case = Some(case);
        }
        let running = self.run.is_running();
        ui.horizontal(|ui| {
            let can_run = self.case.is_some() && !running;
            if ui.add_enabled(can_run, egui::Button::new("Run")).clicked()
                && let Some(case) = self.case.clone()
                && self.editor.save_for_run(&case)
            {
                // The value at the start counts; a change later is for the next run.
                self.run.set_threads(self.core_choice().effective());
                self.run.run(&case, &results_dir);
                if let Some(error) = self.run.error() {
                    print_error(&error_line(error));
                }
            }
            if ui.add_enabled(running, egui::Button::new("Stop")).clicked() {
                self.run.stop();
            }
        });
        ui.label(state_line(&self.run));
        if let Some(error) = self.run.error() {
            error_label(ui, error);
        }
        self.core_slider(ui, dir);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Results");
            if ui.button(OPEN_RESULT).clicked() {
                self.waveform.open_dialog(self.chooser.as_mut());
            }
        });
        // The result of a run still going is incomplete: listed when it ends.
        let going = self.run.running_result();
        let done: Vec<PathBuf> = results(&results_dir)
            .into_iter()
            .filter(|result| Some(result.as_path()) != going)
            .collect();
        if done.is_empty() {
            ui.weak("none");
        }
        for result in done {
            let open = self.waveform.file() == Some(result.as_path());
            if ui.selectable_label(open, file_name(&result)).clicked() {
                self.waveform.open(&result);
            }
        }
    }

    /// Core setting of the open project on this machine.
    fn core_choice(&self) -> CoreChoice {
        let saved = self
            .workspace
            .project()
            .map(studio_core::Project::threads)
            .unwrap_or_default();
        CoreChoice::new(saved, self.cores.cores())
    }

    /// Core slider (studio#006): Auto, then 1 to the cores here. Saved in the
    /// project file when moved.
    fn core_slider(&mut self, ui: &mut egui::Ui, dir: &Path) {
        let choice = self.core_choice();
        let mut position = choice.position();
        let changed = ui
            .horizontal(|ui| {
                let slider = egui::Slider::new(&mut position, 0..=choice.max())
                    .text(CORES_LABEL)
                    .show_value(false)
                    .custom_formatter(|value, _| {
                        if value < 0.5 {
                            CoreChoice::position_text(0)
                        } else {
                            format!("{value:.0}")
                        }
                    });
                let changed = ui.add(slider).changed();
                ui.label(choice.label());
                changed
            })
            .inner;
        if changed {
            let threads = choice.at(position);
            if let Err(error) = self.workspace.set_threads(threads) {
                // Shown once: the first error of this project stays.
                if self.threads_error.as_ref().is_none_or(|(d, _)| d != dir) {
                    print_error(&error_line(&error));
                    self.threads_error = Some((dir.to_path_buf(), error));
                }
            }
        }
        let choice = self.core_choice();
        if let Some(warning) = choice.warning() {
            ui.colored_label(ui.visuals().warn_fg_color, warning);
        }
        if let Some(error) = self
            .workspace
            .project()
            .and_then(studio_core::Project::threads_error)
        {
            error_label(ui, error);
        }
        if let Some((_, error)) = self.threads_error.as_ref().filter(|(d, _)| d == dir) {
            error_label(ui, error);
        }
        if self.run.is_running() {
            ui.weak(NEXT_RUN_NOTE);
        }
    }

    fn settings_dialog(&mut self, ui: &mut egui::Ui) {
        let mut save = false;
        let mut cancel = false;
        let modal = egui::Modal::new(egui::Id::unique("settings")).show(ui.ctx(), |ui| {
            ui.heading("Settings");
            let label = ui.label(ENGINE_LABEL);
            if let Some(text) = self.settings_edit.as_mut() {
                ui.text_edit_singleline(text).labelled_by(label.id);
            }
            if let Some(error) = &self.settings_error {
                error_label(ui, error);
            }
            ui.horizontal(|ui| {
                save |= ui.button("Save").clicked();
                cancel |= ui.button("Cancel").clicked();
            });
        });
        if save {
            let text = self.settings_edit.clone().unwrap_or_default();
            let text = text.trim();
            let settings = Settings {
                lohuwika_path: (!text.is_empty()).then(|| PathBuf::from(text)),
            };
            let saved = self
                .settings_file
                .as_deref()
                .map_or(Ok(()), |file| settings.save(file));
            match saved {
                Ok(()) => {
                    self.run.set_engine_setting(settings.lohuwika_path.clone());
                    self.library
                        .set_lohuwika_path(settings.lohuwika_path.clone());
                    self.tests.set_lohuwika_path(settings.lohuwika_path.clone());
                    self.editor.set_checker(Arc::new(CliCaseChecker::new(
                        settings.lohuwika_path.clone(),
                    )));
                    self.settings = settings;
                    self.settings_edit = None;
                }
                Err(error) => self.settings_error = Some(error),
            }
        } else if cancel || modal.should_close() {
            self.settings_edit = None;
        }
    }

    fn name_dialog(&mut self, ui: &mut egui::Ui) {
        let parent = self
            .workspace
            .new_project_parent()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        let mut create = false;
        let mut cancel = false;
        let modal = egui::Modal::new(egui::Id::unique("new_project")).show(ui.ctx(), |ui| {
            ui.heading("New project");
            ui.label(format!("Folder: {parent}"));
            let label = ui.label(NAME_LABEL);
            let field = ui
                .text_edit_singleline(&mut self.name)
                .labelled_by(label.id);
            if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                create = true;
            }
            if let Some(error) = self.workspace.error() {
                error_label(ui, error);
            }
            ui.horizontal(|ui| {
                create |= ui.button("Create").clicked();
                cancel |= ui.button("Cancel").clicked();
            });
        });
        if create {
            self.workspace.create_project(&self.name);
        } else if cancel || modal.should_close() {
            self.workspace.cancel_new_project();
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// State line of the run: `Idle`, `Running: <case>`, `Finished: <result>`,
/// `Stopped` or `Failed: error STU031: ...`.
pub fn state_line(run: &RunControl) -> String {
    match run.state() {
        RunEvent::Idle => "Idle".to_string(),
        RunEvent::Running => format!("Running: {}", run.case().map(file_name).unwrap_or_default()),
        RunEvent::Finished { result } => format!("Finished: {}", file_name(result)),
        RunEvent::Stopped => "Stopped".to_string(),
        RunEvent::Failed { error } => format!("Failed: {}", error_line(error)),
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// `error <code>: <text>`, as shown in the GUI and on stderr.
pub fn error_line(error: &Error) -> String {
    format!("error {}: {error}", error.code())
}

/// Error line in the error colour.
pub(crate) fn error_label(ui: &mut egui::Ui, error: &Error) {
    ui.colored_label(ui.visuals().error_fg_color, error_line(error));
}

pub fn print_error(line: &str) {
    // Nothing left to do if stderr is closed. `eprintln!` would panic.
    let _ = writeln!(std::io::stderr(), "{line}");
}
