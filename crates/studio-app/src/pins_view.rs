// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Pins and UART of a firmware run in the waveform panel (studio#010):
//! digital rows under the curves and the UART console. The events are read
//! in `studio_core`; this file draws.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};
use studio_core::{
    DigitalTrace, Error, LoadedEvents, PinEvents, TimeView, UartDirection, UartLine, UartSource,
    format_value,
};

/// Heading of the pin checkboxes.
pub const PINS_HEADING: &str = "Pins";
/// Heading of the UART console.
pub const UART_HEADING: &str = "UART console";
/// Toggle of the hex view.
pub const UART_HEX: &str = "Hex";
/// Text of the console when the run has no UART bytes.
pub const NO_UART: &str = "no UART data";
/// Texts of a pin level at a cursor.
pub const PIN_LEVELS: [&str; 2] = ["low", "high"];

/// Height of a row: name above the trace.
const ROW_HEIGHT: f32 = 30.0;
/// Height of the trace in a row.
const TRACE_HEIGHT: f32 = 12.0;
/// Largest part of the plot the rows take.
const MAX_PART: f32 = 0.6;

/// Pins and UART lines of the shown result.
#[derive(Default)]
pub(crate) struct PinsView {
    pub(crate) events: PinEvents,
    pub(crate) error: Option<Error>,
    /// On/off per row.
    pub(crate) shown: Vec<bool>,
    /// The run had firmware.
    firmware: bool,
    hex: bool,
    /// Rows of the last frame: label and rectangle.
    pub(crate) drawn: Vec<(String, Rect)>,
}

impl PinsView {
    pub(crate) fn new(loaded: LoadedEvents) -> Self {
        Self {
            shown: vec![true; loaded.events.rows.len()],
            events: loaded.events,
            error: loaded.error,
            firmware: true,
            hex: false,
            drawn: Vec::new(),
        }
    }

    /// The result is of a run with firmware and its events were read.
    pub(crate) const fn has_console(&self) -> bool {
        self.firmware && (self.error.is_none() || !self.events.lines.is_empty())
    }

    fn shown_rows(&self) -> Vec<usize> {
        (0..self.events.rows.len())
            .filter(|i| self.shown.get(*i).copied().unwrap_or(false))
            .collect()
    }

    /// Height the rows take of a plot `height` high.
    pub(crate) fn height(&self, height: f32) -> f32 {
        (self.shown_rows().len() as f32 * ROW_HEIGHT).min(height * MAX_PART)
    }

    /// Checkboxes of the pins.
    pub(crate) fn checkboxes(&mut self, ui: &mut egui::Ui) {
        if self.events.rows.is_empty() {
            return;
        }
        ui.separator();
        ui.strong(PINS_HEADING);
        for (row, on) in self.events.rows.iter().zip(self.shown.iter_mut()) {
            ui.checkbox(on, &row.label);
        }
    }

    /// Level of each shown pin at the time of cursor 1 and 2, `none` without
    /// cursor or outside the run.
    pub(crate) fn readout(&self, view: &TimeView, none: &str) -> Vec<(String, [String; 2])> {
        let (first, last) = view.full();
        self.shown_rows()
            .into_iter()
            .filter_map(|i| self.events.rows.get(i))
            .map(|row| {
                let text = |c: usize| {
                    view.cursor(c)
                        .filter(|t| (first..=last).contains(t))
                        .map_or(none, |t| PIN_LEVELS[usize::from(row.level_at(t))])
                        .to_string()
                };
                (row.label.clone(), [text(0), text(1)])
            })
            .collect()
    }

    /// Digital rows in `area`, time axis as `view`.
    pub(crate) fn draw(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        area: Rect,
        view: &TimeView,
        time_ticks: &[f64],
        colors: &[Color32],
    ) {
        self.drawn.clear();
        let rows = self.shown_rows();
        let height = area.height() / rows.len().max(1) as f32;
        let (start, end) = view.range();
        let columns = area.width().max(1.0) as usize;
        let x_of = |t: f64| view.x_at(t, f64::from(area.left()), f64::from(area.width())) as f32;
        let grid = ui.visuals().weak_text_color().gamma_multiply(0.3);
        for (n, index) in rows.into_iter().enumerate() {
            let Some(row) = self.events.rows.get(index) else {
                continue;
            };
            let top = area.top() + n as f32 * height;
            let rect = Rect::from_x_y_ranges(area.x_range(), top..=top + height - 2.0);
            painter.rect_filled(rect, 0.0, ui.visuals().extreme_bg_color);
            for t in time_ticks {
                let x = x_of(*t);
                painter.line_segment(
                    [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                    Stroke::new(1.0, grid),
                );
            }
            let color = colors
                .get(index % colors.len().max(1))
                .copied()
                .unwrap_or(ui.visuals().text_color());
            let clip = painter.with_clip_rect(rect);
            let low = rect.bottom() - 2.0;
            let high = (low - TRACE_HEIGHT).max(rect.top() + 1.0);
            let y_of = |level: bool| if level { high } else { low };
            match row.trace(start, end, columns) {
                DigitalTrace::Edges(mut level, edges) => {
                    let mut points = vec![Pos2::new(rect.left(), y_of(level))];
                    for (t, next) in edges {
                        let x = x_of(t);
                        points.push(Pos2::new(x, y_of(level)));
                        points.push(Pos2::new(x, y_of(next)));
                        level = next;
                    }
                    points.push(Pos2::new(rect.right(), y_of(level)));
                    clip.add(egui::Shape::line(points, Stroke::new(1.0, color)));
                }
                DigitalTrace::Columns(seen) => {
                    let mut mesh = egui::Mesh::default();
                    for (c, (has_low, has_high)) in seen.into_iter().enumerate() {
                        let x = rect.left() + c as f32;
                        let top = y_of(has_high) - 0.75;
                        let bottom = y_of(!has_low) + 0.75;
                        mesh.add_colored_rect(
                            Rect::from_min_max(Pos2::new(x, top), Pos2::new(x + 1.0, bottom)),
                            color,
                        );
                    }
                    clip.add(egui::Shape::mesh(mesh));
                }
            }
            clip.text(
                Pos2::new(rect.left() + 4.0, rect.top()),
                egui::Align2::LEFT_TOP,
                &row.label,
                egui::FontId::proportional(11.0),
                color,
            );
            self.drawn.push((row.label.clone(), rect));
        }
    }

    /// UART console: a click on a line gives its time.
    pub(crate) fn console(&mut self, ui: &mut egui::Ui, cursor: Option<f64>) -> Option<f64> {
        ui.horizontal(|ui| {
            ui.strong(UART_HEADING);
            ui.checkbox(&mut self.hex, UART_HEX);
        });
        if self.events.lines.is_empty() {
            ui.weak(NO_UART);
            return None;
        }
        let mut clicked = None;
        let height =
            ui.text_style_height(&egui::TextStyle::Monospace) + 2.0 * ui.spacing().button_padding.y;
        egui::ScrollArea::both()
            .id_salt("waveform_uart")
            .auto_shrink([false, false])
            .show_rows(ui, height, self.events.lines.len(), |ui, range| {
                for line in self.events.lines.get(range).unwrap_or_default() {
                    let source = self.events.sources.get(line.source);
                    let text =
                        egui::RichText::new(uart_line_text(line, source, self.hex)).monospace();
                    let button = egui::Button::selectable(cursor == Some(line.t), text)
                        .wrap_mode(egui::TextWrapMode::Extend);
                    if ui.add(button).clicked() {
                        clicked = Some(line.t);
                    }
                }
            });
        clicked
    }
}

/// Line of the console: time of the first byte, pin, way and text or hex.
pub fn uart_line_text(line: &UartLine, source: Option<&UartSource>, hex: bool) -> String {
    let label = source.map_or("", |s| &s.label);
    let way = match source.and_then(|s| s.direction) {
        Some(UartDirection::Sent) => " sent",
        Some(UartDirection::Received) => " received",
        None => "",
    };
    let bytes = if hex { line.hex() } else { line.text() };
    format!("{} s  {label}{way}: {bytes}", format_value(line.t))
}
