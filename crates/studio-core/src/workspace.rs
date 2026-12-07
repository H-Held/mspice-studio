// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

use std::path::{Path, PathBuf};

use crate::{Action, Error, Project, Recent, RecentEntry, State};

/// Asks the user for a folder. The GUI uses a native dialog, tests a fixed
/// path.
pub trait FolderDialog {
    /// `None`: the user cancelled.
    fn pick_folder(&mut self, title: &str) -> Option<PathBuf>;
}

/// Title of the folder dialog for a new project.
pub const NEW_PROJECT_TITLE: &str = "Choose where to make the new project";

/// Title of the folder dialog for opening a project.
pub const OPEN_PROJECT_TITLE: &str = "Open project folder";

/// Application state with the open project and the recent-projects list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Workspace {
    state: State,
    project: Option<Project>,
    new_project_parent: Option<PathBuf>,
    error: Option<Error>,
    recent: Recent,
    recent_file: Option<PathBuf>,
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

    /// Removes `path` from the recent list. Nothing is deleted from disk.
    pub fn remove_recent(&mut self, path: &Path) {
        self.recent.remove(path);
        self.save_recent();
    }

    fn set_project(&mut self, project: Project) {
        self.recent.add(project.dir().to_path_buf());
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
