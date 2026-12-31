// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Windows and widgets of LoHuWiKa Studio. Logic lives in `studio-core`.

mod checks;
mod editor;
mod firmware;
mod library;
mod live_edit_panel;
mod live_panel;
mod pins_view;
mod report_panel;
mod screenshot;
mod stimuli_panel;
mod tests_panel;
mod waveform;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use studio_core::{
    Action, CliProber, Compat, CompatCheck, CompatState, Error, FileChooser, FolderDialog,
    IMPORT_NEEDS_PROJECT, ImportButton, KICAD_NOTE, Program, Progress, RunControl, RunEvent,
    Runner, Settings, Status, Workspace, about_lines, cases, emu_program, engine_env,
    read_case_firmware, results,
};
use studio_core::{CORES_LABEL, CoreChoice, CoreCount, NEXT_RUN_NOTE, SystemCores};
use studio_core::{
    CaseChecker, CliCaseChecker, CliLiveEngine, CliReportEngine, CliSessionLink, CliTestEngine,
    LiveEngine, ProjectChecker, ReportEngine, SessionLink, TestEngine,
};
use studio_core::{EXAMPLE_CASE, Example, example_firmware, find_examples};

pub use checks::{
    CHECKS_HEADING, ChecksPanel, NO_TIME, NO_TIME_REPORT, PASS_COLOR, UNDEFINED, short_value,
    verdict_color,
};
pub use editor::{
    CHECK_BUTTON, CaseEditor, FIND_LABEL, FIND_NEXT_BUTTON, KEEP_BUTTON, MESSAGES_HEADING,
    NETLIST_LABEL, NEW_CASE_BUTTON, RELOAD_BUTTON, SAVE_CASE_BUTTON, Token, layout_job,
    token_color, tokens,
};

pub use firmware::{
    FIRMWARE_CHECKBOX, FIRMWARE_FILE_LABEL, FIRMWARE_HEADING, FirmwarePanel, PINS_LABEL,
    RELOAD_TARGETS, SAVE_FIRMWARE, TARGET_LABEL, case_name,
};
pub use live_edit_panel::{
    ADD_SLIDER, LIVE_EDIT_BUTTON, LIVE_EDIT_HEADING, LiveEditPanel, NO_PARAMS, PAUSE_LIVE,
    RESUME_LIVE, SHOW_CURVE, SPEED_LABEL, START_LIVE, STEP_LABEL, STEP_TOO_SMALL, STOP_LIVE,
};
pub use live_panel::{
    ATTACH, ENGINE_BLOCKED, LAYOUT_HEADING, LIVE_BUTTON, LIVE_HEADING, LivePanel, MAX_CHANGES,
    NEW_MARK, NO_CHANGES, PORT_LABEL, RUNS_LABEL, SELECT_CASE, START_MC, STOP_STREAM,
    STREAM_RUNNING, WAITING_FIRST, WAVEFORM_NEEDS_START, WORST_HEADING, start_hover_text,
};
pub use report_panel::{
    AUTO_REGENERATE, EXPORT_PDF, OPEN_PDF, PdfOpener, READING_CHECKS, REFRESH_CHECKS,
    REPORT_BUTTON, REPORT_HEADING, ReportPanel, SEARCH_CHECKS, SELECT_ALL, SELECT_NONE,
    SystemOpener,
};
pub use screenshot::{SoftwareRenderer, image_bytes};
pub use stimuli_panel::{
    ADD_DEVICE, ADD_STIMULUS, ADD_SWEEP, ADD_TOL_ITEM, ADD_TOLERANCE, CANCEL_REMOVE,
    CONFIRM_REMOVE, NEW_NAME_LABEL, NEW_PART_LABEL, OTHER_PROBLEMS, RELOAD_STIMULI, REMOVE_DEVICE,
    REMOVE_STIMULUS, REMOVE_SWEEP, REMOVE_TOLERANCE, SAVE_STIMULI, STIMULI_BUTTON, STIMULI_HEADING,
    StimuliPanel, confirm_remove_text, drive_taken_text, gap_text,
};
pub use tests_panel::{
    OPEN_AT_FAILURE, RUN_ALL, RUN_SELECTED, STOP_TESTS, TEST_COLUMNS, TESTS_BUTTON, TESTS_HEADING,
    TestsPanel, duration_text,
};

pub use library::{
    CHOOSE_LIBRARY_TITLE, FOLDER_LABEL, IMPORT_TITLE, LIBRARY_BUTTON, LibraryPanel, SEARCH_LABEL,
    part_line,
};
pub use pins_view::{NO_UART, PIN_LEVELS, PINS_HEADING, UART_HEADING, UART_HEX, uart_line_text};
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

/// Button that probes LoHuWiKa and lohuwika-emu again (studio#007).
pub const CHECK_AGAIN: &str = "Check again";

/// Toggle of the found and supported versions in the compatibility dialog.
pub const DETAILS: &str = "Details";

/// Submenu of Help with the examples shipped with LoHuWiKa (studio#011).
pub const EXAMPLES_MENU: &str = "Examples";

/// Heading of the compatibility dialog.
pub const COMPAT_HEADING: &str = "Version check";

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
    firmware: FirmwarePanel,
    stimuli: StimuliPanel,
    /// Logical cores of this machine for the core slider (studio#006).
    cores: Box<dyn CoreCount>,
    /// Save error of the core setting (`STU014`) and its project folder;
    /// shown once per project, the value is used for this session.
    threads_error: Option<(PathBuf, Error)>,
    report: ReportPanel,
    live: LivePanel,
    live_edit: LiveEditPanel,
    /// Examples of the installed LoHuWiKa, or `STU100` (studio#011).
    examples: Result<Vec<Example>, Error>,
    compat: CompatCheck,
    engine: Status,
    emu: Status,
    /// Dialog of an `Incompatible` program is open (R4).
    compat_dialog: bool,
    details: bool,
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
        let report = ReportPanel::new(Box::new(CliReportEngine::new(
            settings.lohuwika_path.clone(),
        )));
        let live = LivePanel::new(Box::new(CliLiveEngine::new(settings.lohuwika_path.clone())));
        let live_edit = LiveEditPanel::new(Box::new(CliSessionLink::new(
            settings.lohuwika_path.clone(),
        )));
        let compat = CompatCheck::new(
            Compat::CURRENT,
            Arc::new(CliProber::new(settings.lohuwika_path.clone())),
        );
        let settings_path = settings.lohuwika_path.clone();
        let mut app = Self {
            workspace: Workspace::new(recent_file),
            dialog,
            chooser: Box::new(NativeChooser),
            name: String::new(),
            run: RunControl::new(runner).with_check(compat.clone()),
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
            firmware: FirmwarePanel::new(emu_program()),
            stimuli: StimuliPanel::new(settings_path.clone()),
            cores: Box::new(SystemCores),
            threads_error: None,
            report,
            live,
            live_edit,
            examples: Ok(Vec::new()),
            compat,
            engine: Status::not_found(Program::Engine),
            emu: Status::not_found(Program::Emu),
            compat_dialog: false,
            details: false,
        };
        app.check_versions();
        app.find_examples();
        app
    }

    /// Replaces the version check (tests: a fake prober or other supported
    /// versions) and checks again.
    #[must_use]
    pub fn with_compat_check(mut self, check: CompatCheck) -> Self {
        self.run.set_check(check.clone());
        self.compat = check;
        self.check_versions();
        self
    }

    /// Probes both programs now (at start, "Check again", new settings).
    fn check_versions(&mut self) {
        let (engine, emu) = self.compat.both();
        self.engine = engine;
        self.emu = emu;
        self.compat_dialog = self.incompatible();
    }

    /// Looks for the examples of LoHuWiKa: at start, "Check again", new settings.
    fn find_examples(&mut self) {
        self.examples = find_examples(
            self.settings.lohuwika_path.as_deref(),
            engine_env().as_deref(),
            std::env::var_os("PATH").as_deref(),
        );
    }

    /// Replaces the list of examples (tests: a fixed folder).
    #[must_use]
    pub fn with_examples(mut self, examples: Result<Vec<Example>, Error>) -> Self {
        self.examples = examples;
        self
    }

    fn incompatible(&self) -> bool {
        [&self.engine, &self.emu]
            .iter()
            .any(|status| status.state == CompatState::Incompatible)
    }

    /// Engine state of the last check (studio#007).
    pub const fn engine_status(&self) -> &Status {
        &self.engine
    }

    /// lohuwika-emu state of the last check (studio#007).
    pub const fn emu_status(&self) -> &Status {
        &self.emu
    }

    /// lohuwika-emu for the target list of the firmware setting (tests: a
    /// fake). Default: `LOHUWIKA_EMU_BIN`, then `PATH`.
    #[must_use]
    pub fn with_emu_program(mut self, emu: Option<PathBuf>) -> Self {
        self.firmware.set_emu(emu);
        self
    }

    /// Firmware setting of the selected case (studio#009).
    pub const fn firmware(&self) -> &FirmwarePanel {
        &self.firmware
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

    /// Replaces the engine of the report panel (tests: a fake).
    #[must_use]
    pub fn with_report_engine(mut self, engine: Box<dyn ReportEngine>) -> Self {
        self.report.set_engine(engine);
        self
    }

    /// Replaces the PDF viewer of "Open" (tests: a fake).
    #[must_use]
    pub fn with_pdf_opener(mut self, opener: Box<dyn PdfOpener>) -> Self {
        self.report.set_opener(opener);
        self
    }

    /// Replaces the engine of the live panel (tests: a fake).
    #[must_use]
    pub fn with_live_engine(mut self, engine: Box<dyn LiveEngine>) -> Self {
        self.live.set_engine(engine);
        self
    }

    /// Replaces the session program of the live edit panel (tests: a fake).
    #[must_use]
    pub fn with_session_link(mut self, link: Box<dyn SessionLink>) -> Self {
        self.live_edit.set_link(link);
        self
    }

    /// Live edit panel (studio#012).
    pub const fn live_edit(&self) -> &LiveEditPanel {
        &self.live_edit
    }

    /// Live Monte Carlo panel (studio#022).
    pub const fn live(&self) -> &LivePanel {
        &self.live
    }

    /// Report panel (studio#021).
    pub const fn report(&self) -> &ReportPanel {
        &self.report
    }

    /// Project tests (studio#019).
    pub const fn stimuli(&self) -> &StimuliPanel {
        &self.stimuli
    }

    /// Checker of the stimulus editor (tests: a fake).
    pub fn with_project_checker(mut self, checker: Arc<dyn ProjectChecker>) -> Self {
        self.stimuli.set_checker(checker);
        self
    }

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
        let mut example = None;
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
                    example = examples_menu(ui, &self.examples);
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
                if ui
                    .selectable_label(self.stimuli.is_open(), STIMULI_BUTTON)
                    .clicked()
                {
                    let project = self.project_dir();
                    self.stimuli.toggle(project.as_deref());
                }
                if ui
                    .selectable_label(self.report.is_open(), REPORT_BUTTON)
                    .clicked()
                {
                    self.report.toggle();
                }
                if ui
                    .selectable_label(self.live.is_open(), LIVE_BUTTON)
                    .clicked()
                {
                    self.live.toggle();
                }
                if ui
                    .selectable_label(self.live_edit.is_open(), LIVE_EDIT_BUTTON)
                    .clicked()
                {
                    self.live_edit.toggle();
                }
            });
        });
        self.compat_status_bar(ui);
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
        self.stimuli.update(ui.ctx(), project_dir.as_deref());
        self.stimuli.show(ui);
        if let RunEvent::Finished { result } = self.run.state() {
            let result = result.clone();
            self.waveform.open_after_run(&result);
            let report = self.run.report();
            self.checks
                .after_run(&result, report.as_deref(), self.run.case());
        }
        // Firmware stopped (studio#009): the samples up to the stop.
        if let RunEvent::Partial { result, .. } = self.run.state() {
            let result = result.clone();
            self.waveform.open_after_run(&result);
        }
        let finished = match self.run.state() {
            RunEvent::Finished { result } => Some(result.clone()),
            _ => None,
        };
        let project = self
            .workspace
            .project()
            .map(|p| (p.dir().to_path_buf(), p.name().to_string()));
        self.report.update(
            ui.ctx(),
            project.as_ref().map(|(d, n)| (d.as_path(), n.as_str())),
            finished.as_deref(),
        );
        self.report.show(ui);
        self.live.update(ui.ctx());
        let results_dir = project_dir.as_ref().map(|dir| dir.join("results"));
        let engine_block = self.engine.blocks().then(|| {
            self.engine
                .message()
                .unwrap_or_else(|| ENGINE_BLOCKED.to_string())
        });
        self.live.show(
            ui,
            self.case.as_deref(),
            results_dir.as_deref(),
            engine_block.as_deref(),
            &mut self.waveform,
        );
        self.live_edit
            .update(ui.ctx(), self.case.as_deref(), &mut self.waveform);
        self.live_edit
            .show(ui, engine_block.as_deref(), &mut self.waveform);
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
        if self.compat_dialog {
            self.compat_dialog(ui);
        }
        if self.workspace.state().about_open() {
            let dialog = egui::Modal::new(egui::Id::unique("about")).show(ui.ctx(), |ui| {
                for line in about_lines(&self.engine, &self.emu) {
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
                self.live.session_mut().stop();
                self.live_edit.close_run();
                self.case = None;
                self.waveform.close();
            }
            // A modified case is saved first; on a save error it stays open.
            let kept = action == Action::CloseProject && !self.editor.close();
            if !kept && let Err(error) = self.workspace.apply(action, self.dialog.as_mut()) {
                print_error(&error_line(&error));
            }
        }
        let opened = example.is_some_and(|example| self.open_example(&example));
        self.after_project_switch(project_before.as_deref());
        if opened {
            self.select_example_case();
        }
        if self.workspace.state().quit_requested() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// Copy of `example` as the open project; the error is shown as for "New
    /// project".
    fn open_example(&mut self, example: &Example) -> bool {
        let emu = self.firmware.emu().map(Path::to_path_buf);
        let opened = self
            .workspace
            .open_example(example, emu.as_deref(), self.dialog.as_mut());
        if !opened && let Some(error) = self.workspace.error() {
            print_error(&error_line(error));
        }
        opened
    }

    /// One click on "Run" is enough after opening an example.
    fn select_example_case(&mut self) {
        let case = self
            .project_dir()
            .map(|dir| dir.join("cases").join(EXAMPLE_CASE))
            .filter(|case| case.is_file());
        if let Some(case) = case
            && self.editor.open(&case)
        {
            self.case = Some(case);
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
        self.live.session_mut().stop();
        self.live_edit.close_run();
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
        match &self.case {
            Some(case) => self.firmware.select(dir, case),
            None => self.firmware.clear(),
        }
        let running = self.run.is_running();
        ui.horizontal(|ui| {
            // Incompatible or unreadable engine: no run (R4, R6).
            let can_run = self.case.is_some() && !running && !self.engine.blocks();
            if ui.add_enabled(can_run, egui::Button::new("Run")).clicked()
                && let Some(case) = self.case.clone()
                && self.editor.save_for_run(&case)
                && let Some(firmware) = self.firmware_for_run(dir, &case)
            {
                self.run.set_firmware(firmware);
                // The value at the start counts; a change later is for the next run.
                self.run.set_threads(self.core_choice().effective());
                self.run.run(&case, &results_dir);
                if let Some(status) = self.run.emu_status() {
                    self.emu = status.clone();
                }
                if let Some(status) = self.run.engine_status() {
                    self.engine = status.clone();
                    self.compat_dialog |= self.engine.state == CompatState::Incompatible;
                }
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
        if self.run.state() != &RunEvent::Idle {
            progress_panel(ui, self.run.progress());
        }
        self.core_slider(ui, dir);
        self.firmware.show(ui);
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

    /// Saves the firmware fields and reads them back for the run (studio#009).
    /// `None`: the setting is wrong; the error is shown, no run.
    fn firmware_for_run(
        &mut self,
        dir: &Path,
        case: &Path,
    ) -> Option<Option<studio_core::CaseFirmware>> {
        self.firmware.save();
        if let Some(error) = self.firmware.error() {
            print_error(&error_line(error));
            return None;
        }
        let firmware = read_case_firmware(dir, &case_name(case)).and_then(|firmware| {
            firmware
                .map(|firmware| example_firmware(firmware.resolved(dir), self.firmware.emu()))
                .transpose()
        });
        match firmware {
            Ok(firmware) => Some(firmware),
            Err(error) => {
                print_error(&error_line(&error));
                self.firmware.set_error(error);
                None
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
                    self.stimuli
                        .set_lohuwika_path(settings.lohuwika_path.clone());
                    self.report
                        .set_lohuwika_path(settings.lohuwika_path.clone());
                    self.live.set_lohuwika_path(settings.lohuwika_path.clone());
                    self.live_edit
                        .set_lohuwika_path(settings.lohuwika_path.clone());
                    self.editor.set_checker(Arc::new(CliCaseChecker::new(
                        settings.lohuwika_path.clone(),
                    )));
                    self.settings = settings;
                    self.settings_edit = None;
                    self.check_versions();
                    self.find_examples();
                }
                Err(error) => self.settings_error = Some(error),
            }
        } else if cancel || modal.should_close() {
            self.settings_edit = None;
        }
    }

    /// Badge per program that is not `Compatible` (R4 to R6), and "Check again".
    fn compat_status_bar(&mut self, ui: &mut egui::Ui) {
        let mut again = false;
        egui::Panel::bottom("compat_status").show(ui, |ui| {
            ui.vertical(|ui| {
                for status in [&self.engine, &self.emu] {
                    let Some(message) = status.message() else {
                        continue;
                    };
                    // Without emu circuit simulation works: only a note.
                    if status.program == Program::Emu && status.state == CompatState::NotFound {
                        ui.weak(message);
                    } else {
                        ui.colored_label(ui.visuals().error_fg_color, message);
                    }
                }
                if !self.compat_dialog {
                    again |= ui.button(CHECK_AGAIN).clicked();
                }
            });
        });
        if again {
            self.check_versions();
            self.find_examples();
        }
    }

    /// Dialog while a program is `Incompatible` (R4).
    fn compat_dialog(&mut self, ui: &mut egui::Ui) {
        let mut again = false;
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::unique("compat")).show(ui.ctx(), |ui| {
            ui.heading(COMPAT_HEADING);
            for status in [&self.engine, &self.emu] {
                if status.state == CompatState::Incompatible
                    && let Some(message) = status.message()
                {
                    ui.colored_label(ui.visuals().error_fg_color, message);
                }
            }
            if ui.selectable_label(self.details, DETAILS).clicked() {
                self.details = !self.details;
            }
            if self.details {
                for status in [&self.engine, &self.emu] {
                    ui.label(details_line(status));
                }
            }
            ui.horizontal(|ui| {
                again |= ui.button(CHECK_AGAIN).clicked();
                close |= ui.button("Close").clicked();
            });
        });
        if again {
            self.check_versions();
            self.find_examples();
        } else if close || modal.should_close() {
            self.compat_dialog = false;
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

/// "Examples" of the Help menu (studio#011): the example clicked. Without
/// examples the entry is disabled and `STU100` is below it.
fn examples_menu(ui: &mut egui::Ui, examples: &Result<Vec<Example>, Error>) -> Option<Example> {
    let list = match examples {
        Ok(list) => list,
        Err(error) => {
            ui.add_enabled(false, egui::Button::new(EXAMPLES_MENU));
            error_label(ui, error);
            return None;
        }
    };
    let mut clicked = None;
    ui.menu_button(EXAMPLES_MENU, |ui| {
        for example in list {
            if ui.button(&example.label).clicked() {
                clicked = Some(example.clone());
                ui.close();
            }
        }
    });
    clicked
}

/// Progress of the run (studio#005): bar with percent, pattern line, cache
/// line. Before the first progress line the bar says `Waiting for engine...`.
fn progress_panel(ui: &mut egui::Ui, progress: &Progress) {
    let fraction = progress.fraction().unwrap_or(0.0);
    #[allow(clippy::cast_possible_truncation)] // 0 to 1: f32 is precise enough for a bar.
    let bar = egui::ProgressBar::new(fraction as f32).text(progress.percent_text());
    ui.add(bar);
    ui.label(progress.pattern_text());
    ui.label(progress.cache_text());
}

/// State line of the run: `Idle`, `Running: <case>`, `Finished: <result>`,
/// `Stopped`, `Failed: error STU031: ...` or `Partial: <result> (error
/// STU083: ...)`.
pub fn state_line(run: &RunControl) -> String {
    match run.state() {
        RunEvent::Idle => "Idle".to_string(),
        RunEvent::Running => format!("Running: {}", run.case().map(file_name).unwrap_or_default()),
        RunEvent::Finished { result } => format!("Finished: {}", file_name(result)),
        RunEvent::Stopped => "Stopped".to_string(),
        RunEvent::Failed { error } => format!("Failed: {}", error_line(error)),
        RunEvent::Partial { result, error } => {
            format!("Partial: {} ({})", file_name(result), error_line(error))
        }
    }
}

/// Line of the Details view: `<program>: found <version>, supported
/// <version>`; `not found` or `version unknown` instead of `found ...`.
pub fn details_line(status: &Status) -> String {
    let found = match (status.state, &status.found) {
        (CompatState::NotFound, _) => "not found".to_string(),
        (_, Some(found)) => format!("found {found}"),
        (_, None) => "version unknown".to_string(),
    };
    format!(
        "{}: {found}, supported {}",
        status.program, status.supported
    )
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
