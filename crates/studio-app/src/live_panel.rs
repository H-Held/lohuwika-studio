// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! "Live" panel (studio#022): starts a Monte Carlo analysis of the selected
//! case or attaches to a running stream, and shows per measurement a
//! histogram and its statistics, the yield and the 10 worst runs. A stream of
//! `lohuwika live` adds a table per layout check (studio#041). Stream,
//! state and update limit live in `studio_core::LiveSession`.

use std::path::{Path, PathBuf};
use std::time::Instant;

use eframe::egui;
use studio_core::{
    DEFAULT_RUNS, LayoutCheck, LiveEngine, LiveSession, LiveStatus, MAX_RUNS, MeasStats, NO_RUNS,
    stats_line, worst_line,
};

use crate::{WaveformPanel, error_label, error_line};

/// Menu bar button that opens and closes the panel.
pub const LIVE_BUTTON: &str = "Live";

/// Heading of the panel.
pub const LIVE_HEADING: &str = "Live Monte Carlo";

pub const RUNS_LABEL: &str = "Runs";
pub const START_MC: &str = "Start Monte Carlo";
pub const PORT_LABEL: &str = "Port";
pub const ATTACH: &str = "Attach";
pub const STOP_STREAM: &str = "Stop stream";
pub const WORST_HEADING: &str = "Worst runs";

/// Text before the first statistics line.
pub const WAITING_FIRST: &str = "Waiting for the first run...";

/// Heading of the layout tables.
pub const LAYOUT_HEADING: &str = "Layout checks";

/// First cell of a highlighted row: colour alone is no mark for everybody.
pub const NEW_MARK: &str = "new";

/// Text below a check without changed values.
pub const NO_CHANGES: &str = "no changes";

/// Most rows of one table.
pub const MAX_CHANGES: usize = 100;

/// Hover text of a disabled start button: no case selected.
pub const SELECT_CASE: &str = "Select a case first";

/// Hover text of a disabled start button: an analysis or an attached stream
/// runs (studio#044).
pub const STREAM_RUNNING: &str = "A Monte Carlo stream is running. Stop it first";

/// Hover text of a disabled start button when the engine blocks runs but
/// gives no message (studio#044).
pub const ENGINE_BLOCKED: &str = "The LoHuWiKa engine cannot run";

/// Hover text of a worst run that cannot be opened.
pub const WAVEFORM_NEEDS_START: &str =
    "Waveforms need an analysis started in Studio (netlist and seed)";

/// Why "Start Monte Carlo" is disabled, as its hover text; `None` when it is
/// enabled (studio#044). `engine_block`: the engine message when the engine
/// blocks runs (studio#007). Order: no case, running stream, engine. With no
/// case the case comes first, because the status bar already shows the
/// engine message.
pub fn start_hover_text(
    case_selected: bool,
    running: bool,
    engine_block: Option<&str>,
) -> Option<&str> {
    if !case_selected {
        Some(SELECT_CASE)
    } else if running {
        Some(STREAM_RUNNING)
    } else {
        engine_block
    }
}

/// Height of one histogram.
const HISTOGRAM_HEIGHT: f32 = 48.0;

/// The panel (right) and its stream.
pub struct LivePanel {
    open: bool,
    session: LiveSession,
    runs: u32,
    port: u16,
}

impl LivePanel {
    pub fn new(engine: Box<dyn LiveEngine>) -> Self {
        Self {
            open: false,
            session: LiveSession::new(engine),
            runs: DEFAULT_RUNS,
            port: 9000,
        }
    }

    /// Replaces the engine (tests: a fake). Clears the stream.
    pub fn set_engine(&mut self, engine: Box<dyn LiveEngine>) {
        self.session = LiveSession::new(engine);
    }

    pub fn set_lohuwika_path(&mut self, path: Option<PathBuf>) {
        self.session.set_engine_setting(path);
    }

    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub const fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub const fn session(&self) -> &LiveSession {
        &self.session
    }

    pub const fn session_mut(&mut self) -> &mut LiveSession {
        &mut self.session
    }

    /// Status line: `Idle`, `Running: 120 of 1000 runs`, `Finished: ...`,
    /// `Stopped` or the error line.
    pub fn status(&self) -> String {
        let progress = self.session.shown().progress_text();
        match self.session.status() {
            LiveStatus::Idle => "Idle".to_string(),
            LiveStatus::Running => format!("Running: {progress}"),
            LiveStatus::Finished => format!("Finished: {progress}"),
            LiveStatus::Stopped => format!("Stopped: {progress}"),
            LiveStatus::Failed(error) => error_line(error),
        }
    }

    /// Reads the stream; once per frame, also while the panel is closed.
    pub fn update(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        self.session.poll(now);
        if let Some(wait) = self.session.repaint_after(now) {
            ctx.request_repaint_after(wait);
        }
    }

    /// Draws the panel when open. `case`: the selected netlist; `results`:
    /// the results folder of the project; `engine_block`: the engine message
    /// when the engine cannot run.
    /// A finished rerun opens in `waveform`.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        case: Option<&Path>,
        results: Option<&Path>,
        engine_block: Option<&str>,
        waveform: &mut WaveformPanel,
    ) {
        if let Some(file) = self.session.take_opened() {
            waveform.open(&file);
        }
        if !self.open {
            return;
        }
        egui::Panel::right("live")
            .resizable(true)
            .default_size(360.0)
            .show(ui, |ui| self.contents(ui, case, results, engine_block));
    }

    fn contents(
        &mut self,
        ui: &mut egui::Ui,
        case: Option<&Path>,
        results: Option<&Path>,
        engine_block: Option<&str>,
    ) {
        ui.heading(LIVE_HEADING);
        let running = self.session.is_running();
        ui.horizontal(|ui| {
            let label = ui.label(RUNS_LABEL);
            ui.add(egui::DragValue::new(&mut self.runs).range(1..=MAX_RUNS))
                .labelled_by(label.id);
            let target = case.zip(results);
            let why_not = start_hover_text(target.is_some(), running, engine_block);
            let start = ui.add_enabled(why_not.is_none(), egui::Button::new(START_MC));
            let start = match why_not {
                Some(text) => start.on_disabled_hover_text(text),
                None => start,
            };
            if start.clicked()
                && let Some((case, results)) = target
            {
                self.session.start(case, self.runs, results);
            }
        });
        ui.horizontal(|ui| {
            let label = ui.label(PORT_LABEL);
            ui.add(egui::DragValue::new(&mut self.port).range(1..=u16::MAX))
                .labelled_by(label.id);
            if ui
                .add_enabled(!running, egui::Button::new(ATTACH))
                .clicked()
            {
                self.session.attach(self.port);
            }
            if ui
                .add_enabled(running, egui::Button::new(STOP_STREAM))
                .clicked()
            {
                self.session.stop();
            }
        });
        if let LiveStatus::Failed(error) = self.session.status() {
            error_label(ui, error);
        } else {
            ui.label(self.status());
        }
        for problem in &self.session.shown().problems {
            ui.colored_label(ui.visuals().error_fg_color, problem.status_line());
        }
        ui.separator();
        egui::ScrollArea::vertical()
            .id_salt("live_results")
            .show(ui, |ui| {
                self.layout(ui);
                self.results(ui);
            });
    }

    /// One table per layout check.
    fn layout(&self, ui: &mut egui::Ui) {
        let shown = self.session.shown();
        if shown.layout.is_empty() {
            return;
        }
        let now = Instant::now();
        ui.label(LAYOUT_HEADING);
        for row in &shown.layout {
            ui.strong(&row.check);
            ui.label(&row.summary);
            if row.board_rev != shown.board_rev
                && let Some(rev) = row.board_rev
            {
                ui.weak(format!("of board state {rev}"));
            }
            changes(
                ui,
                row,
                self.session.highlight_left(&row.check, now).is_some(),
            );
        }
        ui.separator();
    }

    fn results(&mut self, ui: &mut egui::Ui) {
        if self.session.status() == &LiveStatus::Idle {
            return;
        }
        let shown = self.session.shown();
        if self.session.state().unsupported().is_some() {
            return;
        }
        if shown.stats.is_none() && shown.board_rev.is_some() {
            // `lohuwika live` without a netlist has no runs.
            return;
        }
        if shown.stats.is_none() && self.session.is_running() {
            ui.weak(WAITING_FIRST);
            return;
        }
        if shown.no_runs() {
            ui.label(NO_RUNS);
            return;
        }
        let Some(stats) = shown.stats.as_ref() else {
            return;
        };
        let part = stats.yield_part;
        #[allow(clippy::cast_possible_truncation)] // 0 to 1: f32 is precise enough for a bar.
        let bar = egui::ProgressBar::new(part.unwrap_or(0.0) as f32).text(shown.yield_text());
        ui.add(bar);
        let can_open = self.session.can_open_runs();
        let rerun = self.session.rerun_running();
        let mut open = None;
        for meas in &stats.meas {
            ui.label(format!("{}: {}", meas.name, stats_line(meas)));
            histogram(ui, meas);
        }
        ui.separator();
        ui.label(WORST_HEADING);
        for worst in shown.worst() {
            if ui
                .add_enabled(can_open && !rerun, egui::Button::new(worst_line(worst)))
                .on_disabled_hover_text(WAVEFORM_NEEDS_START)
                .clicked()
            {
                open = Some(worst.run);
            }
        }
        if let Some(run) = open {
            self.session.open_run(run);
        }
        if self.session.rerun_running() {
            ui.weak("Running the run again for its waveform...");
        }
        if let Some(error) = self.session.rerun_error() {
            error_label(ui, error);
        }
    }
}

/// Table of the changed values of one check.
fn changes(ui: &mut egui::Ui, row: &LayoutCheck, highlight: bool) {
    if row.changed.is_empty() {
        ui.weak(NO_CHANGES);
        return;
    }
    egui::Grid::new(("live_layout", &row.check))
        .num_columns(6)
        .show(ui, |ui| {
            for title in ["", "Entry", "Value", "Before", "After", "Trend"] {
                ui.weak(title);
            }
            ui.end_row();
            for change in row.changed.iter().take(MAX_CHANGES) {
                let mark = if highlight { NEW_MARK } else { "" };
                for cell in [
                    mark,
                    &change.name,
                    &change.key,
                    &change.before,
                    &change.after,
                    &change.trend,
                ] {
                    let mut text = egui::RichText::new(cell);
                    if highlight {
                        let selection = ui.visuals().selection;
                        text = text
                            .background_color(selection.bg_fill)
                            .color(selection.stroke.color);
                    }
                    ui.label(text);
                }
                ui.end_row();
            }
        });
    if let Some(more) = row.changed.len().checked_sub(MAX_CHANGES)
        && more > 0
    {
        ui.weak(format!("and {more} more"));
    }
}

/// 20 bars of the counts of `meas`, highest bar at full height.
fn histogram(ui: &mut egui::Ui, meas: &MeasStats) {
    let width = ui.available_width().max(40.0);
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(width, HISTOGRAM_HEIGHT), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_stroke(
        rect,
        0.0,
        ui.visuals().widgets.noninteractive.bg_stroke,
        egui::StrokeKind::Inside,
    );
    let most = meas.counts.iter().copied().max().unwrap_or(0);
    if most == 0 {
        return;
    }
    #[allow(clippy::cast_precision_loss)] // bar sizes in pixels
    let (bins, most) = (meas.counts.len() as f32, most as f32);
    let bar_width = rect.width() / bins;
    let color = ui.visuals().selection.bg_fill;
    for (k, count) in meas.counts.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // bar sizes in pixels
        let (k, count) = (k as f32, *count as f32);
        let height = rect.height() * count / most;
        let left = rect.left() + k * bar_width;
        let bar = egui::Rect::from_min_max(
            egui::pos2(left + 1.0, rect.bottom() - height),
            egui::pos2(left + bar_width - 1.0, rect.bottom()),
        );
        painter.rect_filled(bar, 0.0, color);
    }
}
