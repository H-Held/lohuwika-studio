// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Waveform viewer (studio#008): oscilloscope view of a result CSV. Reading,
//! decimation, zoom and cursor logic live in `studio_core`; this file draws.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use studio_core::{
    Error, FileChooser, NO_DATA, PinEvents, RESULT_EXTENSION, TimeView, Waveform, format_value,
    nice_ticks, read_events, read_result, si_label, si_value, with_unit, write_png,
};

use crate::error_label;
use crate::pins_view::PinsView;
use crate::screenshot::clamp_px;

/// Button that opens a result file.
pub const OPEN_RESULT: &str = "Open result";
/// Title of the file dialog of [`OPEN_RESULT`].
pub const OPEN_RESULT_TITLE: &str = "Open a result CSV";
pub const FIT_ALL: &str = "Fit all";
pub const EXPORT_PNG: &str = "Export PNG";
/// Title of the save dialog of [`EXPORT_PNG`].
pub const EXPORT_TITLE: &str = "Export view as PNG";
pub const CLOSE_RESULT: &str = "Close result";
/// Labels of the cursor time fields.
pub const CURSOR_LABELS: [&str; 2] = ["Cursor 1 time (s)", "Cursor 2 time (s)"];
/// Text when no signal is on.
pub const NO_SIGNAL: &str = "no signal selected";
/// Text of a cursor value outside the data.
pub const NO_VALUE: &str = "-";

/// Part of the whole run shown around a failing time (studio#019).
pub const FOCUS_SPAN: f64 = 0.2;

/// Space for the value axis labels left of the panes.
const AXIS_LEFT: f32 = 70.0;
/// Space for the time axis labels below the panes.
const AXIS_BOTTOM: f32 = 20.0;
const PANE_GAP: f32 = 6.0;
/// Wheel zoom per point of wheel movement.
const WHEEL_ZOOM: f64 = 0.002;
/// Raw samples are drawn as they are up to this many per pixel column;
/// above, min/max per column (R4).
const RAW_PER_COLUMN: usize = 2;

const COLORS: [Color32; 10] = [
    Color32::from_rgb(31, 119, 180),
    Color32::from_rgb(255, 127, 14),
    Color32::from_rgb(44, 160, 44),
    Color32::from_rgb(214, 39, 40),
    Color32::from_rgb(148, 103, 189),
    Color32::from_rgb(140, 86, 75),
    Color32::from_rgb(227, 119, 194),
    Color32::from_rgb(127, 127, 127),
    Color32::from_rgb(188, 189, 34),
    Color32::from_rgb(23, 190, 207),
];
const CURSOR_COLORS: [Color32; 2] = [
    Color32::from_rgb(230, 200, 0),
    Color32::from_rgb(0, 200, 230),
];

/// Save dialog for the PNG export.
pub trait SaveDialog {
    /// Path chosen by the user; `None` when cancelled.
    fn save_file(&mut self, title: &str, folder: Option<&Path>, name: &str) -> Option<PathBuf>;
}

/// Native save dialog of the operating system.
pub struct NativeSaveDialog;

impl SaveDialog for NativeSaveDialog {
    fn save_file(&mut self, title: &str, folder: Option<&Path>, name: &str) -> Option<PathBuf> {
        let mut dialog = rfd::FileDialog::new()
            .set_title(title)
            .set_file_name(name)
            .add_filter("PNG", &["png"]);
        if let Some(folder) = folder {
            dialog = dialog.set_directory(folder);
        }
        dialog.save_file()
    }
}

/// How shown signals are split into stacked panes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneMode {
    /// All signals in one pane.
    Single,
    /// One pane per unit (V, A, ...).
    PerUnit,
    /// One pane per signal.
    PerSignal,
}

impl PaneMode {
    pub const ALL: [Self; 3] = [Self::PerUnit, Self::Single, Self::PerSignal];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Single => "one pane",
            Self::PerUnit => "pane per unit",
            Self::PerSignal => "pane per signal",
        }
    }
}

/// Screenshot image handed over by the screenshot callback.
type Shot = Arc<Mutex<Option<Arc<egui::ColorImage>>>>;

/// The waveform panel at the bottom of the window.
pub struct WaveformPanel {
    file: Option<PathBuf>,
    wave: Option<Waveform>,
    error: Option<Error>,
    shown: Vec<bool>,
    view: Option<TimeView>,
    /// Pins and UART of a firmware run (studio#010).
    pins: PinsView,
    panes: PaneMode,
    cursor_text: [String; 2],
    save: Box<dyn SaveDialog>,
    /// Result of the last finished run that was opened.
    run_result: Option<PathBuf>,
    plot_rect: Option<Rect>,
    /// Time axis labels of the last frame: text and rectangle.
    time_labels: Vec<(String, Rect)>,
    /// Export waiting for its screenshot: target file and view rectangle.
    pending: Option<(PathBuf, Rect)>,
    shot: Shot,
    export_error: Option<Error>,
    exported: Option<PathBuf>,
    /// Time where the zoom box drag started.
    box_start: Option<f64>,
}

impl Default for WaveformPanel {
    fn default() -> Self {
        Self {
            file: None,
            wave: None,
            error: None,
            shown: Vec::new(),
            view: None,
            pins: PinsView::default(),
            panes: PaneMode::PerUnit,
            cursor_text: [String::new(), String::new()],
            save: Box::new(NativeSaveDialog),
            run_result: None,
            plot_rect: None,
            time_labels: Vec::new(),
            pending: None,
            shot: Shot::default(),
            export_error: None,
            exported: None,
            box_start: None,
        }
    }
}

impl WaveformPanel {
    /// Replaces the save dialog of the PNG export (tests: a fixed path).
    pub fn set_save_dialog(&mut self, save: Box<dyn SaveDialog>) {
        self.save = save;
    }

    /// Reads and shows the result `path` (R1), with the pin events of a
    /// firmware run (studio#010). Errors are shown in the panel.
    pub fn open(&mut self, path: &Path) {
        let loaded = read_result(path);
        self.show_waveform(path, loaded.waveform, loaded.error);
        self.pins = read_events(path).map(PinsView::new).unwrap_or_default();
    }

    /// Shows `wave` as the result `file`, with the reading `error` if any.
    pub fn show_waveform(&mut self, file: &Path, wave: Option<Waveform>, error: Option<Error>) {
        self.file = Some(file.to_path_buf());
        self.error = error;
        self.shown = wave
            .as_ref()
            .map(Waveform::default_shown)
            .unwrap_or_default();
        self.view = wave
            .as_ref()
            .and_then(Waveform::span)
            .map(|(first, last)| TimeView::new(first, last));
        self.wave = wave;
        self.pins = PinsView::default();
        self.cursor_text = [String::new(), String::new()];
        self.export_error = None;
        self.exported = None;
        self.pending = None;
        self.box_start = None;
    }

    /// More samples of the shown live curve (studio#012). Signals, panes and
    /// cursors stay. A view that ends at the newest sample follows it, with
    /// its span; the whole curve stays the whole curve.
    pub fn update_live(&mut self, wave: Waveform) {
        if self.shown.len() != wave.signals.len() {
            self.shown = wave.default_shown();
        }
        let new = wave
            .span()
            .map(|(first, last)| TimeView::new(first, last))
            .map(|mut view| {
                let Some(old) = &self.view else { return view };
                for cursor in 0..2 {
                    view.set_cursor(cursor, old.cursor(cursor));
                }
                let ((start, end), full, now) = (old.range(), old.full(), view.full());
                let moved = if end >= full.1 { now.1 - end } else { 0.0 };
                if start > full.0 || end < full.1 {
                    view.zoom_box(start + moved, end + moved);
                }
                view
            });
        self.view = new;
        self.wave = Some(wave);
    }

    /// Opens the result of a finished run once.
    pub fn open_after_run(&mut self, result: &Path) {
        if self.run_result.as_deref() != Some(result) {
            self.run_result = Some(result.to_path_buf());
            self.open(result);
        }
    }

    /// Opens `result` at time `t` (studio#019 R3): cursor 1 at `t`, view
    /// zoomed to [`FOCUS_SPAN`] of the run around it, only `signals` shown
    /// (names without case; none found: the default signals).
    pub fn focus(&mut self, result: &Path, t: f64, signals: &[String]) {
        if self.file.as_deref() != Some(result) {
            self.open(result);
        }
        let Some(wave) = &self.wave else {
            return;
        };
        let wanted: Vec<bool> = wave
            .signals
            .iter()
            .map(|s| signals.iter().any(|p| p.eq_ignore_ascii_case(&s.name)))
            .collect();
        if wanted.contains(&true) {
            self.shown = wanted;
        }
        if let Some(view) = self.view.as_mut() {
            let (first, last) = view.full();
            let half = (last - first) * FOCUS_SPAN / 2.0;
            view.fit_all();
            view.zoom_box(t - half, t + half);
            view.set_cursor(0, Some(t));
        }
    }

    /// Cursor 1 to `t` (studio#014, #038). `t` outside the shown range: the
    /// range moves, same span, with `t` in the middle as far as the full
    /// range allows. Inside: the range stays. Not finite: nothing changes.
    pub fn cursor_to(&mut self, t: f64) {
        let Some(view) = self.view.as_mut() else {
            return;
        };
        if !t.is_finite() {
            return;
        }
        let (start, end) = view.range();
        if t < start || t > end {
            view.pan(t - (start + end) / 2.0);
        }
        view.set_cursor(0, Some(t));
    }

    /// "Open result": the first chosen CSV file.
    pub fn open_dialog(&mut self, chooser: &mut dyn FileChooser) {
        if let Some(path) = chooser
            .pick_files(OPEN_RESULT_TITLE, &[RESULT_EXTENSION])
            .into_iter()
            .next()
        {
            self.open(&path);
        }
    }

    pub fn close(&mut self) {
        let save = std::mem::replace(&mut self.save, Box::new(NativeSaveDialog));
        let run_result = self.run_result.take();
        *self = Self {
            save,
            run_result,
            ..Self::default()
        };
    }

    pub const fn is_open(&self) -> bool {
        self.file.is_some()
    }

    pub fn file(&self) -> Option<&Path> {
        self.file.as_deref()
    }

    pub const fn waveform(&self) -> Option<&Waveform> {
        self.wave.as_ref()
    }

    /// On/off per signal, in column order.
    pub fn shown(&self) -> &[bool] {
        &self.shown
    }

    /// Turns signal `index` on or off, like its checkbox.
    pub fn set_shown(&mut self, index: usize, on: bool) {
        if let Some(slot) = self.shown.get_mut(index) {
            *slot = on;
        }
    }

    pub const fn view(&self) -> Option<&TimeView> {
        self.view.as_ref()
    }

    pub const fn view_mut(&mut self) -> Option<&mut TimeView> {
        self.view.as_mut()
    }

    /// Error of reading the result (`STU070`, `STU071`, `STU073`).
    pub const fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// Pin events of the shown firmware run (studio#010); empty without.
    pub const fn pin_events(&self) -> &PinEvents {
        &self.pins.events
    }

    /// Error of reading the pin events (`STU090` to `STU092`).
    pub const fn events_error(&self) -> Option<&Error> {
        self.pins.error.as_ref()
    }

    /// Digital rows of the last frame: label and rectangle on screen.
    pub fn pin_rows(&self) -> &[(String, Rect)] {
        &self.pins.drawn
    }

    /// Level of each shown pin (`low`, `high`) at cursor 1 and 2.
    pub fn pin_readout(&self) -> Vec<(String, [String; 2])> {
        self.view
            .as_ref()
            .map(|view| self.pins.readout(view, NO_VALUE))
            .unwrap_or_default()
    }

    /// Error of the last PNG export (`STU072`).
    pub const fn export_error(&self) -> Option<&Error> {
        self.export_error.as_ref()
    }

    /// Rectangle of the view (panes with axes) in the last frame.
    pub const fn plot_rect(&self) -> Option<Rect> {
        self.plot_rect
    }

    /// Time axis labels of the last frame: text and rectangle on screen.
    pub fn time_axis_labels(&self) -> &[(String, Rect)] {
        &self.time_labels
    }

    /// Area of the traces inside the view: the view without axis labels.
    pub fn data_rect(&self) -> Option<Rect> {
        self.plot_rect.map(data_area)
    }

    /// Cursor readout per shown signal: name and the text at cursor 1 and 2
    /// (`-` outside the data or without cursor).
    pub fn readout(&self) -> Vec<(String, [String; 2])> {
        let (Some(wave), Some(view)) = (&self.wave, &self.view) else {
            return Vec::new();
        };
        wave.signals
            .iter()
            .enumerate()
            .filter(|(i, _)| self.shown.get(*i).copied().unwrap_or(false))
            .map(|(i, signal)| {
                let text = |c: usize| {
                    view.cursor(c)
                        .and_then(|t| wave.value_at(i, t))
                        .map_or_else(|| NO_VALUE.to_string(), |v| with_unit(v, signal.unit))
                };
                (signal.name.clone(), [text(0), text(1)])
            })
            .collect()
    }

    /// Lines with cursor times, Δt and 1/Δt.
    pub fn cursor_lines(&self) -> Vec<String> {
        let Some(view) = &self.view else {
            return Vec::new();
        };
        let unit = self.wave.as_ref().map_or("", |w| w.time_unit);
        let time = |c: usize| {
            view.cursor(c)
                .map_or_else(|| NO_VALUE.to_string(), |t| with_unit(t, unit))
        };
        let delta = view.delta();
        let freq_unit = if unit == "s" { "Hz" } else { "" };
        vec![
            format!("t1 = {}", time(0)),
            format!("t2 = {}", time(1)),
            format!(
                "Δt = {}",
                delta.map_or_else(|| NO_VALUE.to_string(), |d| with_unit(d, unit))
            ),
            format!(
                "1/Δt = {}",
                delta
                    .filter(|d| *d != 0.0)
                    .map_or_else(|| NO_VALUE.to_string(), |d| si_value(1.0 / d, freq_unit))
            ),
        ]
    }

    /// Draws the panel when a result is open. Call before the central panel.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        if !self.is_open() {
            return;
        }
        self.finish_export(ui.ctx());
        egui::Panel::bottom("waveform")
            .resizable(true)
            .default_size(380.0)
            .min_size(160.0)
            .show(ui, |ui| self.contents(ui));
    }

    fn contents(&mut self, ui: &mut egui::Ui) {
        let name = self
            .file
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let has_data = self.wave.as_ref().is_some_and(|w| !w.is_empty());
        let mut close = false;
        ui.horizontal(|ui| {
            ui.strong(format!("Result: {name}"));
            if ui
                .add_enabled(has_data, egui::Button::new(FIT_ALL))
                .clicked()
                && let Some(view) = self.view.as_mut()
            {
                view.fit_all();
            }
            if ui
                .add_enabled(has_data, egui::Button::new(EXPORT_PNG))
                .clicked()
            {
                self.start_export(ui.ctx());
            }
            egui::ComboBox::from_label("Panes")
                .selected_text(self.panes.label())
                .show_ui(ui, |ui| {
                    for mode in PaneMode::ALL {
                        ui.selectable_value(&mut self.panes, mode, mode.label());
                    }
                });
            close = ui.button(CLOSE_RESULT).clicked();
        });
        if close {
            self.close();
            return;
        }
        if let Some(error) = &self.error {
            error_label(ui, error);
        }
        if let Some(error) = &self.pins.error {
            error_label(ui, error);
        }
        if let Some(error) = &self.export_error {
            error_label(ui, error);
        }
        if let Some(path) = &self.exported {
            ui.label(format!("Exported {}", path.display()));
        }
        if !self.pins.events.lines.is_empty() {
            let cursor = self.view.as_ref().and_then(|view| view.cursor(0));
            let clicked = egui::Panel::bottom("waveform_uart")
                .resizable(true)
                .default_size(100.0)
                .show(ui, |ui| self.pins.console(ui, cursor))
                .inner;
            if let Some(t) = clicked {
                self.cursor_to(t);
            }
        }
        if !has_data {
            self.plot_rect = None;
            ui.label(NO_DATA);
            return;
        }
        // Signals left, cursors right of the plot: in one column the cursor
        // table was cut off at 1000 px window height (studio#028).
        egui::Panel::left("waveform_signals")
            .resizable(true)
            .default_size(160.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("waveform_signals")
                    .show(ui, |ui| self.signals(ui));
            });
        egui::Panel::right("waveform_cursors")
            .resizable(true)
            .default_size(260.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("waveform_cursors")
                    .show(ui, |ui| self.cursors(ui));
            });
        egui::CentralPanel::default().show(ui, |ui| self.plot(ui));
    }

    /// Signal checkboxes.
    fn signals(&mut self, ui: &mut egui::Ui) {
        let Some(wave) = &self.wave else {
            return;
        };
        for (signal, on) in wave.signals.iter().zip(self.shown.iter_mut()) {
            ui.checkbox(on, &signal.name);
        }
        self.pins.checkboxes(ui);
    }

    /// Cursor fields, Δt, 1/Δt and the readout table.
    fn cursors(&mut self, ui: &mut egui::Ui) {
        for (c, label) in CURSOR_LABELS.iter().enumerate() {
            let Some(view) = self.view.as_mut() else {
                return;
            };
            let label = ui.label(*label);
            let Some(text) = self.cursor_text.get_mut(c) else {
                continue;
            };
            let field = ui.text_edit_singleline(text).labelled_by(label.id);
            if field.changed() {
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    view.set_cursor(c, None);
                } else if let Ok(t) = trimmed.parse::<f64>() {
                    view.set_cursor(c, Some(t));
                }
            } else if !field.has_focus() {
                *text = view.cursor(c).map(format_value).unwrap_or_default();
            }
        }
        for line in self.cursor_lines() {
            ui.label(line);
        }
        ui.separator();
        egui::Grid::new("waveform_readout")
            .striped(true)
            .show(ui, |ui| {
                ui.strong("Signal");
                ui.strong("Cursor 1");
                ui.strong("Cursor 2");
                ui.end_row();
                for (name, [a, b]) in self.readout().into_iter().chain(self.pin_readout()) {
                    ui.label(name);
                    ui.label(a);
                    ui.label(b);
                    ui.end_row();
                }
            });
    }

    fn plot(&mut self, ui: &mut egui::Ui) {
        let (rect, response) =
            ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
        self.plot_rect = Some(rect);
        self.time_labels.clear();
        let data = data_area(rect);
        if let (Some(wave), Some(view)) = (&self.wave, self.view.as_mut()) {
            interact(ui, &response, data, wave, view, &mut self.box_start);
        }
        let (Some(wave), Some(view)) = (&self.wave, &self.view) else {
            return;
        };
        let painter = ui.painter_at(rect);
        let panes = pane_groups(wave, &self.shown, self.panes);
        let rows = self.pins.height(data.height());
        // Digital rows below the panes, on the same time axis (studio#010).
        let split = data.bottom() - rows;
        let analog = Rect::from_x_y_ranges(data.x_range(), data.top()..=split - PANE_GAP.min(rows));
        let digital = Rect::from_x_y_ranges(data.x_range(), split..=data.bottom());
        if panes.is_empty() {
            painter.text(
                analog.center(),
                egui::Align2::CENTER_CENTER,
                NO_SIGNAL,
                egui::FontId::proportional(14.0),
                ui.visuals().weak_text_color(),
            );
            if rows == 0.0 {
                self.pins.drawn.clear();
                return;
            }
        }
        let time_axis = TimeAxis::new(view, data);
        draw_panes(ui, &painter, analog, wave, view, &time_axis, &panes);
        self.pins
            .draw(ui, &painter, digital, view, &time_axis.ticks, &COLORS);
        self.time_labels = time_axis.draw_labels(ui, &painter, data, view, wave.time_unit);
        // Cursors over all panes.
        for (c, color) in CURSOR_COLORS.iter().enumerate() {
            if let Some(t) = view.cursor(c) {
                let x = view.x_at(t, f64::from(data.left()), f64::from(data.width())) as f32;
                if (data.left()..=data.right()).contains(&x) {
                    painter.line_segment(
                        [Pos2::new(x, data.top()), Pos2::new(x, data.bottom())],
                        Stroke::new(1.0, *color),
                    );
                    painter.text(
                        Pos2::new(x + 3.0, data.top()),
                        egui::Align2::LEFT_TOP,
                        format!("{}", c + 1),
                        egui::FontId::monospace(11.0),
                        *color,
                    );
                }
            }
        }
        // Zoom box while dragging with the secondary button.
        if let (Some(start), Some(pos)) = (self.box_start, response.interact_pointer_pos()) {
            let x0 = view.x_at(start, f64::from(data.left()), f64::from(data.width())) as f32;
            let zoom = Rect::from_x_y_ranges(x0.min(pos.x)..=x0.max(pos.x), data.y_range());
            painter.rect_filled(
                zoom,
                0.0,
                ui.visuals().selection.bg_fill.gamma_multiply(0.3),
            );
        }
    }

    fn start_export(&mut self, ctx: &egui::Context) {
        let Some(rect) = self.plot_rect else {
            return;
        };
        let folder = self.file.as_deref().and_then(Path::parent);
        let name = self
            .file
            .as_deref()
            .and_then(Path::file_stem)
            .map_or_else(|| "view".to_string(), |s| s.to_string_lossy().into_owned());
        let Some(path) = self
            .save
            .save_file(EXPORT_TITLE, folder, &format!("{name}.png"))
        else {
            return;
        };
        self.pending = Some((path, rect));
        self.export_error = None;
        self.exported = None;
        let shot = Arc::clone(&self.shot);
        let repaint = ctx.clone();
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
            egui::ScreenshotCallback::new(move |image| {
                if let Ok(mut slot) = shot.lock() {
                    *slot = Some(image);
                }
                repaint.request_repaint();
            }),
        ));
    }

    /// Writes the pending export once the screenshot is there (R6).
    fn finish_export(&mut self, ctx: &egui::Context) {
        let image = self.shot.lock().ok().and_then(|mut slot| slot.take());
        let (Some(image), Some((path, rect))) = (image, self.pending.take()) else {
            return;
        };
        let ppp = ctx.pixels_per_point();
        let (width, height, rgba) = crop(&image, rect, ppp);
        match write_png(&path, width, height, &rgba) {
            Ok(()) => self.exported = Some(path),
            Err(error) => {
                crate::print_error(&crate::error_line(&error));
                self.export_error = Some(error);
            }
        }
    }
}

/// Pixels of `rect` (points) in `image`, cut to the image: width, height,
/// RGBA bytes without premultiplied alpha.
fn crop(image: &egui::ColorImage, rect: Rect, ppp: f32) -> (u32, u32, Vec<u8>) {
    let [w, h] = image.size;
    let px = |v: f32, max: usize| clamp_px(v * ppp, max);
    let (x0, x1) = (px(rect.left(), w), px(rect.right(), w));
    let (y0, y1) = (px(rect.top(), h), px(rect.bottom(), h));
    let mut rgba = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
    for y in y0..y1 {
        if let Some(row) = image.pixels.get(y * w + x0..y * w + x1) {
            for pixel in row {
                rgba.extend_from_slice(&pixel.to_srgba_unmultiplied());
            }
        }
    }
    let width = u32::try_from(x1 - x0).unwrap_or(0);
    let height = u32::try_from(y1 - y0).unwrap_or(0);
    (width, height, rgba)
}

fn data_area(rect: Rect) -> Rect {
    Rect::from_min_max(
        Pos2::new(rect.left() + AXIS_LEFT, rect.top() + 4.0),
        Pos2::new(rect.right() - 8.0, rect.bottom() - AXIS_BOTTOM),
    )
}

/// Wheel zoom, drag pan, secondary drag zoom box, clicks set cursors,
/// double click fits all.
fn interact(
    ui: &egui::Ui,
    response: &egui::Response,
    data: Rect,
    wave: &Waveform,
    view: &mut TimeView,
    box_start: &mut Option<f64>,
) {
    let left = f64::from(data.left());
    let width = f64::from(data.width()).max(1.0);
    if response.hovered()
        && let Some(pos) = response.hover_pos()
    {
        let (wheel, zoom) = ui.input(|i| {
            let mut wheel = 0.0;
            let mut zoom = 1.0;
            for event in &i.events {
                match event {
                    egui::Event::MouseWheel { unit, delta, .. } => {
                        let per = match unit {
                            egui::MouseWheelUnit::Point => 1.0,
                            egui::MouseWheelUnit::Line => 40.0,
                            egui::MouseWheelUnit::Page => f64::from(data.height()),
                        };
                        wheel += f64::from(delta.y) * per;
                    }
                    egui::Event::Zoom(factor) => zoom *= f64::from(*factor),
                    _ => {}
                }
            }
            (wheel, zoom)
        });
        if wheel != 0.0 || zoom != 1.0 {
            let center = view.time_at(f64::from(pos.x), left, width);
            view.zoom_at(center, (-wheel * WHEEL_ZOOM).exp() / zoom);
        }
    }
    if response.dragged_by(egui::PointerButton::Primary) {
        let (start, end) = view.range();
        view.pan(-f64::from(response.drag_delta().x) / width * (end - start));
    }
    if response.drag_started_by(egui::PointerButton::Secondary) {
        *box_start = ui
            .input(|i| i.pointer.press_origin())
            .map(|p| view.time_at(f64::from(p.x), left, width));
    }
    if response.drag_stopped_by(egui::PointerButton::Secondary)
        && let (Some(start), Some(pos)) = (box_start.take(), response.interact_pointer_pos())
    {
        view.zoom_box(start, view.time_at(f64::from(pos.x), left, width));
    }
    let snap = |pos: Pos2| {
        let t = view.time_at(f64::from(pos.x), left, width);
        wave.nearest(t)
            .and_then(|i| wave.time.get(i).copied())
            .unwrap_or(t)
    };
    if response.double_clicked() {
        view.fit_all();
    } else if response.clicked()
        && let Some(pos) = response.interact_pointer_pos()
    {
        let cursor = usize::from(ui.input(|i| i.modifiers.shift));
        view.set_cursor(cursor, Some(snap(pos)));
    } else if response.secondary_clicked()
        && let Some(pos) = response.interact_pointer_pos()
    {
        view.set_cursor(1, Some(snap(pos)));
    }
}

/// Signal indices per pane, top to bottom.
fn pane_groups(wave: &Waveform, shown: &[bool], mode: PaneMode) -> Vec<Vec<usize>> {
    let on: Vec<usize> = (0..wave.signals.len())
        .filter(|i| shown.get(*i).copied().unwrap_or(false))
        .collect();
    match mode {
        PaneMode::Single if on.is_empty() => Vec::new(),
        PaneMode::Single => vec![on],
        PaneMode::PerSignal => on.into_iter().map(|i| vec![i]).collect(),
        PaneMode::PerUnit => {
            let mut groups: Vec<(&str, Vec<usize>)> = Vec::new();
            for i in on {
                let unit = wave.signals.get(i).map_or("", |s| s.unit);
                match groups.iter_mut().find(|(u, _)| *u == unit) {
                    Some((_, group)) => group.push(i),
                    None => groups.push((unit, vec![i])),
                }
            }
            groups.into_iter().map(|(_, g)| g).collect()
        }
    }
}

/// Trace data of one signal in the visible range.
enum Trace {
    /// Few samples: the samples themselves.
    Raw(Vec<(f64, f64)>),
    /// Many samples: min and max per pixel column.
    Columns(Vec<Option<(f64, f64)>>),
}

/// Traces of `signals` in the visible range: raw samples when there are
/// few, else min/max per pixel column, decimated on all cores (R4).
fn traces(wave: &Waveform, view: &TimeView, signals: &[usize], columns: usize) -> Vec<Trace> {
    let (start, end) = view.range();
    let range = wave.index_range(start, end);
    if range.len() > RAW_PER_COLUMN * columns {
        let edges = wave.column_edges(start, end, columns);
        return wave
            .columns_many(signals, &edges)
            .into_iter()
            .map(Trace::Columns)
            .collect();
    }
    // One sample more on each side, so lines reach the edges.
    let l = range.start.saturating_sub(1);
    let r = (range.end + 1).min(wave.len());
    let times = wave.time.get(l..r).unwrap_or_default();
    signals
        .iter()
        .map(|&signal| {
            let values = wave.signals.get(signal).map_or(&[][..], |s| &s.values[..]);
            Trace::Raw(
                times
                    .iter()
                    .zip(values.get(l..r).unwrap_or_default())
                    .map(|(&t, &v)| (t, v))
                    .collect(),
            )
        })
        .collect()
}

fn value_range(traces: &[(usize, Trace)]) -> (f64, f64) {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let mut add = |v: f64| {
        if v.is_finite() {
            lo = lo.min(v);
            hi = hi.max(v);
        }
    };
    for (_, trace) in traces {
        match trace {
            Trace::Raw(points) => points.iter().for_each(|(_, v)| add(*v)),
            Trace::Columns(columns) => columns.iter().flatten().for_each(|(a, b)| {
                add(*a);
                add(*b);
            }),
        }
    }
    if lo > hi {
        return (-1.0, 1.0);
    }
    if hi - lo <= f64::EPSILON * hi.abs().max(lo.abs()) {
        let pad = (hi.abs() * 0.1).max(1e-12);
        return (lo - pad, hi + pad);
    }
    let pad = (hi - lo) * 0.05;
    (lo - pad, hi + pad)
}

/// One bar per pixel column from min to max, stretched to the middle of
/// the previous column so the trace has no gaps. A mesh, not a line: no
/// tessellation cost (R4).
fn column_mesh(
    cols: &[Option<(f64, f64)>],
    left: f32,
    pane: Rect,
    y_of: &dyn Fn(f64) -> f32,
    color: Color32,
) -> egui::Shape {
    let mut mesh = egui::Mesh::default();
    mesh.reserve_triangles(cols.len() * 2);
    mesh.reserve_vertices(cols.len() * 4);
    let mut previous: Option<f32> = None;
    for (c, column) in cols.iter().enumerate() {
        let Some((lo, hi)) = column else {
            continue;
        };
        let (y_lo, y_hi) = (y_of(*lo), y_of(*hi));
        let mut top = y_hi.min(y_lo);
        let mut bottom = y_hi.max(y_lo);
        if let Some(mid) = previous {
            top = top.min(mid);
            bottom = bottom.max(mid);
        }
        previous = Some((y_lo + y_hi) / 2.0);
        if bottom - top < 1.0 {
            let mid = (top + bottom) / 2.0;
            top = mid - 0.5;
            bottom = mid + 0.5;
        }
        let x = left + c as f32;
        let bar = Rect::from_min_max(
            Pos2::new(x, top.max(pane.top())),
            Pos2::new(x + 1.0, bottom.min(pane.bottom())),
        );
        mesh.add_colored_rect(bar, color);
    }
    egui::Shape::mesh(mesh)
}

/// Ticks of the time axis below all panes and rows.
struct TimeAxis {
    ticks: Vec<f64>,
    step: f64,
}

impl TimeAxis {
    fn new(view: &TimeView, data: Rect) -> Self {
        let (start, end) = view.range();
        let (ticks, step) = nice_ticks(start, end, (data.width() / 90.0).max(2.0) as usize);
        Self { ticks, step }
    }

    /// Draws the labels under `data`: text and rectangle of each.
    fn draw_labels(
        &self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        data: Rect,
        view: &TimeView,
        unit: &str,
    ) -> Vec<(String, Rect)> {
        let color = ui.visuals().text_color();
        let font = egui::FontId::proportional(11.0);
        let max = self.ticks.iter().fold(0.0_f64, |m, t| m.max(t.abs()));
        let (left, width) = (f64::from(data.left()), f64::from(data.width()).max(1.0));
        let bounds = painter.clip_rect();
        let mut labels = Vec::new();
        for t in &self.ticks {
            let text = si_label(*t, self.step, max, unit);
            let galley = painter.layout_no_wrap(text.clone(), font.clone(), color);
            let half = galley.size().x / 2.0;
            // Centred under the tick, shifted inside the view at both ends
            // (studio#028: last label was cut at the right edge).
            let x = (view.x_at(*t, left, width) as f32)
                .min(bounds.right() - half)
                .max(bounds.left() + half);
            let pos = Pos2::new(x - half, data.bottom() + 3.0);
            labels.push((text, Rect::from_min_size(pos, galley.size())));
            painter.galley(pos, galley, color);
        }
        labels
    }
}

fn draw_panes(
    ui: &egui::Ui,
    painter: &egui::Painter,
    data: Rect,
    wave: &Waveform,
    view: &TimeView,
    time_axis: &TimeAxis,
    panes: &[Vec<usize>],
) {
    let visuals = ui.visuals();
    let text_color = visuals.text_color();
    let grid = visuals.weak_text_color().gamma_multiply(0.3);
    let font = egui::FontId::proportional(11.0);
    let count = panes.len().max(1) as f32;
    let height = ((data.height() - PANE_GAP * (count - 1.0)) / count).max(10.0);
    let columns = (data.width().max(1.0)) as usize;
    let left = f64::from(data.left());
    let width = f64::from(data.width()).max(1.0);
    let all: Vec<usize> = panes.iter().flatten().copied().collect();
    let mut computed = all
        .iter()
        .copied()
        .zip(traces(wave, view, &all, columns))
        .collect::<Vec<_>>()
        .into_iter();
    for (p, group) in panes.iter().enumerate() {
        let top = data.top() + p as f32 * (height + PANE_GAP);
        let pane =
            Rect::from_min_size(Pos2::new(data.left(), top), Vec2::new(data.width(), height));
        painter.rect_filled(pane, 0.0, visuals.extreme_bg_color);
        // Panes take their signals in order from `computed`.
        let traces: Vec<(usize, Trace)> = computed.by_ref().take(group.len()).collect();
        let (lo, hi) = value_range(&traces);
        let y_of = |v: f64| -> f32 {
            let v = if v.is_finite() {
                v
            } else if v > 0.0 {
                hi
            } else {
                lo
            };
            (f64::from(pane.bottom()) - (v - lo) / (hi - lo) * f64::from(pane.height())) as f32
        };
        let units: Vec<&str> = group
            .iter()
            .filter_map(|s| wave.signals.get(*s).map(|s| s.unit))
            .collect();
        let unit = if units.windows(2).all(|w| w[0] == w[1]) {
            units.first().copied().unwrap_or("")
        } else {
            ""
        };
        let (value_ticks, value_step) = nice_ticks(lo, hi, (height / 40.0).max(2.0) as usize);
        let value_max = value_ticks.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        for v in &value_ticks {
            let y = y_of(*v);
            painter.line_segment(
                [Pos2::new(pane.left(), y), Pos2::new(pane.right(), y)],
                Stroke::new(1.0, grid),
            );
            painter.text(
                Pos2::new(pane.left() - 4.0, y),
                egui::Align2::RIGHT_CENTER,
                si_label(*v, value_step, value_max, unit),
                font.clone(),
                text_color,
            );
        }
        for t in &time_axis.ticks {
            let x = view.x_at(*t, left, width) as f32;
            painter.line_segment(
                [Pos2::new(x, pane.top()), Pos2::new(x, pane.bottom())],
                Stroke::new(1.0, grid),
            );
        }
        let clip = painter.with_clip_rect(pane);
        for (signal, trace) in &traces {
            let color = COLORS[signal % COLORS.len()];
            match trace {
                Trace::Raw(points) => {
                    let points: Vec<Pos2> = points
                        .iter()
                        .filter(|(_, v)| !v.is_nan())
                        .map(|(t, v)| Pos2::new(view.x_at(*t, left, width) as f32, y_of(*v)))
                        .collect();
                    if points.len() >= 2 {
                        clip.add(egui::Shape::line(points, Stroke::new(1.0, color)));
                    }
                }
                Trace::Columns(cols) => {
                    clip.add(column_mesh(cols, data.left(), pane, &y_of, color));
                }
            }
        }
        // Name of the signals in the pane, top left in their colours.
        let mut x = pane.left() + 4.0;
        for (signal, _) in &traces {
            if let Some(s) = wave.signals.get(*signal) {
                let r = clip.text(
                    Pos2::new(x, pane.top() + 2.0),
                    egui::Align2::LEFT_TOP,
                    &s.name,
                    font.clone(),
                    COLORS[signal % COLORS.len()],
                );
                x = r.right() + 8.0;
            }
        }
    }
}
