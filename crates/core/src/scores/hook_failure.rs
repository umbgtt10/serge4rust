// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::scores::score_failure::ScoreFailure;
use std::fmt;

// Why a commit-msg hook could not score its message: the scoring failed, or
// the message file git handed it could not be read or written -- named, with
// the reason the system gave. Said as every repository's main.rs has said it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum HookFailure {
    Read { path: String, reason: String },
    Score(ScoreFailure),
    Write { path: String, reason: String },
}

impl From<ScoreFailure> for HookFailure {
    fn from(failure: ScoreFailure) -> Self {
        Self::Score(failure)
    }
}

impl fmt::Display for HookFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, reason } => write!(formatter, "could not read {path}: {reason}"),
            Self::Score(failure) => write!(formatter, "{failure}"),
            Self::Write { path, reason } => write!(formatter, "could not write {path}: {reason}"),
        }
    }
}
