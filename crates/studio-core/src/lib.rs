// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

//! State, actions, version check and errors of MSpice Studio. No GUI code.

mod about;
mod error;
mod state;
mod version;

pub use about::about_lines;
pub use error::Error;
pub use state::{Action, State};
pub use version::Version;
