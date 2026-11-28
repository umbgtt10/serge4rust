// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use std::fmt;

// How a process that ran came to its end, said plainly: the code it exited
// with, or, with none, that a signal terminated it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessEnd {
    pub exit_code: Option<i32>,
}

impl fmt::Display for ProcessEnd {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.exit_code {
            Some(code) => write!(formatter, "exit code {code}"),
            None => write!(formatter, "terminated by signal"),
        }
    }
}
