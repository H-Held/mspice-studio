// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

use std::fmt;
use std::path::PathBuf;

use crate::{Action, Version};

/// Errors with stable codes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidVersion {
        text: String,
    },
    UnsupportedMajor {
        version: Version,
        supported: u32,
    },
    ActionNotAvailable {
        action: Action,
    },
    Start {
        reason: String,
    },
    InvalidProjectName {
        name: String,
    },
    ProjectFolderNotEmpty {
        path: PathBuf,
    },
    NotAProject {
        path: PathBuf,
        reason: Option<String>,
    },
    UnsupportedProjectFormat {
        version: Version,
        supported: u32,
    },
    CannotWrite {
        path: PathBuf,
        reason: String,
    },
    EngineNotFound {
        program: String,
    },
    RunFailed {
        line: String,
    },
    RunActive,
    CannotStartEngine {
        path: PathBuf,
        reason: String,
    },
    CaseNotFound {
        path: PathBuf,
    },
}

impl Error {
    /// Stable error code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidVersion { .. } => "STU001",
            Self::UnsupportedMajor { .. } => "STU002",
            Self::ActionNotAvailable { .. } => "STU003",
            Self::Start { .. } => "STU004",
            Self::InvalidProjectName { .. } => "STU010",
            Self::ProjectFolderNotEmpty { .. } => "STU011",
            Self::NotAProject { .. } => "STU012",
            Self::UnsupportedProjectFormat { .. } => "STU013",
            Self::CannotWrite { .. } => "STU014",
            Self::EngineNotFound { .. } => "STU030",
            Self::RunFailed { .. } => "STU031",
            Self::RunActive => "STU032",
            Self::CannotStartEngine { .. } => "STU033",
            Self::CaseNotFound { .. } => "STU034",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidVersion { text } => {
                write!(f, "invalid version '{text}', expected MAJOR.MINOR")
            }
            Self::UnsupportedMajor { version, supported } => write!(
                f,
                "version {version} is not supported, supported versions are {supported}.x"
            ),
            Self::ActionNotAvailable { action } => {
                write!(f, "action '{action}' is not available")
            }
            Self::Start { reason } => write!(f, "cannot start: {reason}"),
            Self::InvalidProjectName { name } => write!(
                f,
                "invalid project name '{name}': use 1 to 64 letters, digits, '-', '_' or space"
            ),
            Self::ProjectFolderNotEmpty { path } => write!(
                f,
                "cannot create project: '{}' is not empty",
                path.display()
            ),
            Self::NotAProject { path, reason } => {
                write!(
                    f,
                    "'{}' is not an MSpice Studio project (studio-project.toml missing)",
                    path.display()
                )?;
                match reason {
                    Some(reason) => write!(f, " : {reason}"),
                    None => Ok(()),
                }
            }
            Self::UnsupportedProjectFormat { version, supported } => write!(
                f,
                "project format {version} is not supported, supported formats are {supported}.x"
            ),
            Self::CannotWrite { path, reason } => {
                write!(f, "cannot write '{}': {reason}", path.display())
            }
            Self::EngineNotFound { program } => write!(
                f,
                "cannot find the MSpice engine program '{program}'. Set its path in Settings or the environment variable MSPICE_BIN"
            ),
            Self::RunFailed { line } => write!(f, "simulation failed: {line}"),
            Self::RunActive => f.write_str("a simulation is already running"),
            Self::CannotStartEngine { path, reason } => {
                write!(f, "cannot start '{}': {reason}", path.display())
            }
            Self::CaseNotFound { path } => write!(f, "case '{}' not found", path.display()),
        }
    }
}

impl std::error::Error for Error {}
