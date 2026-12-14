// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Library panel, part editor and import dialog (studio#018). Logic lives in
//! `studio_core::library`; this file only draws.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use studio_core::{
    CategoryNode, CheckJob, CliChecker, CurvePreview, CurveRef, Diagnostic, Error, FolderDialog,
    ImportPlan, Library, LiveCheck, LOHUWIKA_BIN_ENV, NEED_POINTS, ParamField, ParamKind,
    PartChecker, PartDoc, PartInfo, Resolution, apply_import, category_tree, curve_preview,
    find_installed_library, part_matches, plan_import, scan_library,
};

use crate::error_label;

/// Label of the library folder field.
pub const FOLDER_LABEL: &str = "Library folder";

/// Label of the search field.
pub const SEARCH_LABEL: &str = "Search (id, compatible, description)";

/// Title of the folder dialog for the library.
pub const CHOOSE_LIBRARY_TITLE: &str = "Choose a part library folder";

/// Title of the folder dialog for an import.
pub const IMPORT_TITLE: &str = "Choose a folder with parts to import";

/// Text of the menu bar button that shows and hides the panel.
pub const LIBRARY_BUTTON: &str = "Library";

/// How often the window redraws while a check is waiting or running.
const CHECK_REPAINT: Duration = Duration::from_millis(50);

/// The library panel with its editor and import dialog.
pub struct LibraryPanel {
    open: bool,
    folder: String,
    library: Option<Library>,
    error: Option<Error>,
    message: Option<String>,
    query: String,
    checker: Arc<dyn PartChecker>,
    editor: Option<PartEditor>,
    import: Option<ImportDialog>,
}

struct PartEditor {
    doc: PartDoc,
    /// Text of each field as typed.
    texts: Vec<String>,
    live: LiveCheck,
    error: Option<Error>,
    saved: bool,
}

struct ImportDialog {
    plan: ImportPlan,
    choices: Vec<Choice>,
    names: Vec<String>,
    error: Option<Error>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    Keep,
    Replace,
    Rename,
}

impl Default for LibraryPanel {
    fn default() -> Self {
        Self::new(Arc::new(CliChecker::new(None)))
    }
}

impl LibraryPanel {
    /// The folder starts at the `library/` of the LoHuWiKa installation, if
    /// found next to `LOHUWIKA_BIN` or in `PATH`.
    pub fn new(checker: Arc<dyn PartChecker>) -> Self {
        Self::with_checker_and_path(checker, None)
    }

    /// `lohuwika_path` setting (studio#004, studio#025): `lohuwika-libcheck` and
    /// the start folder `library/` are looked for next to it first, then
    /// next to `LOHUWIKA_BIN`, then in `PATH`.
    pub fn with_lohuwika_path(lohuwika_path: Option<PathBuf>) -> Self {
        let checker = Arc::new(CliChecker::new(lohuwika_path.clone()));
        Self::with_checker_and_path(checker, lohuwika_path.as_deref())
    }

    fn with_checker_and_path(checker: Arc<dyn PartChecker>, lohuwika_path: Option<&Path>) -> Self {
        let installed = find_installed_library(
            lohuwika_path,
            std::env::var_os(LOHUWIKA_BIN_ENV).as_deref(),
            std::env::var_os("PATH").as_deref(),
        );
        Self {
            open: false,
            folder: installed
                .map(|dir| dir.display().to_string())
                .unwrap_or_default(),
            library: None,
            error: None,
            message: None,
            query: String::new(),
            checker,
            editor: None,
            import: None,
        }
    }

    /// Checker for the editor; used from the next opened part.
    pub fn set_checker(&mut self, checker: Arc<dyn PartChecker>) {
        self.checker = checker;
    }

    /// `lohuwika_path` setting (studio#004): where `lohuwika-libcheck` is looked
    /// for first.
    pub fn set_lohuwika_path(&mut self, lohuwika_path: Option<PathBuf>) {
        self.checker = Arc::new(CliChecker::new(lohuwika_path));
    }

    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open && self.library.is_none() && self.error.is_none() && !self.folder.is_empty() {
            self.load();
        }
    }

    pub const fn library(&self) -> Option<&Library> {
        self.library.as_ref()
    }

    /// Error shown in the status bar.
    pub const fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// Part open in the editor.
    pub fn part(&self) -> Option<&PartDoc> {
        self.editor.as_ref().map(|editor| &editor.doc)
    }

    /// Reads the folder in the field. On error the panel is empty.
    pub fn load(&mut self) {
        let dir = PathBuf::from(self.folder.trim());
        self.message = None;
        match scan_library(&dir) {
            Ok(library) => {
                self.library = Some(library);
                self.error = None;
            }
            Err(error) => {
                self.library = None;
                self.error = Some(error);
            }
        }
    }

    /// Sets the folder field and reads it.
    pub fn open_folder(&mut self, dir: &Path) {
        self.folder = dir.display().to_string();
        self.open = true;
        self.load();
    }

    /// Opens `file` in the editor and checks it at once.
    pub fn open_part(&mut self, file: &Path) {
        match PartDoc::open(file) {
            Ok(doc) => {
                let mut live = LiveCheck::new(Arc::clone(&self.checker));
                live.check_now(Instant::now());
                self.editor = Some(PartEditor {
                    texts: doc.fields().iter().map(|f| f.value.clone()).collect(),
                    doc,
                    live,
                    error: None,
                    saved: false,
                });
            }
            Err(error) => self.error = Some(error),
        }
    }

    /// Draws the panel (left), its status bar (bottom) and its windows. Call
    /// before the central panel.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        dialog: &mut dyn FolderDialog,
        project_dir: Option<&Path>,
    ) {
        if self.open {
            egui::Panel::bottom("library_status").show(ui, |ui| self.status_bar(ui));
            egui::Panel::left("library")
                .resizable(true)
                .default_size(340.0)
                .show(ui, |ui| self.browser(ui, dialog, project_dir));
        }
        self.editor_window(ui);
        self.import_window(ui);
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        if let Some(error) = &self.error {
            error_label(ui, error);
        } else if let Some(message) = &self.message {
            ui.label(message);
        } else if let Some(library) = &self.library {
            ui.label(format!(
                "{} parts in {}",
                library.parts.len(),
                library.dir.display()
            ));
        } else {
            ui.weak("No library folder chosen");
        }
    }

    fn browser(
        &mut self,
        ui: &mut egui::Ui,
        dialog: &mut dyn FolderDialog,
        project_dir: Option<&Path>,
    ) {
        ui.heading("Library");
        let label = ui.label(FOLDER_LABEL);
        let field = ui
            .text_edit_singleline(&mut self.folder)
            .labelled_by(label.id);
        let mut load = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.horizontal(|ui| {
            if ui.button("Choose folder").clicked()
                && let Some(dir) = dialog.pick_folder(CHOOSE_LIBRARY_TITLE)
            {
                self.folder = dir.display().to_string();
                load = true;
            }
            load |= ui.button("Load").clicked();
            if let Some(project) = project_dir
                && ui.button("Project library").clicked()
            {
                self.folder = project.join("libraries").display().to_string();
                load = true;
            }
        });
        if load {
            self.load();
        }
        if ui
            .add_enabled(self.library.is_some(), egui::Button::new("Import parts"))
            .clicked()
            && let Some(source) = dialog.pick_folder(IMPORT_TITLE)
        {
            self.start_import(&source);
        }
        ui.separator();
        let label = ui.label(SEARCH_LABEL);
        ui.text_edit_singleline(&mut self.query)
            .labelled_by(label.id);
        let Some(library) = &self.library else {
            return;
        };
        if !library.unreadable.is_empty() {
            let list = library
                .unreadable
                .iter()
                .map(|(file, reason)| format!("{}: {reason}", file.display()))
                .collect::<Vec<_>>()
                .join("\n");
            ui.weak(format!(
                "{} files could not be read",
                library.unreadable.len()
            ))
            .on_hover_text(list);
        }
        let shown: Vec<usize> = (0..library.parts.len())
            .filter(|&index| part_matches(&library.parts[index], &self.query))
            .collect();
        if shown.is_empty() {
            ui.weak("No parts match");
        }
        let tree = category_tree(&library.parts, &shown);
        let selected = self.editor.as_ref().map(|e| e.doc.file().to_path_buf());
        let mut open = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for node in &tree {
                category_ui(ui, node, "", &library.parts, selected.as_deref(), &mut open);
            }
        });
        if let Some(file) = open {
            self.open_part(&file);
        }
    }

    fn start_import(&mut self, source: &Path) {
        let Some(library) = &self.library else {
            return;
        };
        match plan_import(&library.dir, source) {
            Ok(plan) => {
                let count = plan.conflicts.len();
                self.import = Some(ImportDialog {
                    names: plan
                        .conflicts
                        .iter()
                        .map(|c| format!("{}_imported", c.incoming.id))
                        .collect(),
                    plan,
                    choices: vec![Choice::Keep; count],
                    error: None,
                });
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn import_window(&mut self, ui: &mut egui::Ui) {
        let Some(import) = self.import.as_mut() else {
            return;
        };
        let mut run = false;
        let mut cancel = false;
        egui::Window::new("Import parts")
            .id(egui::Id::unique("import_parts"))
            .collapsible(false)
            .show(ui.ctx(), |ui| {
                ui.label(format!("From: {}", import.plan.source.display()));
                ui.label("New parts");
                if import.plan.new_parts.is_empty() {
                    ui.weak("none");
                }
                for part in &import.plan.new_parts {
                    ui.label(&part.id);
                }
                ui.separator();
                ui.label("Conflicts (same id)");
                if import.plan.conflicts.is_empty() {
                    ui.weak("none");
                }
                for (index, conflict) in import.plan.conflicts.iter().enumerate() {
                    let id = &conflict.incoming.id;
                    ui.horizontal(|ui| {
                        ui.label(id);
                        if conflict.identical {
                            ui.weak("identical");
                        }
                    });
                    ui.horizontal(|ui| {
                        let choice = &mut import.choices[index];
                        ui.radio_value(choice, Choice::Keep, "Keep");
                        ui.radio_value(choice, Choice::Replace, "Replace");
                        ui.radio_value(choice, Choice::Rename, "Rename");
                    });
                    if import.choices[index] == Choice::Rename {
                        let label = ui.label(format!("New id for {id}"));
                        ui.text_edit_singleline(&mut import.names[index])
                            .labelled_by(label.id);
                    }
                }
                if let Some(error) = &import.error {
                    error_label(ui, error);
                }
                ui.horizontal(|ui| {
                    run = ui.button("Import").clicked();
                    cancel = ui.button("Cancel").clicked();
                });
            });
        if cancel {
            self.import = None;
        } else if run {
            let resolutions: Vec<Resolution> = import
                .choices
                .iter()
                .zip(&import.names)
                .map(|(choice, name)| match choice {
                    Choice::Keep => Resolution::Keep,
                    Choice::Replace => Resolution::Replace,
                    Choice::Rename => Resolution::Rename(name.trim().to_string()),
                })
                .collect();
            match apply_import(&import.plan, &resolutions) {
                Ok(report) => {
                    self.import = None;
                    self.load();
                    self.message = Some(format!(
                        "Import done: {} added, {} replaced, {} kept",
                        report.added.len(),
                        report.replaced.len(),
                        report.kept.len()
                    ));
                }
                Err(error) => import.error = Some(error),
            }
        }
    }

    fn editor_window(&mut self, ui: &mut egui::Ui) {
        let Some(editor) = self.editor.as_mut() else {
            return;
        };
        let now = Instant::now();
        editor.live.poll(now, || CheckJob::of(&editor.doc));
        if editor.live.is_busy() {
            ui.ctx().request_repaint_after(CHECK_REPAINT);
        }
        let mut close = false;
        egui::Window::new(format!("Part {}", editor.doc.id()))
            .id(egui::Id::unique("part_editor"))
            .default_width(460.0)
            .show(ui.ctx(), |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    close = editor.ui(ui, now);
                });
            });
        if close {
            self.editor = None;
        }
    }
}

/// One category with its sub-categories and parts.
fn category_ui(
    ui: &mut egui::Ui,
    node: &CategoryNode,
    parent: &str,
    parts: &[PartInfo],
    selected: Option<&Path>,
    open: &mut Option<PathBuf>,
) {
    let path = format!("{parent}/{}", node.name);
    egui::CollapsingHeader::new(&node.name)
        .id_salt(("library_category", &path))
        .default_open(true)
        .show(ui, |ui| {
            for child in &node.children {
                category_ui(ui, child, &path, parts, selected, open);
            }
            for &index in &node.parts {
                let Some(part) = parts.get(index) else {
                    continue;
                };
                let is_selected = selected == Some(part.file.as_path());
                if ui
                    .selectable_label(is_selected, &part.id)
                    .on_hover_text(&part.name)
                    .clicked()
                {
                    *open = Some(part.file.clone());
                }
                ui.weak(part_line(part));
            }
        });
}

/// `<category> | pins: p, n | <licence>`, below the part id.
pub fn part_line(part: &PartInfo) -> String {
    format!(
        "{} | pins: {} | {}",
        part.category,
        part.pins.join(", "),
        part.license
    )
}

impl PartEditor {
    /// Returns `true` when the user closes the editor.
    fn ui(&mut self, ui: &mut egui::Ui, now: Instant) -> bool {
        ui.label(format!(
            "{} ({})",
            self.doc.header("name"),
            self.doc.header("category")
        ));
        ui.weak(self.doc.file().display().to_string());
        // Buttons first: check results and findings change the height below
        // them; Save must not move away under the pointer (studio#027).
        let close = self.buttons(ui);
        ui.separator();
        let report = match self.live.result() {
            Some(Ok(report)) => Some(report.clone()),
            _ => None,
        };
        let fields = self.doc.fields().to_vec();
        if fields.is_empty() {
            ui.weak("This part has no parameters");
        }
        for (index, field) in fields.iter().enumerate() {
            let findings = report
                .as_ref()
                .and_then(|r| r.fields.get(index))
                .map(Vec::as_slice)
                .unwrap_or_default();
            if self.field_ui(ui, index, field, findings) {
                let text = self.texts[index].clone();
                self.doc.set_value(index, &text);
                self.live.changed(now);
                self.saved = false;
            }
        }
        ui.separator();
        self.check_status(ui, report.as_ref().map(|r| r.other.as_slice()));
        let base = self
            .doc
            .file()
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        for curve in self.doc.curves() {
            ui.separator();
            curve_ui(ui, &base, curve);
        }
        close
    }

    /// Save and Close, then the save result. Returns `true` on Close.
    fn buttons(&mut self, ui: &mut egui::Ui) -> bool {
        let mut close = false;
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.doc.is_modified(), egui::Button::new("Save"))
                .clicked()
            {
                match self.doc.save() {
                    Ok(()) => {
                        self.error = None;
                        self.saved = true;
                    }
                    Err(error) => self.error = Some(error),
                }
            }
            let text = if self.doc.is_modified() {
                "Close without saving"
            } else {
                "Close"
            };
            close = ui.button(text).clicked();
        });
        if let Some(error) = &self.error {
            error_label(ui, error);
        } else if self.saved {
            ui.label("Saved");
        }
        close
    }

    /// One form field. Returns `true` if the value changed.
    fn field_ui(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        field: &ParamField,
        findings: &[Diagnostic],
    ) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            let label = ui.label(&field.name);
            if let Some(help) = &field.help {
                label.clone().on_hover_text(help);
            }
            let text = &mut self.texts[index];
            match field.kind {
                ParamKind::Choice | ParamKind::Boolean => {
                    let options: Vec<String> = if field.kind == ParamKind::Boolean {
                        vec!["true".to_string(), "false".to_string()]
                    } else {
                        field.choices.clone()
                    };
                    egui::ComboBox::from_id_salt(("param", index))
                        .selected_text(text.as_str())
                        .show_ui(ui, |ui| {
                            for option in options {
                                let picked = ui.selectable_value(text, option.clone(), &option);
                                changed |= picked.changed();
                            }
                        });
                }
                ParamKind::Real | ParamKind::Integer | ParamKind::Text => {
                    changed = ui
                        .add(egui::TextEdit::singleline(text).desired_width(140.0))
                        .labelled_by(label.id)
                        .changed();
                }
            }
            if let Some(unit) = &field.unit {
                ui.label(unit);
            }
            if let Some(range) = field.range_text() {
                ui.weak(format!("range {range}"));
            }
        });
        if let Some(help) = &field.help {
            ui.weak(help);
        }
        for finding in findings {
            finding_label(ui, finding, false);
        }
        changed
    }

    /// Check state and the findings outside every field.
    fn check_status(&self, ui: &mut egui::Ui, other: Option<&[Diagnostic]>) {
        match self.live.result() {
            Some(Err(error)) => {
                error_label(ui, error);
            }
            Some(Ok(report)) => {
                let count = report.fields.iter().map(Vec::len).sum::<usize>() + report.other.len();
                if count == 0 {
                    ui.label("lohuwika-libcheck: no findings");
                } else {
                    ui.label(format!("lohuwika-libcheck: {count} findings"));
                }
            }
            None => {}
        }
        if self.live.is_busy() {
            ui.weak("Checking...");
        }
        if let Some(other) = other.filter(|other| !other.is_empty()) {
            ui.label("Other findings");
            for finding in other {
                finding_label(ui, finding, true);
            }
        }
    }
}

fn finding_label(ui: &mut egui::Ui, finding: &Diagnostic, with_line: bool) {
    let color = if finding.is_error() {
        ui.visuals().error_fg_color
    } else {
        ui.visuals().warn_fg_color
    };
    let text = if with_line && finding.line > 0 {
        format!("line {}: {}", finding.line, finding.text())
    } else {
        finding.text()
    };
    let label = ui.colored_label(color, text);
    if !finding.hint.is_empty() {
        label.on_hover_text(&finding.hint);
    }
}

/// Curve preview: plot with axis titles, or a text.
fn curve_ui(ui: &mut egui::Ui, base: &Path, curve: &CurveRef) {
    ui.label(format!("Curve {} ({})", curve.name, curve.file));
    match curve_preview(base, curve) {
        CurvePreview::Plot(points) => {
            plot(ui, &points);
            ui.label(format!("x: {}", curve.x_title()));
            ui.label(format!("y: {}", curve.y_title()));
        }
        CurvePreview::TooFewPoints => {
            ui.label(NEED_POINTS);
        }
        CurvePreview::Error(error) => {
            error_label(ui, &error);
        }
    }
}

/// Line plot with a frame and the value range at the axes.
fn plot(ui: &mut egui::Ui, points: &[[f64; 2]]) {
    let (response, painter) = ui.allocate_painter(egui::vec2(300.0, 160.0), egui::Sense::hover());
    let frame = response.rect.shrink2(egui::vec2(48.0, 16.0));
    let stroke = ui.visuals().widgets.noninteractive.fg_stroke;
    painter.rect_stroke(
        frame,
        0.0,
        egui::Stroke::new(1.0, stroke.color),
        egui::StrokeKind::Inside,
    );
    let range = |axis: usize| {
        let (min, max) = points
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |acc, p| {
                (acc.0.min(p[axis]), acc.1.max(p[axis]))
            });
        if (max - min).abs() < f64::EPSILON {
            (min - 1.0, max + 1.0)
        } else {
            (min, max)
        }
    };
    let ((x0, x1), (y0, y1)) = (range(0), range(1));
    #[allow(clippy::cast_possible_truncation)]
    let to_screen = |p: &[f64; 2]| {
        egui::pos2(
            frame.left() + ((p[0] - x0) / (x1 - x0)) as f32 * frame.width(),
            frame.bottom() - ((p[1] - y0) / (y1 - y0)) as f32 * frame.height(),
        )
    };
    let line: Vec<egui::Pos2> = points.iter().map(to_screen).collect();
    painter.add(egui::Shape::line(
        line,
        egui::Stroke::new(2.0, ui.visuals().selection.bg_fill),
    ));
    let font = egui::FontId::monospace(10.0);
    let color = stroke.color;
    let text = |pos, align, value: f64| {
        painter.text(pos, align, format!("{value:.3e}"), font.clone(), color);
    };
    text(
        frame.left_bottom() + egui::vec2(0.0, 2.0),
        egui::Align2::LEFT_TOP,
        x0,
    );
    text(
        frame.right_bottom() + egui::vec2(0.0, 2.0),
        egui::Align2::RIGHT_TOP,
        x1,
    );
    text(
        frame.left_bottom() - egui::vec2(2.0, 0.0),
        egui::Align2::RIGHT_BOTTOM,
        y0,
    );
    text(
        frame.left_top() - egui::vec2(2.0, 0.0),
        egui::Align2::RIGHT_TOP,
        y1,
    );
}
