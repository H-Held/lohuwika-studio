// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! "Report" panel (studio#021): checklist of all checks grouped by source,
//! select all/none, search, "Export PDF", "Open", "Auto-regenerate". Listing,
//! selection and the processes live in `studio_core::ReportSession`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui;
use studio_core::{
    Error, ExportState, ListState, RUN_FIRST, ReportEngine, ReportSession, SELECT_ONE, WatchState,
    group_by_source, matches_search, open_with_system,
};

use crate::error_label;

/// Menu bar button that opens and closes the panel.
pub const REPORT_BUTTON: &str = "Report";

/// Heading of the panel.
pub const REPORT_HEADING: &str = "PDF report";

pub const REFRESH_CHECKS: &str = "Refresh";
pub const SELECT_ALL: &str = "Select all";
pub const SELECT_NONE: &str = "Select none";
pub const SEARCH_CHECKS: &str = "Search";
pub const EXPORT_PDF: &str = "Export PDF";
pub const OPEN_PDF: &str = "Open";
pub const AUTO_REGENERATE: &str = "Auto-regenerate";

/// Text while `--list-checks` runs.
pub const READING_CHECKS: &str = "Reading checks...";

/// How often the window redraws while a report process runs.
const REPORT_REPAINT: Duration = Duration::from_millis(100);

/// Opens a PDF with the system viewer (tests: a fake).
pub trait PdfOpener {
    fn open(&mut self, pdf: &Path) -> Result<(), Error>;
}

/// The system viewer.
pub struct SystemOpener;

impl PdfOpener for SystemOpener {
    fn open(&mut self, pdf: &Path) -> Result<(), Error> {
        open_with_system(pdf)
    }
}

/// The panel (right) and the report of the open project.
pub struct ReportPanel {
    open: bool,
    session: ReportSession,
    search: String,
    opener: Box<dyn PdfOpener>,
    open_error: Option<Error>,
    /// Result of the last finished run that was handled.
    last_run: Option<PathBuf>,
}

impl ReportPanel {
    pub fn new(engine: Box<dyn ReportEngine>) -> Self {
        Self {
            open: false,
            session: ReportSession::new(engine),
            search: String::new(),
            opener: Box::new(SystemOpener),
            open_error: None,
            last_run: None,
        }
    }

    /// Replaces the engine (tests: a fake). Clears the list.
    pub fn set_engine(&mut self, engine: Box<dyn ReportEngine>) {
        self.session = ReportSession::new(engine);
    }

    /// Replaces the viewer of "Open" (tests: a fake).
    pub fn set_opener(&mut self, opener: Box<dyn PdfOpener>) {
        self.opener = opener;
    }

    pub fn set_lohuwika_path(&mut self, path: Option<PathBuf>) {
        self.session.set_engine_setting(path);
    }

    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub const fn session(&self) -> &ReportSession {
        &self.session
    }

    pub fn session_mut(&mut self) -> &mut ReportSession {
        &mut self.session
    }

    /// Opens (reading the checks again) or closes the panel. Closing does
    /// not stop "Auto-regenerate".
    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open {
            self.session.refresh();
        }
    }

    /// Follows the open project and takes the process output; once per
    /// frame. `finished_run`: result of a finished run, if any.
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        project: Option<(&Path, &str)>,
        finished_run: Option<&Path>,
    ) {
        if self.session.project_dir() != project.map(|(dir, _)| dir) {
            self.session.load(project);
            self.open_error = None;
            if self.open {
                self.session.refresh();
            }
        }
        if let Some(result) = finished_run
            && self.last_run.as_deref() != Some(result)
        {
            self.last_run = Some(result.to_path_buf());
            self.session.after_run();
        }
        self.session.poll();
        if self.session.is_busy() {
            ctx.request_repaint_after(REPORT_REPAINT);
        }
    }

    /// Names of the checks the search shows.
    pub fn shown(&self) -> Vec<String> {
        self.session
            .checks()
            .iter()
            .filter(|c| matches_search(&c.name, &self.search))
            .map(|c| c.name.clone())
            .collect()
    }

    /// Status line of the export or the watch (R3, R4); empty when none.
    pub fn status(&self) -> String {
        if let WatchState::On { last } = self.session.watch_state() {
            return last
                .clone()
                .unwrap_or_else(|| "Auto-regenerate: waiting for the first report".to_string());
        }
        match self.session.export_state() {
            ExportState::Running => "Exporting...".to_string(),
            ExportState::Done { line } => line.clone(),
            _ => String::new(),
        }
    }

    /// Draws the panel (right) when open.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        if !self.open {
            return;
        }
        egui::Panel::right("report")
            .resizable(true)
            .default_size(360.0)
            .show(ui, |ui| self.contents(ui));
    }

    fn contents(&mut self, ui: &mut egui::Ui) {
        ui.heading(REPORT_HEADING);
        if self.session.project_dir().is_none() {
            ui.weak("Open a project first");
            return;
        }
        let ready = self.session.list_state() == &ListState::Ready;
        ui.horizontal(|ui| {
            if ui.button(REFRESH_CHECKS).clicked() {
                self.session.refresh();
            }
            if ui
                .add_enabled(ready, egui::Button::new(SELECT_ALL))
                .clicked()
            {
                let shown = self.shown();
                self.session.set_selected(&shown, true);
            }
            if ui
                .add_enabled(ready, egui::Button::new(SELECT_NONE))
                .clicked()
            {
                let shown = self.shown();
                self.session.set_selected(&shown, false);
            }
        });
        ui.horizontal(|ui| {
            let label = ui.label(SEARCH_CHECKS);
            ui.text_edit_singleline(&mut self.search)
                .labelled_by(label.id);
        });
        match self.session.list_state() {
            ListState::Reading => {
                ui.weak(READING_CHECKS);
            }
            ListState::NoResults => {
                ui.label(RUN_FIRST);
            }
            ListState::Failed(error) => error_label(ui, error),
            ListState::Empty | ListState::Ready => {}
        }
        if let Some(error) = self.session.file_error() {
            error_label(ui, error);
        }
        if ready && self.session.selected_count() == 0 {
            ui.label(SELECT_ONE);
        }
        self.actions(ui);
        let status = self.status();
        if !status.is_empty() {
            ui.label(status);
        }
        let problem = match (self.session.export_state(), self.session.watch_state()) {
            (_, WatchState::NoResults) | (ExportState::NoResults, _) => Some(None),
            (_, WatchState::Failed(error)) | (ExportState::Failed(error), _) => {
                Some(Some(error.clone()))
            }
            _ => None,
        };
        match problem {
            Some(None) => {
                ui.label(RUN_FIRST);
            }
            Some(Some(error)) => error_label(ui, &error),
            None => {}
        }
        if let Some(error) = &self.open_error {
            error_label(ui, error);
        }
        ui.separator();
        self.checklist(ui);
    }

    fn actions(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.session.can_export(), egui::Button::new(EXPORT_PDF))
                .clicked()
            {
                self.session.export();
            }
            let pdf = self.session.pdf().filter(|p| p.is_file());
            if ui
                .add_enabled(pdf.is_some(), egui::Button::new(OPEN_PDF))
                .clicked()
                && let Some(pdf) = pdf
            {
                self.open_error = self.opener.open(&pdf).err();
            }
            let mut watching = self.session.is_watching();
            let can = watching || self.session.can_watch();
            if ui
                .add_enabled(can, egui::Checkbox::new(&mut watching, AUTO_REGENERATE))
                .changed()
            {
                self.session.set_watch(watching);
            }
        });
    }

    fn checklist(&mut self, ui: &mut egui::Ui) {
        let groups = group_by_source(self.session.checks());
        let mut change: Option<(String, bool)> = None;
        egui::ScrollArea::vertical()
            .id_salt("report_checks")
            .show(ui, |ui| {
                for (source, names) in groups {
                    let shown: Vec<&String> = names
                        .iter()
                        .filter(|n| matches_search(n, &self.search))
                        .collect();
                    if shown.is_empty() {
                        continue;
                    }
                    let title = if source.is_empty() {
                        "(no source)".to_string()
                    } else {
                        source.clone()
                    };
                    egui::CollapsingHeader::new(title)
                        .id_salt(("report_source", &source))
                        .default_open(true)
                        .show(ui, |ui| {
                            for name in shown {
                                let mut on = self.session.is_selected(name);
                                if ui.checkbox(&mut on, name.as_str()).changed() {
                                    change = Some((name.clone(), on));
                                }
                            }
                        });
                }
            });
        if let Some((name, on)) = change {
            self.session.set_selected(&[name], on);
        }
    }
}
