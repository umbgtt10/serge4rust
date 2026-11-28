// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::process::launch_failure::LaunchFailure;
use std::fmt;

// Why the library's crates could not be scored: git or cargo would not start,
// a command they ran failed -- named, with what it wrote to stderr -- a tool's
// report could not be read, or no crate under the library's directory is
// staged to score -- or, for a library of one crate at the repository's root,
// no source file under its directory.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScoreFailure {
    Launch(LaunchFailure),
    CommandFailed { command: String, stderr: String },
    Unreadable { tool: String, reason: String },
    NoCrates { directory: String },
    NoSource { directory: String },
}

impl From<LaunchFailure> for ScoreFailure {
    fn from(failure: LaunchFailure) -> Self {
        Self::Launch(failure)
    }
}

impl fmt::Display for ScoreFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Launch(failure) => write!(formatter, "{failure}"),
            Self::CommandFailed { command, stderr } => {
                write!(formatter, "{command} failed: {stderr}")
            }
            Self::Unreadable { tool, reason } => {
                write!(formatter, "{tool}'s report is unreadable: {reason}")
            }
            Self::NoCrates { directory } => write!(
                formatter,
                "no crate under {directory}/ has a staged source file"
            ),
            Self::NoSource { directory } => {
                write!(formatter, "{directory}/ has no staged source file")
            }
        }
    }
}
