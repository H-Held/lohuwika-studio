// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! "Tests" panel (studio#019): the `[[tests]]` of the project, Run all, Run
//! selected, Stop, results table; a click on a failing row opens the
//! waveform at the failing time. Listing and running live in
//! `studio_core::TestSession`.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use eframe::egui;
use studio_core::{NO_TESTS, TestEngine, TestRow, TestSession, TestStatus, format_value};

use crate::{PASS_COLOR, WaveformPanel, error_label, short_value};

/// Menu bar button that opens and closes the panel.
pub const TESTS_BUTTON: &str = "Tests";

/// Heading of the panel.
pub const TESTS_HEADING: &str = "Project tests";

pub const RUN_ALL: &str = "Run all";
pub const RUN_SELECTED: &str = "Run selected";
pub const STOP_TESTS: &str = "Stop tests";

/// Column headings of the results table.
pub const TEST_COLUMNS: [&str; 5] = ["name", "status", "duration", "failing check", "value"];

/// Hover text of a failing row with a time.
pub const OPEN_AT_FAILURE: &str = "open the waveform at the failing time";

/// How often the window redraws while tests run.
const TEST_REPAINT: Duration = Duration::from_millis(100);

/// The panel (left) and the test session of the open project.
pub struct TestsPanel {
    open: bool,
    session: TestSession,
    selected: BTreeSet<usize>,
}

impl TestsPanel {
    pub fn new(engine: Box<dyn TestEngine>) -> Self {
        Self {
            open: false,
            session: TestSession::new(engine),
            selected: BTreeSet::new(),
        }
    }

    /// Replaces the engine (tests: a fake). Clears the list.
    pub fn set_engine(&mut self, engine: Box<dyn TestEngine>) {
        self.session = TestSession::new(engine);
        self.selected.clear();
    }

    pub fn set_lohuwika_path(&mut self, path: Option<std::path::PathBuf>) {
        self.session.set_engine_setting(path);
    }

    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Opens (reading the tests again) or closes the panel.
    pub fn toggle(&mut self, project_dir: Option<&Path>) {
        self.open = !self.open;
        if self.open && !self.session.is_running() {
            self.load(project_dir);
        }
    }

    fn load(&mut self, project_dir: Option<&Path>) {
        self.session.load(project_dir);
        self.selected.clear();
    }

    pub const fn session(&self) -> &TestSession {
        &self.session
    }

    /// Selected rows.
    pub const fn selected(&self) -> &BTreeSet<usize> {
        &self.selected
    }

    /// Follows the open project: another project stops the tests of the old
    /// one and lists its own. Then updates the running tests. Once per frame.
    pub fn update(&mut self, ctx: &egui::Context, project_dir: Option<&Path>) {
        if self.session.project() != project_dir {
            self.load(project_dir);
        }
        self.session.poll();
        if self.session.is_running() {
            ctx.request_repaint_after(TEST_REPAINT);
        }
    }

    /// Draws the panel (left) when open. Call before the waveform panel.
    pub fn show(&mut self, ui: &mut egui::Ui, waveform: &mut WaveformPanel) {
        if !self.open {
            return;
        }
        egui::Panel::left("tests")
            .resizable(true)
            .default_size(520.0)
            .show(ui, |ui| self.contents(ui, waveform));
    }

    fn contents(&mut self, ui: &mut egui::Ui, waveform: &mut WaveformPanel) {
        ui.heading(TESTS_HEADING);
        let running = self.session.is_running();
        let has_rows = !self.session.rows().is_empty();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!running && has_rows, egui::Button::new(RUN_ALL))
                .clicked()
            {
                // Picks up edits of the project file since the panel opened.
                let project = self.session.project().map(Path::to_path_buf);
                self.load(project.as_deref());
                self.session.run_all();
            }
            let can_selected = !running && !self.selected.is_empty();
            if ui
                .add_enabled(can_selected, egui::Button::new(RUN_SELECTED))
                .clicked()
            {
                let rows: Vec<usize> = self.selected.iter().copied().collect();
                self.session.run(&rows);
            }
            if ui
                .add_enabled(running, egui::Button::new(STOP_TESTS))
                .clicked()
            {
                self.session.stop();
            }
        });
        if let Some(error) = self.session.error() {
            error_label(ui, error);
        } else if !has_rows {
            ui.label(NO_TESTS);
        }
        if !has_rows {
            return;
        }
        let mut clicked = None;
        egui::ScrollArea::vertical()
            .id_salt("tests")
            .show(ui, |ui| {
                egui::Grid::new("tests_table").striped(true).show(ui, |ui| {
                    for head in TEST_COLUMNS {
                        ui.strong(head);
                    }
                    ui.end_row();
                    for (i, row) in self.session.rows().iter().enumerate() {
                        let mut name =
                            ui.selectable_label(self.selected.contains(&i), &row.test.name);
                        if row.failing_time().is_some() {
                            name = name.on_hover_text(OPEN_AT_FAILURE);
                        }
                        if name.clicked() {
                            let add = ui.input(|input| input.modifiers.command);
                            clicked = Some((i, add));
                        }
                        cells(ui, row);
                        ui.end_row();
                    }
                });
            });
        if let Some((i, add)) = clicked {
            self.click(i, add, waveform);
        }
    }

    /// Click on row `i` (R3): selects it (`add`: Ctrl/Cmd adds or removes);
    /// a failing row with a time opens the waveform there.
    pub fn click(&mut self, i: usize, add: bool, waveform: &mut WaveformPanel) {
        if add {
            if !self.selected.remove(&i) {
                self.selected.insert(i);
            }
        } else {
            self.selected = BTreeSet::from([i]);
        }
        if let Some(row) = self.session.rows().get(i)
            && let Some((result, time)) = row.failing_time()
        {
            waveform.focus(result, time, &row.signals());
        }
    }
}

/// Status, duration, failing check (or error text) and value of a row.
fn cells(ui: &mut egui::Ui, row: &TestRow) {
    let color = match row.status {
        TestStatus::Pass => PASS_COLOR,
        TestStatus::Fail | TestStatus::Error => ui.visuals().error_fg_color,
        TestStatus::NotRun | TestStatus::Stopped => ui.visuals().weak_text_color(),
        TestStatus::Queued | TestStatus::Running => ui.visuals().text_color(),
    };
    ui.colored_label(color, row.status.as_str());
    ui.label(row.duration.map_or_else(|| "-".to_string(), duration_text));
    match (&row.failure, &row.detail) {
        (Some(failure), _) => {
            ui.label(&failure.check);
            let unit = if failure.unit.is_empty() {
                String::new()
            } else {
                format!(" {}", failure.unit)
            };
            ui.label(format!("{}{unit}", short_value(failure.value)));
        }
        (None, Some(detail)) => {
            ui.colored_label(ui.visuals().error_fg_color, detail);
            ui.label("-");
        }
        (None, None) => {
            ui.label("-");
            ui.label("-");
        }
    }
}

/// Duration in s with 3 significant digits, e.g. `0.012 s`.
pub fn duration_text(duration: Duration) -> String {
    let s = duration.as_secs_f64();
    format!(
        "{} s",
        format_value(format!("{s:.2e}").parse().unwrap_or(s))
    )
}
