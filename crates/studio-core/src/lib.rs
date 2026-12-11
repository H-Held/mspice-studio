// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

//! State, actions, projects, version check and errors of MSpice Studio. No
//! GUI code.

mod about;
mod error;
mod project;
mod recent;
mod run;
mod settings;
mod state;
mod version;
mod workspace;

pub use about::about_lines;
pub use error::Error;
pub use project::{PROJECT_FILE, PROJECT_FOLDERS, PROJECT_FORMAT, Project, validate_name};
pub use recent::{RECENT_FILE, RECENT_MAX, Recent, RecentEntry, recent_file};
pub use run::{
    CliRunner, ENGINE_ENV, ENGINE_PROGRAM, RESULT_EXTENSION, RunControl, RunEvent, RunHandle,
    RunRequest, Runner, cases, find_engine, reserve_result, results, utc_stamp,
};
pub use settings::{SETTINGS_FILE, Settings, settings_file};
pub use state::{Action, State};
pub use version::Version;
pub use workspace::{FolderDialog, NEW_PROJECT_TITLE, OPEN_PROJECT_TITLE, Workspace};
