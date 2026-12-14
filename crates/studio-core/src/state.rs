// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use std::fmt;

use crate::Error;

/// What the user can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    NewProject,
    OpenProject,
    CloseProject,
    OpenAbout,
    CloseAbout,
    Quit,
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NewProject => "New project",
            Self::OpenProject => "Open project",
            Self::CloseProject => "Close project",
            Self::OpenAbout => "About",
            Self::CloseAbout => "Close about",
            Self::Quit => "Quit",
        })
    }
}

/// State of the application.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    about_open: bool,
    quit_requested: bool,
}

impl State {
    pub const fn about_open(&self) -> bool {
        self.about_open
    }

    pub const fn quit_requested(&self) -> bool {
        self.quit_requested
    }

    pub const fn is_available(&self, action: Action) -> bool {
        !self.quit_requested
            && match action {
                Action::OpenAbout => !self.about_open,
                Action::CloseAbout => self.about_open,
                Action::Quit => true,
                // Need a project or a dialog: see `Workspace`.
                Action::NewProject | Action::OpenProject | Action::CloseProject => false,
            }
    }

    /// Runs an action. An error leaves the state unchanged.
    pub fn apply(&mut self, action: Action) -> Result<(), Error> {
        if !self.is_available(action) {
            return Err(Error::ActionNotAvailable { action });
        }
        match action {
            Action::OpenAbout => self.about_open = true,
            Action::CloseAbout => self.about_open = false,
            Action::Quit => self.quit_requested = true,
            Action::NewProject | Action::OpenProject | Action::CloseProject => {}
        }
        Ok(())
    }
}
