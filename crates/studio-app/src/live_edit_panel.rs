// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! "Live edit" panel (studio#012): the selected case runs, sliders change
//! its values, the curve grows in the waveform viewer. Session, clock and
//! sliders live in `studio_core::EditSession`.

use std::path::{Path, PathBuf};
use std::time::Instant;

use eframe::egui;
use studio_core::{
    EditParam, EditSession, EditStatus, MIN_STEP, SPEEDS, SessionLink, edit_params, format_value,
    si_value,
};

use crate::{ENGINE_BLOCKED, SELECT_CASE, WaveformPanel, error_label};

/// Menu bar button that opens and closes the panel.
pub const LIVE_EDIT_BUTTON: &str = "Live edit";

/// Heading of the panel.
pub const LIVE_EDIT_HEADING: &str = "Change values while it runs";

pub const START_LIVE: &str = "Start live";
pub const PAUSE_LIVE: &str = "Pause";
pub const RESUME_LIVE: &str = "Resume";
pub const STOP_LIVE: &str = "Stop live";
pub const SPEED_LABEL: &str = "Speed (simulated per second)";
pub const STEP_LABEL: &str = "Step (ms)";
pub const ADD_SLIDER: &str = "Add slider";
pub const SHOW_CURVE: &str = "Show curve";

/// Text when the step is refused.
pub const STEP_TOO_SMALL: &str = "The step must be a number of at least 1 ms";

/// Text without an element that can change.
pub const NO_PARAMS: &str = "No R, C, L or constant source with a plain number in this netlist";

/// The panel (right) and its session.
pub struct LiveEditPanel {
    open: bool,
    session: EditSession,
    step_text: String,
    step_refused: bool,
    /// Case of the sliders and its elements.
    case: Option<PathBuf>,
    params: Vec<EditParam>,
    /// Name of the curve in the waveform viewer.
    curve: Option<PathBuf>,
    drawn: u64,
}

fn step_text(step: f64) -> String {
    format_value((step * 1e6).round() / 1e3)
}

impl LiveEditPanel {
    pub fn new(link: Box<dyn SessionLink>) -> Self {
        let session = EditSession::new(link);
        Self {
            open: false,
            step_text: step_text(session.step()),
            step_refused: false,
            session,
            case: None,
            params: Vec::new(),
            curve: None,
            drawn: 0,
        }
    }

    /// Replaces the session program (tests: a fake). Clears the run.
    pub fn set_link(&mut self, link: Box<dyn SessionLink>) {
        self.session = EditSession::new(link);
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

    pub const fn session(&self) -> &EditSession {
        &self.session
    }

    /// Ends the run (project closed).
    pub fn close_run(&mut self) {
        self.session.stop();
        self.follow_case(None);
    }

    /// Another case: its sliders, and the run of the old one ends.
    fn follow_case(&mut self, case: Option<&Path>) {
        if self.case.as_deref() == case {
            return;
        }
        self.session.stop();
        self.session.clear_sliders();
        self.case = case.map(Path::to_path_buf);
        self.read_params();
    }

    /// Reads the elements of the case; `false`: it cannot be read.
    fn read_params(&mut self) -> bool {
        let text = self.case.as_ref().map(std::fs::read);
        let read = matches!(text, Some(Ok(_)));
        self.params = match text {
            Some(Ok(bytes)) => edit_params(&String::from_utf8_lossy(&bytes)),
            _ => Vec::new(),
        };
        read
    }

    /// Status line: state, simulated time and its speed.
    pub fn status(&self) -> String {
        let time = si_value(self.session.time(), "s");
        match self.session.status() {
            EditStatus::Idle => "Idle".to_string(),
            EditStatus::Loading => "Loading...".to_string(),
            EditStatus::Running => format!("Running: {time}"),
            EditStatus::Paused => format!("Paused: {time}"),
            EditStatus::Stopped => format!("Stopped: {time}"),
            EditStatus::Failed => format!("Ended: {time}"),
        }
    }

    /// Reads the session and hands the curve on; once per frame, also while
    /// the panel is closed.
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        case: Option<&Path>,
        waveform: &mut WaveformPanel,
    ) {
        self.follow_case(case);
        self.session.poll(Instant::now());
        // Another result opened by the user stays.
        if let Some(curve) = self.curve.as_deref()
            && self.drawn != self.session.version()
            && waveform.file() == Some(curve)
        {
            self.drawn = self.session.version();
            waveform.update_live(self.session.waveform());
        }
        if let Some(wait) = self.session.repaint_after() {
            ctx.request_repaint_after(wait);
        }
    }

    /// Draws the panel when open. `engine_block`: the engine message when
    /// the engine cannot run.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        engine_block: Option<&str>,
        waveform: &mut WaveformPanel,
    ) {
        if !self.open {
            return;
        }
        egui::Panel::right("live_edit")
            .resizable(true)
            .default_size(380.0)
            .show(ui, |ui| self.contents(ui, engine_block, waveform));
    }

    fn contents(
        &mut self,
        ui: &mut egui::Ui,
        engine_block: Option<&str>,
        waveform: &mut WaveformPanel,
    ) {
        ui.heading(LIVE_EDIT_HEADING);
        self.buttons(ui, engine_block, waveform);
        self.clock(ui);
        ui.label(self.status());
        if let Some(error) = self.session.error() {
            error_label(ui, error);
        }
        if let Some(words) = self.session.last_words() {
            ui.weak(words);
        }
        ui.separator();
        egui::ScrollArea::vertical()
            .id_salt("live_edit")
            .show(ui, |ui| {
                self.sliders(ui);
                for note in self.session.notes() {
                    ui.weak(note);
                }
            });
    }

    fn buttons(
        &mut self,
        ui: &mut egui::Ui,
        engine_block: Option<&str>,
        waveform: &mut WaveformPanel,
    ) {
        ui.horizontal(|ui| {
            let why_not = if self.case.is_none() {
                Some(SELECT_CASE)
            } else if self.step_refused {
                Some(STEP_TOO_SMALL)
            } else {
                engine_block.map(|text| {
                    if text.is_empty() {
                        ENGINE_BLOCKED
                    } else {
                        text
                    }
                })
            };
            let active = self.session.is_active();
            let start = ui.add_enabled(why_not.is_none() && !active, egui::Button::new(START_LIVE));
            let start = match why_not {
                Some(text) => start.on_disabled_hover_text(text),
                None => start,
            };
            if start.clicked()
                && let Some(case) = self.case.clone()
            {
                if self.read_params() {
                    self.session.follow_netlist(&self.params);
                }
                self.session.start(&case);
                self.open_curve(&case, waveform);
            }
            let paused = self.session.status() == &EditStatus::Paused;
            let running = self.session.status() == &EditStatus::Running;
            let text = if paused { RESUME_LIVE } else { PAUSE_LIVE };
            if ui
                .add_enabled(paused || running, egui::Button::new(text))
                .clicked()
            {
                if paused {
                    self.session.resume();
                } else {
                    self.session.pause();
                }
            }
            if ui
                .add_enabled(active, egui::Button::new(STOP_LIVE))
                .clicked()
            {
                self.session.stop();
            }
            if let Some(curve) = self.curve.clone()
                && waveform.file() != Some(&curve)
                && ui.button(SHOW_CURVE).clicked()
            {
                self.drawn = self.session.version();
                waveform.show_waveform(&curve, Some(self.session.waveform()), None);
            }
        });
    }

    /// The empty curve of a new run.
    fn open_curve(&mut self, case: &Path, waveform: &mut WaveformPanel) {
        let name = case.file_name().unwrap_or_default().to_string_lossy();
        let curve = case.with_file_name(format!("{name} (live)"));
        self.drawn = self.session.version();
        waveform.show_waveform(&curve, Some(self.session.waveform()), None);
        self.curve = Some(curve);
    }

    fn clock(&mut self, ui: &mut egui::Ui) {
        let mut speed = self.session.speed();
        egui::ComboBox::from_label(SPEED_LABEL)
            .selected_text(si_value(speed, "s"))
            .show_ui(ui, |ui| {
                for choice in SPEEDS {
                    ui.selectable_value(&mut speed, choice, si_value(choice, "s"));
                }
            });
        if speed.to_bits() != self.session.speed().to_bits() {
            self.session.set_speed(speed);
        }
        ui.horizontal(|ui| {
            let label = ui.label(STEP_LABEL);
            let edit = ui
                .add(egui::TextEdit::singleline(&mut self.step_text).desired_width(60.0))
                .labelled_by(label.id);
            if edit.changed() {
                let step = self.step_text.trim().parse::<f64>().ok();
                self.step_refused = !step.is_some_and(|ms| self.session.set_step(ms / 1e3));
            }
        });
        if self.step_refused {
            ui.colored_label(ui.visuals().error_fg_color, STEP_TOO_SMALL);
        }
        debug_assert!(self.session.step() >= MIN_STEP);
    }

    fn sliders(&mut self, ui: &mut egui::Ui) {
        if self.case.is_some() && self.params.is_empty() {
            ui.weak(NO_PARAMS);
        }
        let mut add = None;
        if !self.params.is_empty() {
            ui.menu_button(ADD_SLIDER, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for param in &self.params {
                            let text = format!(
                                "{} {} = {}",
                                param.element,
                                param.key,
                                format_value(param.value)
                            );
                            if ui.button(text).clicked() {
                                add = Some(param.clone());
                                ui.close();
                            }
                        }
                    });
            });
        }
        if let Some(param) = add {
            self.session.add_slider(param);
        }
        let mut commit = Vec::new();
        let mut remove = None;
        for (at, slider) in self.session.sliders_mut().iter_mut().enumerate() {
            ui.push_id(("live_slider", slider.name()), |ui| {
                let name = slider.name();
                let range = slider.min..=slider.max;
                let response = ui.add(
                    egui::Slider::new(&mut slider.shown, range)
                        .logarithmic(slider.log)
                        .smart_aim(true)
                        .update_while_editing(false)
                        .custom_formatter(|v, _| short(v))
                        .text(name),
                );
                // A drag counts when it is released, a key or a typed value at once.
                if response.drag_stopped() || (response.changed() && !response.dragged()) {
                    commit.push(at);
                }
                ui.horizontal(|ui| {
                    limits(ui, slider);
                    if ui.small_button("Remove").clicked() {
                        remove = Some(at);
                    }
                });
            });
        }
        for at in commit {
            let slider = &self.session.sliders()[at];
            if slider.shown.to_bits() != slider.value.to_bits() {
                self.session.commit(at);
            }
        }
        if let Some(at) = remove {
            self.session.remove_slider(at);
        }
    }
}

/// 4 significant digits.
fn short(value: f64) -> String {
    studio_core::short_number(Some(value))
}

/// Limits and scale of one slider. A limit never crosses the value: moving
/// it changes no part.
fn limits(ui: &mut egui::Ui, slider: &mut studio_core::EditSlider) {
    let positive = slider.param.key != "dc";
    let lowest = if positive {
        f64::MIN_POSITIVE
    } else {
        f64::MIN
    };
    let at = slider.shown.min(slider.value);
    let to = slider.shown.max(slider.value);
    let speed = (slider.max - slider.min).abs() / 200.0;
    ui.label("min");
    ui.add(
        egui::DragValue::new(&mut slider.min)
            .speed(speed)
            .range(lowest..=at)
            .custom_formatter(|v, _| short(v)),
    );
    ui.label("max");
    ui.add(
        egui::DragValue::new(&mut slider.max)
            .speed(speed)
            .range(to..=f64::MAX)
            .custom_formatter(|v, _| short(v)),
    );
    ui.add_enabled(
        slider.min > 0.0,
        egui::Checkbox::new(&mut slider.log, "log"),
    );
    slider.log &= slider.min > 0.0;
}
