// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::process::launch_failure::LaunchFailure;

// A program started in a directory of the caller's choosing, its output
// streamed: a gate that runs a tool inside a fixture's workspace, as a user
// would, where a CommandRunner starts every program in the caller's own
// directory. A trait of its own, so a CommandRunner a repository implements
// needs nothing new.
pub trait DirectoryRunner {
    fn run_streaming_in(
        &self,
        directory: &str,
        program: &str,
        args: &[String],
    ) -> Result<Option<i32>, LaunchFailure>;
}
