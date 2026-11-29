// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

use std::fmt;

use crate::{Action, Version};

/// Errors with stable codes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidVersion { text: String },
    UnsupportedMajor { version: Version, supported: u32 },
    ActionNotAvailable { action: Action },
    Start { reason: String },
}

impl Error {
    /// Stable error code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidVersion { .. } => "STU001",
            Self::UnsupportedMajor { .. } => "STU002",
            Self::ActionNotAvailable { .. } => "STU003",
            Self::Start { .. } => "STU004",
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
        }
    }
}

impl std::error::Error for Error {}
