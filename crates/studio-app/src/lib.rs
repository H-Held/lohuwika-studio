// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

//! Windows and widgets of MSpice Studio. Logic lives in `studio-core`.

mod library;

use std::io::Write;
use std::path::PathBuf;

use eframe::egui;
use studio_core::{
    Action, Error, FileChooser, FolderDialog, IMPORT_NEEDS_PROJECT, ImportButton, KICAD_NOTE,
    Workspace, about_lines,
};

pub use library::{
    CHOOSE_LIBRARY_TITLE, FOLDER_LABEL, IMPORT_TITLE, LIBRARY_BUTTON, LibraryPanel, SEARCH_LABEL,
    part_line,
};

pub const TITLE: &str = "MSpice Studio";

/// Label of the project name field.
pub const NAME_LABEL: &str = "Project name";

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
    library: LibraryPanel,
}

impl App {
    /// `recent_file`: where the recent-projects list is kept, `None` for none.
    pub fn new(dialog: Box<dyn FolderDialog>, recent_file: Option<PathBuf>) -> Self {
        Self {
            workspace: Workspace::new(recent_file),
            dialog,
            chooser: Box::new(NativeChooser),
            name: String::new(),
            library: LibraryPanel::default(),
        }
    }

    /// Replaces the file dialog of the import buttons (tests: a fixed list).
    #[must_use]
    pub fn with_file_chooser(mut self, chooser: Box<dyn FileChooser>) -> Self {
        self.chooser = chooser;
        self
    }

    pub const fn workspace(&self) -> &Workspace {
        &self.workspace
    }

    /// Library panel and part editor (studio#018).
    pub const fn library(&self) -> &LibraryPanel {
        &self.library
    }

    pub const fn library_mut(&mut self) -> &mut LibraryPanel {
        &mut self.library
    }

    /// Draws one frame. Used by `eframe` and by GUI tests.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let mut action = None;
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
                });
                ui.menu_button("Help", |ui| {
                    self.menu_item(ui, Action::OpenAbout, &mut action);
                });
                if ui
                    .selectable_label(self.library.is_open(), LIBRARY_BUTTON)
                    .clicked()
                {
                    self.library.toggle();
                }
            });
        });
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
        let project_dir = self.workspace.project().map(|p| p.dir().to_path_buf());
        self.library
            .show(ui, self.dialog.as_mut(), project_dir.as_deref());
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
        if self.workspace.state().about_open() {
            let dialog = egui::Modal::new(egui::Id::unique("about")).show(ui.ctx(), |ui| {
                for line in about_lines() {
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
            if let Err(error) = self.workspace.apply(action, self.dialog.as_mut()) {
                print_error(&error_line(&error));
            }
        }
        if self.workspace.state().quit_requested() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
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

    fn project_view(&self, ui: &mut egui::Ui) {
        let Some(project) = self.workspace.project() else {
            return;
        };
        ui.heading(project.name());
        ui.weak(project.dir().display().to_string());
        egui::CollapsingHeader::new(project.name())
            .id_salt("project_tree")
            .default_open(true)
            .show(ui, |ui| {
                for (folder, names) in self.workspace.tree() {
                    ui.label(*folder);
                    ui.indent(*folder, |ui| {
                        for name in names {
                            if *folder == "kicad" {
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
                        if *folder == "kicad" && !names.is_empty() {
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

/// `error <code>: <text>`, as shown in the GUI and on stderr.
pub fn error_line(error: &Error) -> String {
    format!("error {}: {error}", error.code())
}

fn error_label(ui: &mut egui::Ui, error: &Error) {
    ui.colored_label(ui.visuals().error_fg_color, error_line(error));
}

pub fn print_error(line: &str) {
    // Nothing left to do if stderr is closed. `eprintln!` would panic.
    let _ = writeln!(std::io::stderr(), "{line}");
}
