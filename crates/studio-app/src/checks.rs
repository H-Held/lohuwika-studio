// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! "Checks" pane (studio#014): measurements and PASS/FAIL of the check report
//! next to the curves, summary in a status bar. Reading the report and the
//! measurement times lives in `studio_core`.

use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui;
use studio_core::{
    Error, Measurement, RunReport, Verdict, format_value, measure_times, read_report, report_path,
};

use crate::WaveformPanel;
use crate::error_label;

/// Heading of the pane.
pub const CHECKS_HEADING: &str = "Checks";

/// Hover text of a measurement without a time (report 1.0).
pub const NO_TIME: &str = "no time for this measurement; click does not move the cursor";

/// Hover text of a measurement with `time` `null` (report 1.1, studio#031).
pub const NO_TIME_REPORT: &str = "LoHuWiKa gives no single time for this measurement (window function or undefined value); click does not move the cursor";

/// Text of an undefined value.
pub const UNDEFINED: &str = "undefined";

/// Text colour of PASS.
pub const PASS_COLOR: egui::Color32 = egui::Color32::from_rgb(0, 150, 60);

/// Colour of the `result` column: PASS green, FAIL in the error colour, `-` weak.
pub fn verdict_color(verdict: Verdict, visuals: &egui::Visuals) -> egui::Color32 {
    match verdict {
        Verdict::Pass => PASS_COLOR,
        Verdict::Fail => visuals.error_fg_color,
        Verdict::Unchecked => visuals.weak_text_color(),
    }
}

/// Value with 6 significant digits, as the table of `lohuwika run`.
pub fn short_value(value: Option<f64>) -> String {
    value.map_or_else(|| UNDEFINED.to_string(), |v| significant(v, 6))
}

/// `v` rounded to `digits` significant digits (at least 1), shown with
/// `format_value`.
pub(crate) fn significant(v: f64, digits: usize) -> String {
    let decimals = digits.saturating_sub(1);
    format_value(format!("{v:.decimals$e}").parse().unwrap_or(v))
}

/// Check report of the shown result.
#[derive(Default)]
pub struct ChecksPanel {
    /// Result CSV the pane belongs to.
    result: Option<PathBuf>,
    /// Result of the last finished run that was loaded.
    run_result: Option<PathBuf>,
    report: Option<RunReport>,
    error: Option<Error>,
    /// `(name, time)` of measurements with a time (R3). Report 1.1: from
    /// `time`; 1.0: `find at=` of the netlist.
    times: Vec<(String, f64)>,
}

impl ChecksPanel {
    /// After a finished run: loads `report` once per result. A missing or bad
    /// report is shown as error (`STU120`, `STU121`). `report` `None`: the
    /// runner asked for none.
    pub fn after_run(&mut self, result: &Path, report: Option<&Path>, case: Option<&Path>) {
        if self.run_result.as_deref() == Some(result) {
            return;
        }
        self.run_result = Some(result.to_path_buf());
        match report {
            Some(report) => self.load(result, report, case),
            None => self.open_for(result),
        }
    }

    /// For a result opened from the list or "Open result": its report
    /// `<stem>.json` if there is one, else no pane.
    pub fn open_for(&mut self, result: &Path) {
        let report = report_path(result);
        if report.is_file() {
            self.load(result, &report, None);
        } else {
            self.clear();
            self.result = Some(result.to_path_buf());
        }
    }

    /// Follows the waveform panel: another file there, other report here.
    pub fn follow(&mut self, shown: Option<&Path>) {
        match shown {
            None => self.clear(),
            Some(file) if self.result.as_deref() != Some(file) => self.open_for(file),
            Some(_) => {}
        }
    }

    fn load(&mut self, result: &Path, report: &Path, case: Option<&Path>) {
        self.clear();
        self.result = Some(result.to_path_buf());
        match read_report(report) {
            Ok(loaded) => {
                self.times = if loaded.has_times() {
                    // studio#031 R3: LoHuWiKa's times; no netlist lookup.
                    loaded
                        .measurements
                        .iter()
                        .filter_map(|m| Some((m.name.clone(), m.time?)))
                        .collect()
                } else {
                    let netlist =
                        case.map_or_else(|| netlist_path(report, &loaded), Path::to_path_buf);
                    fs::read_to_string(netlist)
                        .map(|text| measure_times(&text))
                        .unwrap_or_default()
                };
                self.report = Some(loaded);
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn clear(&mut self) {
        self.result = None;
        self.report = None;
        self.error = None;
        self.times.clear();
    }

    pub const fn report(&self) -> Option<&RunReport> {
        self.report.as_ref()
    }

    /// `STU120` or `STU121` of the shown report.
    pub const fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// Time of measurement `name` (R3), if it has one.
    pub fn time_of(&self, name: &str) -> Option<f64> {
        self.times
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, t)| *t)
    }

    /// Status bar text (R2): `<passed>/<total> checks passed`; `None` without
    /// report or without measurements.
    pub fn summary(&self) -> Option<String> {
        self.report
            .as_ref()
            .filter(|r| !r.measurements.is_empty())
            .map(RunReport::summary)
    }

    /// Whether the pane is shown: a report with measurements or errors, or a
    /// reading error.
    pub fn is_open(&self) -> bool {
        self.error.is_some()
            || self
                .report
                .as_ref()
                .is_some_and(|r| !r.measurements.is_empty() || !r.errors.is_empty())
    }

    /// Draws the status bar and the pane (right). Call before the waveform
    /// panel; a click on a measurement with a time sets cursor 1 there and
    /// moves the view to it if needed ([`WaveformPanel::cursor_to`]).
    pub fn show(&mut self, ui: &mut egui::Ui, waveform: &mut WaveformPanel) {
        if let Some(summary) = self.summary() {
            egui::Panel::bottom("checks_status").show(ui, |ui| {
                ui.label(summary);
            });
        }
        if !self.is_open() {
            return;
        }
        let mut cursor = None;
        egui::Panel::right("checks")
            .resizable(true)
            .default_size(360.0)
            .show(ui, |ui| {
                ui.heading(CHECKS_HEADING);
                if let Some(error) = &self.error {
                    error_label(ui, error);
                }
                if let Some(report) = &self.report {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        cursor = self.table(ui, report);
                        for (code, message) in &report.errors {
                            ui.colored_label(
                                ui.visuals().error_fg_color,
                                format!("error {code}: {message}"),
                            );
                        }
                    });
                }
            });
        if let Some(t) = cursor {
            waveform.cursor_to(t);
        }
    }

    /// Table `name | value | unit | min | max | result`; the time of a
    /// clicked measurement.
    fn table(&self, ui: &mut egui::Ui, report: &RunReport) -> Option<f64> {
        let mut clicked = None;
        egui::Grid::new("checks_table")
            .striped(true)
            .show(ui, |ui| {
                for head in ["name", "value", "unit", "min", "max", "result"] {
                    ui.strong(head);
                }
                ui.end_row();
                for m in &report.measurements {
                    if let Some(t) = self.time_of(&m.name) {
                        if ui
                            .link(&m.name)
                            .on_hover_text(format!("cursor 1 to {} s", format_value(t)))
                            .clicked()
                        {
                            clicked = Some(t);
                        }
                    } else {
                        let why = if report.has_times() {
                            NO_TIME_REPORT
                        } else {
                            NO_TIME
                        };
                        ui.label(&m.name).on_hover_text(why);
                    }
                    row(ui, m);
                    ui.end_row();
                }
            });
        clicked
    }
}

fn row(ui: &mut egui::Ui, m: &Measurement) {
    let limit = |v: Option<f64>| v.map_or_else(|| "-".to_string(), format_value);
    ui.label(short_value(m.value));
    ui.label(&m.unit);
    ui.label(limit(m.min));
    ui.label(limit(m.max));
    let color = verdict_color(m.verdict, ui.visuals());
    ui.colored_label(color, m.verdict.as_str());
}

/// Netlist named in the report; relative paths from the report's folder.
fn netlist_path(report: &Path, loaded: &RunReport) -> PathBuf {
    let netlist = Path::new(&loaded.netlist);
    if netlist.is_absolute() {
        netlist.to_path_buf()
    } else {
        report
            .parent()
            .map_or_else(|| netlist.to_path_buf(), |dir| dir.join(netlist))
    }
}
