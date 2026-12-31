// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use std::path::{Path, PathBuf};

use crate::{
    Action, Error, Example, FileChooser, ImportButton, ImportResult, Project, Recent, RecentEntry,
    State, copy_example, import_files,
};

/// Asks the user for a folder. The GUI uses a native dialog, tests a fixed
/// path.
pub trait FolderDialog {
    /// `None`: the user cancelled.
    fn pick_folder(&mut self, title: &str) -> Option<PathBuf>;
}

/// Title of the folder dialog for a new project.
pub const NEW_PROJECT_TITLE: &str = "Choose where to make the new project";

/// Title of the folder dialog for the copy of an example.
pub const COPY_EXAMPLE_TITLE: &str = "Folder for the copy of the example";

/// Title of the folder dialog for opening a project.
pub const OPEN_PROJECT_TITLE: &str = "Open project folder";

/// Most import results kept for the open project; older ones are dropped.
pub const IMPORT_RESULTS_MAX: usize = 100;

/// Application state with the open project and the recent-projects list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Workspace {
    state: State,
    project: Option<Project>,
    new_project_parent: Option<PathBuf>,
    error: Option<Error>,
    recent: Recent,
    recent_file: Option<PathBuf>,
    /// Files and folders of the project folders, read again after each
    /// project change and import.
    tree: Vec<(&'static str, Vec<String>)>,
    import_results: Vec<ImportResult>,
}

impl Workspace {
    /// Loads the recent-projects list from `recent_file`. `None`: no list is
    /// read or written.
    pub fn new(recent_file: Option<PathBuf>) -> Self {
        let recent = recent_file.as_deref().map(Recent::load).unwrap_or_default();
        Self {
            recent,
            recent_file,
            ..Self::default()
        }
    }

    pub const fn state(&self) -> &State {
        &self.state
    }

    pub const fn project(&self) -> Option<&Project> {
        self.project.as_ref()
    }

    /// Folder chosen for a new project while the name is asked.
    pub fn new_project_parent(&self) -> Option<&Path> {
        self.new_project_parent.as_deref()
    }

    /// Last error of a project action, shown until the next action.
    pub const fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// Project folders with their entries, for the project tree.
    pub fn tree(&self) -> &[(&'static str, Vec<String>)] {
        &self.tree
    }

    /// Import results of the open project, one per chosen file, oldest
    /// first, at most `IMPORT_RESULTS_MAX`.
    pub fn import_results(&self) -> &[ImportResult] {
        &self.import_results
    }

    /// Import buttons need an open project.
    pub const fn can_import(&self) -> bool {
        !self.state.quit_requested() && self.project.is_some()
    }

    /// Asks `chooser` for files and imports them through `button` into the
    /// open project. Cancel changes nothing. Without a project the chooser is
    /// not asked.
    pub fn import(
        &mut self,
        button: ImportButton,
        chooser: &mut dyn FileChooser,
    ) -> Result<(), Error> {
        if !self.can_import() {
            return Err(Error::ImportNeedsProject);
        }
        let Some(project) = &self.project else {
            return Err(Error::ImportNeedsProject);
        };
        let paths = chooser.pick_files(button.title(), button.extensions());
        if paths.is_empty() {
            return Ok(());
        }
        self.import_results
            .extend(import_files(project.dir(), button, &paths));
        let over = self.import_results.len().saturating_sub(IMPORT_RESULTS_MAX);
        self.import_results.drain(..over);
        self.tree = project.entries();
        Ok(())
    }

    pub fn recent_entries(&self) -> Vec<RecentEntry> {
        self.recent.entries()
    }

    pub const fn is_available(&self, action: Action) -> bool {
        match action {
            Action::NewProject | Action::OpenProject => !self.state.quit_requested(),
            Action::CloseProject => !self.state.quit_requested() && self.project.is_some(),
            Action::OpenAbout | Action::CloseAbout | Action::Quit => {
                self.state.is_available(action)
            }
        }
    }

    /// Runs an action. Project actions ask `dialog` for a folder. An error
    /// leaves the state unchanged.
    pub fn apply(&mut self, action: Action, dialog: &mut dyn FolderDialog) -> Result<(), Error> {
        if !self.is_available(action) {
            return Err(Error::ActionNotAvailable { action });
        }
        match action {
            Action::NewProject => {
                if let Some(parent) = dialog.pick_folder(NEW_PROJECT_TITLE) {
                    self.error = None;
                    self.new_project_parent = Some(parent);
                }
            }
            Action::OpenProject => {
                if let Some(dir) = dialog.pick_folder(OPEN_PROJECT_TITLE) {
                    self.open(&dir);
                }
            }
            Action::CloseProject => {
                self.project = None;
                self.error = None;
                self.tree.clear();
                self.import_results.clear();
            }
            Action::OpenAbout | Action::CloseAbout | Action::Quit => self.state.apply(action)?,
        }
        Ok(())
    }

    /// Makes the project `name` in the chosen folder. On error the name
    /// question stays open and shows the error.
    pub fn create_project(&mut self, name: &str) {
        let Some(parent) = self.new_project_parent.clone() else {
            return;
        };
        match Project::create(&parent, name) {
            Ok(project) => {
                self.new_project_parent = None;
                self.set_project(project);
            }
            Err(error) => self.error = Some(error),
        }
    }

    /// Copies `example` as a new project into a folder that `dialog` asks for
    /// and opens it (studio#011). `false`: cancelled or an error; the current
    /// project stays.
    pub fn open_example(
        &mut self,
        example: &Example,
        emu: Option<&Path>,
        dialog: &mut dyn FolderDialog,
    ) -> bool {
        let Some(parent) = dialog.pick_folder(COPY_EXAMPLE_TITLE) else {
            return false;
        };
        match copy_example(example, &parent, emu) {
            Ok(project) => {
                self.new_project_parent = None;
                self.set_project(project);
                true
            }
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }

    /// Closes the name question without making anything.
    pub fn cancel_new_project(&mut self) {
        self.new_project_parent = None;
        self.error = None;
    }

    /// Opens the project in `dir`. On error the current project stays.
    pub fn open(&mut self, dir: &Path) {
        match Project::open(dir) {
            Ok(project) => self.set_project(project),
            Err(error) => self.error = Some(error),
        }
    }

    /// Sets the core setting of the open project and saves it (studio#006).
    /// No project: nothing happens. A save error (`STU014`) is returned; the
    /// value is still used for this session.
    pub fn set_threads(&mut self, threads: crate::Threads) -> Result<(), Error> {
        self.project
            .as_mut()
            .map_or(Ok(()), |project| project.set_threads(threads))
    }

    /// Removes `path` from the recent list. Nothing is deleted from disk.
    pub fn remove_recent(&mut self, path: &Path) {
        self.recent.remove(path);
        self.save_recent();
    }

    fn set_project(&mut self, project: Project) {
        self.recent.add(project.dir().to_path_buf());
        self.tree = project.entries();
        self.import_results.clear();
        self.project = Some(project);
        self.error = None;
        self.save_recent();
    }

    fn save_recent(&self) {
        // A broken or unwritable recent file must never stop the user.
        if let Some(file) = &self.recent_file {
            let _ = self.recent.save(file);
        }
    }
}
