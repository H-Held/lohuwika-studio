// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Panel "Stimuli" (studio#020): devices on connectors, their stimuli with a
//! preview, sweep and Monte Carlo setup of the project file. Reading, writing
//! and checking live in `studio_core::StimulusEditor`; LoHuWiKa's
//! `check-project` gives the field errors.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use studio_core::{
    CliProjectChecker, Device, Mode, Preview, Problem, ProjectChecker, ProjectDoc, StimulusEditor,
    StimulusForm, Sweep, SweepKind, TolItem, TolTarget, Tolerance, preview, project_libraries,
};

use crate::error_label;

/// Menu bar button that opens and closes the panel.
pub const STIMULI_BUTTON: &str = "Stimuli";

/// Heading of the panel.
pub const STIMULI_HEADING: &str = "Devices and stimuli";

pub const SAVE_STIMULI: &str = "Save";
pub const RELOAD_STIMULI: &str = "Reload";
pub const ADD_DEVICE: &str = "Add device";
pub const REMOVE_DEVICE: &str = "Remove device";
pub const ADD_STIMULUS: &str = "Add stimulus";
pub const REMOVE_STIMULUS: &str = "Remove stimulus";
pub const ADD_SWEEP: &str = "Add sweep";
pub const REMOVE_SWEEP: &str = "Remove sweep";
pub const ADD_TOLERANCE: &str = "Add Monte Carlo setup";
pub const REMOVE_TOLERANCE: &str = "Remove Monte Carlo setup";
pub const ADD_TOL_ITEM: &str = "Add tolerance";
pub const CONFIRM_REMOVE: &str = "Remove";
pub const CANCEL_REMOVE: &str = "Cancel";

/// Label of the new device name and part fields.
pub const NEW_NAME_LABEL: &str = "new device name";
pub const NEW_PART_LABEL: &str = "part id";

/// Heading of the problems outside the edited fields.
pub const OTHER_PROBLEMS: &str = "Other problems in the project file (saving is possible)";

/// Text of the confirmation dialog.
pub fn confirm_remove_text(name: &str) -> String {
    format!("Remove device '{name}' and its stimuli?")
}

/// Note under a form with an empty field before a filled one.
pub fn gap_text(field: &str, text: &str) -> String {
    format!("Fill '{field}' to write the stimulus; the file keeps '{text}'")
}

/// Note when "Add stimulus" names a drive that has a stimulus.
pub fn drive_taken_text(drive: &str) -> String {
    format!("Drive '{drive}' already has a stimulus; edit or remove it above")
}

/// Size of a preview plot.
const PLOT_SIZE: egui::Vec2 = egui::vec2(320.0, 90.0);

/// How often the window redraws while a check runs.
const CHECK_REPAINT: Duration = Duration::from_millis(50);

/// The panel (left) and the editor of the open project.
pub struct StimuliPanel {
    open: bool,
    editor: StimulusEditor,
    lohuwika_path: Option<PathBuf>,
    new_name: String,
    new_part: String,
    /// Drive name typed for a new stimulus, per device index. Dropped on
    /// load, "Reload" and with its device (studio#061).
    new_drive: Vec<String>,
    /// Last save error.
    save_error: Option<studio_core::Error>,
    /// Forms with a gap that are not written yet (studio#049, #057).
    drafts: Drafts,
}

/// Forms with an empty field before a filled one, per device index and
/// drive, with the file text they were made from. Not written until the gap
/// is filled, so no value moves into another field (studio#049). Dropped on
/// load, "Reload" and with their device (studio#057).
#[derive(Default)]
struct Drafts(HashMap<(usize, String), (String, StimulusForm)>);

impl Drafts {
    /// The draft of `drive` of device `index` while the file still has
    /// `text`; a draft made from another text is dropped.
    fn current(&mut self, index: usize, drive: &str, text: &str) -> Option<StimulusForm> {
        let key = (index, drive.to_string());
        match self.0.get(&key) {
            Some((base, form)) if base == text => Some(form.clone()),
            _ => {
                self.0.remove(&key);
                None
            }
        }
    }

    /// Keeps `form`, made from the file text `text`.
    fn keep(&mut self, index: usize, drive: &str, text: &str, form: StimulusForm) {
        self.0
            .insert((index, drive.to_string()), (text.to_string(), form));
    }

    fn remove(&mut self, index: usize, drive: &str) {
        self.0.remove(&(index, drive.to_string()));
    }

    fn clear(&mut self) {
        self.0.clear();
    }

    /// Drafts follow their device: the draft of device `index` goes, later
    /// devices move one index down (studio#057).
    fn device_removed(&mut self, index: usize) {
        self.0 = std::mem::take(&mut self.0)
            .into_iter()
            .filter(|((device, _), _)| *device != index)
            .map(|((device, drive), draft)| {
                let device = if device > index { device - 1 } else { device };
                ((device, drive), draft)
            })
            .collect();
    }
}

impl StimuliPanel {
    pub fn new(lohuwika_path: Option<PathBuf>) -> Self {
        let checker = Arc::new(CliProjectChecker::new(lohuwika_path.clone()));
        Self {
            open: false,
            editor: StimulusEditor::new(checker),
            lohuwika_path,
            new_name: String::new(),
            new_part: String::new(),
            new_drive: Vec::new(),
            save_error: None,
            drafts: Drafts::default(),
        }
    }

    /// Replaces the checker (tests: a fake). Read again on the next open.
    pub fn set_checker(&mut self, checker: Arc<dyn ProjectChecker>) {
        self.editor = StimulusEditor::new(checker);
    }

    pub fn set_lohuwika_path(&mut self, path: Option<PathBuf>) {
        self.lohuwika_path.clone_from(&path);
        self.editor = StimulusEditor::new(Arc::new(CliProjectChecker::new(path)));
    }

    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub const fn editor(&self) -> &StimulusEditor {
        &self.editor
    }

    /// Opens (reading the project file again) or closes the panel.
    pub fn toggle(&mut self, project_dir: Option<&Path>) {
        self.open = !self.open;
        if self.open {
            self.load(project_dir);
        }
    }

    fn load(&mut self, project_dir: Option<&Path>) {
        let libraries = project_dir
            .map(|dir| project_libraries(dir, self.lohuwika_path.as_deref()))
            .unwrap_or_default();
        self.editor.load(project_dir, libraries);
        self.forget_edits();
    }

    /// Clears the panel state that belongs to the document read before.
    fn forget_edits(&mut self) {
        self.save_error = None;
        self.drafts.clear();
        self.new_drive.clear();
    }

    /// Panel state of later devices moves one index down with them; the
    /// state of device `index` goes (studio#057, #061).
    fn device_removed(&mut self, index: usize) {
        self.drafts.device_removed(index);
        if index < self.new_drive.len() {
            self.new_drive.remove(index);
        }
    }

    /// Follows the open project and takes finished checks. Once per frame.
    pub fn update(&mut self, ctx: &egui::Context, project_dir: Option<&Path>) {
        if !self.open {
            return;
        }
        if self.editor.project_dir() != project_dir {
            self.load(project_dir);
        }
        self.editor.poll(Instant::now());
        if self.editor.is_checking() {
            ctx.request_repaint_after(CHECK_REPAINT);
        }
    }

    /// Draws the panel (left) when open.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        if !self.open {
            return;
        }
        egui::Panel::left("stimuli")
            .resizable(true)
            .default_size(460.0)
            .show(ui, |ui| self.contents(ui));
        self.confirm_dialog(ui);
    }

    fn contents(&mut self, ui: &mut egui::Ui) {
        ui.heading(STIMULI_HEADING);
        ui.horizontal(|ui| {
            let blocker = self.editor.save_blocker();
            let save = ui
                .add_enabled(blocker.is_none(), egui::Button::new(SAVE_STIMULI))
                .on_disabled_hover_text(blocker.clone().unwrap_or_default());
            if save.clicked() {
                self.save_error = self.editor.save().err();
            }
            if ui.button(RELOAD_STIMULI).clicked() {
                self.editor.reload();
                self.forget_edits();
            }
            if let Some(blocker) = blocker {
                ui.weak(format!("save: {blocker}"));
            }
        });
        if let Some(error) = self.editor.error().or(self.save_error.as_ref()) {
            error_label(ui, error);
        }
        if let Some(Err(error)) = self.editor.current_check() {
            error_label(ui, error);
        }
        let Some(doc) = self.editor.doc() else {
            return;
        };
        ui.weak(doc.file().display().to_string());
        let devices = doc.devices();
        let sweeps = doc.sweeps();
        let tolerance = doc.tolerance();
        self.new_drive.resize(devices.len(), String::new());
        egui::ScrollArea::vertical()
            .id_salt("stimuli")
            .show(ui, |ui| {
                for (index, device) in devices.iter().enumerate() {
                    self.device(ui, index, device);
                }
                self.add_device(ui);
                ui.separator();
                ui.strong("Sweep");
                for (index, sweep) in sweeps.iter().enumerate() {
                    self.sweep(ui, index, sweep);
                }
                if ui.button(ADD_SWEEP).clicked() {
                    self.try_edit(Instant::now(), |doc| doc.add_sweep(&Sweep::default()));
                }
                ui.separator();
                ui.strong("Monte Carlo and worst case");
                self.tolerance(ui, tolerance);
                let other: Vec<Problem> =
                    self.editor.other_problems().into_iter().cloned().collect();
                if !other.is_empty() {
                    ui.separator();
                    ui.label(OTHER_PROBLEMS);
                    for problem in other {
                        let at = if problem.key.is_empty() {
                            String::new()
                        } else {
                            format!("{}: ", problem.key)
                        };
                        ui.colored_label(
                            ui.visuals().warn_fg_color,
                            format!("{at}{}", problem.text()),
                        );
                    }
                }
            });
    }

    /// [`StimulusEditor::try_edit`]; a refused change goes to `save_error`.
    /// `true` if applied.
    fn try_edit(
        &mut self,
        now: Instant,
        change: impl FnOnce(&mut ProjectDoc) -> Result<(), studio_core::Error>,
    ) -> bool {
        match self.editor.try_edit(now, change) {
            Ok(()) => true,
            Err(error) => {
                self.save_error = Some(error);
                false
            }
        }
    }

    /// Red lines of the problems at `key` (or inside it, `inside`).
    fn errors_at(&self, ui: &mut egui::Ui, key: &str, inside: bool) {
        for problem in self.editor.problems_at(key) {
            if (inside || problem.key == key) && problem.blocks_save() {
                ui.colored_label(ui.visuals().error_fg_color, problem.text());
            }
        }
    }

    /// One text field in a grid row: label, field, error lines. Returns the
    /// new text when it changed.
    fn field(&self, ui: &mut egui::Ui, label: &str, text: &str, key: &str) -> Option<String> {
        let label = ui.label(label);
        // While the field has focus it shows what was typed, not the text
        // of the document: a separator typed at the end ("1 2 " before the
        // next value) would be gone in the next frame (studio#049).
        let draft_id = ui.scope_id().with(("field_draft", key));
        let mut edited = ui
            .data(|d| d.get_temp::<String>(draft_id))
            .unwrap_or_else(|| text.to_string());
        let response = ui
            .add(egui::TextEdit::singleline(&mut edited).desired_width(200.0))
            .labelled_by(label.id);
        let changed = response.changed();
        if response.has_focus() {
            ui.data_mut(|d| d.insert_temp(draft_id, edited.clone()));
        } else {
            ui.data_mut(|d| d.remove::<String>(draft_id));
        }
        ui.end_row();
        if self.editor.problems_at(key).iter().any(|p| p.key == key) {
            ui.label("");
            ui.vertical(|ui| self.errors_at(ui, key, false));
            ui.end_row();
        }
        changed.then_some(edited)
    }

    fn device(&mut self, ui: &mut egui::Ui, index: usize, device: &Device) {
        let key = format!("devices[{index}]");
        let title = format!("{} ({})", device.name, device.part);
        let blocked = self
            .editor
            .problems_at(&key)
            .iter()
            .any(|p| p.blocks_save());
        let header = if blocked {
            egui::RichText::new(title).color(ui.visuals().error_fg_color)
        } else {
            egui::RichText::new(title)
        };
        egui::CollapsingHeader::new(header)
            .id_salt(("device", index))
            .default_open(true)
            .show(ui, |ui| {
                if ui.button(REMOVE_DEVICE).clicked() {
                    self.editor.request_remove(index);
                }
                // Problems of the device as a whole (missing keys, pins).
                for problem in self.editor.problems_at(&key) {
                    let own = [key.clone(), format!("{key}.nodes")];
                    if own.contains(&problem.key) && problem.blocks_save() {
                        ui.colored_label(ui.visuals().error_fg_color, problem.text());
                    }
                }
                let now = Instant::now();
                egui::Grid::new(("device_grid", index)).show(ui, |ui| {
                    for name in ["name", "part"] {
                        let text = if name == "name" {
                            &device.name
                        } else {
                            &device.part
                        };
                        if let Some(new) = self.field(ui, name, text, &format!("{key}.{name}")) {
                            self.editor
                                .edit(now, |doc| doc.set_device_text(index, name, &new));
                        }
                    }
                    for (pin, node) in &device.nodes {
                        let field_key = format!("{key}.nodes.{pin}");
                        if let Some(new) = self.field(ui, &format!("pin {pin}"), node, &field_key) {
                            self.editor.edit(now, |doc| doc.set_node(index, pin, &new));
                        }
                    }
                    for (param, value) in &device.params {
                        let field_key = format!("{key}.params.{param}");
                        if let Some(new) = self.field(ui, param, value, &field_key) {
                            self.editor
                                .edit(now, |doc| doc.set_param(index, param, &new));
                        }
                    }
                });
                for (feature, on) in &device.features {
                    let mut value = *on;
                    if ui.checkbox(&mut value, feature.as_str()).changed() {
                        self.editor
                            .edit(now, |doc| doc.set_feature(index, feature, value));
                    }
                    self.errors_at(ui, &format!("{key}.features.{feature}"), true);
                }
                for (drive, text) in &device.stimulus {
                    self.stimulus(ui, index, drive, text);
                }
                self.add_stimulus(ui, index, device);
            });
    }

    fn stimulus(&mut self, ui: &mut egui::Ui, index: usize, drive: &str, text: &str) {
        let key = format!("devices[{index}].stimulus.{drive}");
        let now = Instant::now();
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.strong(format!("stimulus {drive}"));
                if ui.button(REMOVE_STIMULUS).clicked() {
                    self.editor
                        .edit(now, |doc| doc.remove_stimulus(index, drive));
                    self.drafts.remove(index, drive);
                }
            });
            let draft = self.drafts.current(index, drive, text);
            match draft.or_else(|| StimulusForm::parse(text)) {
                Some(mut form) => {
                    let mut changed = false;
                    egui::ComboBox::new(("mode", index, drive), "mode")
                        .selected_text(form.mode.label())
                        .show_ui(ui, |ui| {
                            for mode in Mode::ALL {
                                if ui
                                    .selectable_label(form.mode == mode, mode.label())
                                    .clicked()
                                    && form.mode != mode
                                {
                                    form = StimulusForm::new(mode);
                                    changed = true;
                                }
                            }
                        });
                    egui::Grid::new(("stimulus_grid", index, drive)).show(ui, |ui| {
                        let labels = form.mode.fields();
                        for (label, field) in labels.iter().zip(form.fields.iter_mut()) {
                            let label = ui.label(*label);
                            changed |= ui
                                .add(egui::TextEdit::singleline(field).desired_width(160.0))
                                .labelled_by(label.id)
                                .changed();
                            ui.end_row();
                        }
                    });
                    let gap = form.gap();
                    if let Some(gap) = gap {
                        let label = form.mode.fields().get(gap).copied().unwrap_or_default();
                        ui.label(gap_text(label, text));
                    }
                    if changed {
                        if gap.is_some() {
                            self.drafts.keep(index, drive, text, form);
                        } else {
                            self.drafts.remove(index, drive);
                            let new = form.text();
                            self.editor
                                .edit(now, |doc| doc.set_stimulus(index, drive, &new));
                        }
                    }
                }
                None => {
                    // Not one of the modes Studio splits: the text as is.
                    let mut edited = text.to_string();
                    let label = ui.label("stimulus text");
                    if ui
                        .add(egui::TextEdit::singleline(&mut edited))
                        .labelled_by(label.id)
                        .changed()
                    {
                        self.editor
                            .edit(now, |doc| doc.set_stimulus(index, drive, &edited));
                    }
                }
            }
            self.errors_at(ui, &key, true);
            let context = self.editor.preview_context(index, drive);
            plot(ui, &preview(text, &context));
        });
    }

    fn add_stimulus(&mut self, ui: &mut egui::Ui, index: usize, device: &Device) {
        let free: Vec<String> = self
            .editor
            .drives(&device.part)
            .into_iter()
            .map(|d| d.name)
            .filter(|name| device.stimulus.iter().all(|(d, _)| d != name))
            .collect();
        ui.horizontal(|ui| {
            let Some(drive) = self.new_drive.get_mut(index) else {
                return;
            };
            if drive.is_empty()
                && let Some(first) = free.first()
            {
                drive.clone_from(first);
            }
            let label = ui.label("drive");
            ui.add(egui::TextEdit::singleline(drive).desired_width(100.0))
                .labelled_by(label.id);
            let name = drive.trim().to_string();
            // A drive with a stimulus is not replaced (studio#053).
            let taken = device.stimulus.iter().any(|(d, _)| *d == name);
            let clicked = ui
                .add_enabled(!name.is_empty() && !taken, egui::Button::new(ADD_STIMULUS))
                .on_disabled_hover_text(if taken {
                    drive_taken_text(&name)
                } else {
                    "Type a drive name first".to_string()
                })
                .clicked();
            if taken {
                ui.label(drive_taken_text(&name));
            }
            if clicked && !taken {
                drive.clear();
                self.editor.edit(Instant::now(), |doc| {
                    doc.set_stimulus(index, &name, "constant 0");
                });
            }
        });
    }

    fn add_device(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let label = ui.label(NEW_NAME_LABEL);
            ui.add(egui::TextEdit::singleline(&mut self.new_name).desired_width(90.0))
                .labelled_by(label.id);
            let label = ui.label(NEW_PART_LABEL);
            ui.add(egui::TextEdit::singleline(&mut self.new_part).desired_width(160.0))
                .labelled_by(label.id);
            let ready = !self.new_name.trim().is_empty() && !self.new_part.trim().is_empty();
            if ui
                .add_enabled(ready, egui::Button::new(ADD_DEVICE))
                .clicked()
            {
                let name = self.new_name.trim().to_string();
                let part = self.new_part.trim().to_string();
                let pins = self
                    .editor
                    .part(&part)
                    .map(|p| p.pins.clone())
                    .unwrap_or_default();
                if self.try_edit(Instant::now(), |doc| doc.add_device(&name, &part, &pins)) {
                    self.new_name.clear();
                    self.new_part.clear();
                }
            }
        });
        let parts: Vec<String> = self
            .editor
            .parts()
            .iter()
            .map(|p| p.id.clone())
            .filter(|id| !self.new_part.is_empty() && id.contains(self.new_part.trim()))
            .take(8)
            .collect();
        if !parts.is_empty() && self.editor.part(self.new_part.trim()).is_none() {
            ui.horizontal_wrapped(|ui| {
                for id in parts {
                    if ui.small_button(&id).clicked() {
                        self.new_part = id;
                    }
                }
            });
        }
    }

    fn sweep(&mut self, ui: &mut egui::Ui, index: usize, sweep: &Sweep) {
        let key = format!("sweep[{index}]");
        let now = Instant::now();
        let mut new = sweep.clone();
        let mut changed = false;
        ui.group(|ui| {
            ui.horizontal(|ui| {
                egui::ComboBox::new(("sweep_kind", index), "form")
                    .selected_text(sweep.kind.label())
                    .show_ui(ui, |ui| {
                        for kind in SweepKind::ALL {
                            changed |= ui
                                .selectable_value(&mut new.kind, kind, kind.label())
                                .changed();
                        }
                    });
                if ui.button(REMOVE_SWEEP).clicked() {
                    self.editor.edit(now, |doc| doc.remove_sweep(index));
                }
            });
            self.errors_at(ui, &key, false);
            egui::Grid::new(("sweep_grid", index)).show(ui, |ui| {
                if let Some(text) = self.field(ui, "param", &sweep.param, &format!("{key}.param")) {
                    new.param = text;
                    changed = true;
                }
                match sweep.kind.step_key() {
                    None => {
                        let joined = sweep.values_text();
                        if let Some(text) =
                            self.field(ui, "values", &joined, &format!("{key}.values"))
                        {
                            new.set_values_text(&text);
                            changed = true;
                        }
                    }
                    Some(step) => {
                        for (label, value, slot) in [
                            ("start", &sweep.start, 0),
                            ("stop", &sweep.stop, 1),
                            (step, &sweep.step, 2),
                        ] {
                            if let Some(text) =
                                self.field(ui, label, value, &format!("{key}.{label}"))
                            {
                                match slot {
                                    0 => new.start = text,
                                    1 => new.stop = text,
                                    _ => new.step = text,
                                }
                                changed = true;
                            }
                        }
                    }
                }
            });
        });
        if changed {
            self.editor.edit(now, |doc| doc.set_sweep(index, &new));
        }
    }

    fn tolerance(&mut self, ui: &mut egui::Ui, tolerance: Option<Tolerance>) {
        let now = Instant::now();
        let Some(old) = tolerance else {
            if ui.button(ADD_TOLERANCE).clicked() {
                let start = Tolerance {
                    runs: "100".to_string(),
                    seed: "1".to_string(),
                    ..Tolerance::default()
                };
                self.try_edit(now, |doc| doc.set_tolerance(&start));
            }
            return;
        };
        let mut new = old.clone();
        let mut changed = false;
        let mut remove = false;
        ui.group(|ui| {
            if ui.button(REMOVE_TOLERANCE).clicked() {
                remove = true;
            }
            self.errors_at(ui, "tolerance", false);
            changed |= ui
                .checkbox(&mut new.worst_case, "worst case (instead of Monte Carlo)")
                .changed();
            egui::Grid::new("tolerance_grid").show(ui, |ui| {
                if let Some(text) = self.field(ui, "runs", &old.runs, "tolerance.n") {
                    new.runs = text;
                    changed = true;
                }
                if let Some(text) = self.field(ui, "seed", &old.seed, "tolerance.seed") {
                    new.seed = text;
                    changed = true;
                }
            });
            self.errors_at(ui, "tolerance.wc", false);
            let mut drop = None;
            for (j, item) in old.items.iter().enumerate() {
                let key = format!("tolerance.items[{j}]");
                ui.horizontal(|ui| {
                    let slot = &mut new.items[j];
                    egui::ComboBox::new(("tol_target", j), "target")
                        .selected_text(item.target.key())
                        .show_ui(ui, |ui| {
                            for target in TolTarget::ALL {
                                changed |= ui
                                    .selectable_value(&mut slot.target, target, target.key())
                                    .changed();
                            }
                        });
                    for (label, text) in [
                        ("target name", &mut slot.name),
                        ("percent", &mut slot.percent),
                        ("dist", &mut slot.dist),
                    ] {
                        let label = ui.label(label);
                        changed |= ui
                            .add(egui::TextEdit::singleline(text).desired_width(60.0))
                            .labelled_by(label.id)
                            .changed();
                    }
                    if ui.small_button("x").clicked() {
                        drop = Some(j);
                    }
                });
                self.errors_at(ui, &key, true);
            }
            if let Some(j) = drop {
                new.items.remove(j);
                changed = true;
            }
            if ui.button(ADD_TOL_ITEM).clicked() {
                new.items.push(TolItem {
                    target: TolTarget::Type,
                    name: "r".to_string(),
                    percent: "1".to_string(),
                    dist: String::new(),
                });
                changed = true;
            }
        });
        if remove {
            self.editor.edit(now, |doc| doc.remove_tolerance());
        } else if changed {
            self.try_edit(now, |doc| doc.set_tolerance(&new));
        }
    }

    /// Modal question before a device goes (C8).
    fn confirm_dialog(&mut self, ui: &mut egui::Ui) {
        let Some(index) = self.editor.pending_remove() else {
            return;
        };
        let name = self
            .editor
            .doc()
            .and_then(|doc| doc.devices().into_iter().nth(index))
            .map(|d| d.name)
            .unwrap_or_default();
        let mut answer = None;
        let modal =
            egui::Modal::new(egui::Id::unique("confirm_remove_device")).show(ui.ctx(), |ui| {
                ui.label(confirm_remove_text(&name));
                ui.horizontal(|ui| {
                    if ui.button(CONFIRM_REMOVE).clicked() {
                        answer = Some(true);
                    }
                    if ui.button(CANCEL_REMOVE).clicked() {
                        answer = Some(false);
                    }
                });
            });
        if modal.should_close() && answer.is_none() {
            answer = Some(false);
        }
        match answer {
            Some(true) => {
                self.editor.confirm_remove(Instant::now());
                self.device_removed(index);
            }
            Some(false) => self.editor.cancel_remove(),
            None => {}
        }
    }
}

/// Draws a preview: frame, band, curve, value and time range, note.
fn plot(ui: &mut egui::Ui, preview: &Preview) {
    if let (Some((t0, t1)), Some((low, high))) = (preview.time_range(), preview.value_range()) {
        let (rect, _) = ui.allocate_exact_size(PLOT_SIZE, egui::Sense::hover());
        let painter = ui.painter_at(rect);
        let visuals = ui.visuals();
        painter.rect_stroke(
            rect,
            0.0,
            visuals.widgets.noninteractive.bg_stroke,
            egui::StrokeKind::Inside,
        );
        let span_t = if t1 > t0 { t1 - t0 } else { 1.0 };
        let (lo, hi) = if high > low {
            let pad = (high - low) * 0.1;
            (low - pad, high + pad)
        } else {
            (low - 1.0, high + 1.0)
        };
        let at = |t: f64, v: f64| {
            egui::pos2(
                rect.left() + ((t - t0) / span_t) as f32 * rect.width(),
                rect.bottom() - ((v - lo) / (hi - lo)) as f32 * rect.height(),
            )
        };
        if let Some((a, b)) = preview.band {
            let band = egui::Rect::from_two_pos(at(t0, a), at(t1, b));
            painter.rect_filled(band, 0.0, visuals.selection.bg_fill.gamma_multiply(0.4));
        }
        let points: Vec<egui::Pos2> = preview.points.iter().map(|&(t, v)| at(t, v)).collect();
        painter.add(egui::Shape::line(
            points,
            egui::Stroke::new(1.5, visuals.hyperlink_color),
        ));
        if let Some(text) = preview.range_text() {
            ui.weak(text);
        }
    }
    if !preview.note.is_empty() {
        ui.weak(&preview.note);
    }
}
