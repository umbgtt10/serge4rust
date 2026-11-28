// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::process::command_outcome::CommandOutcome;
use crate::process::command_runner::CommandRunner;
use crate::process::directory_runner::DirectoryRunner;
use crate::process::launch_failure::LaunchFailure;
use crate::process::search_path::SearchPath;
use std::env::var_os;
use std::process::Command;

// The operating system's processes, each started with the environment it
// inherits and, beside it, the variables this runner was given: a value a
// repository hands every process it starts -- the name of a run whose logs
// they write, say -- reaches them that way, with no variable of this
// process's own set.
pub struct SystemCommandRunner {
    environment: Vec<(String, String)>,
}

impl SystemCommandRunner {
    pub fn new() -> Self {
        Self::with_environment(Vec::new())
    }

    pub fn with_environment(environment: Vec<(String, String)>) -> Self {
        Self { environment }
    }

    fn command(&self, program: &str, args: &[String]) -> Command {
        let mut command = Command::new(program);
        command.args(args).envs(
            self.environment
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_str())),
        );
        command
    }

    fn stream(mut command: Command, program: &str) -> Result<Option<i32>, LaunchFailure> {
        command
            .status()
            .map(|status| status.code())
            .map_err(|error| LaunchFailure::new(program, &error.to_string()))
    }
}

impl Default for SystemCommandRunner {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandRunner for SystemCommandRunner {
    fn is_available(&self, binary_name: &str) -> bool {
        SearchPath::new(var_os("PATH"))
            .locate(binary_name)
            .is_some()
    }

    fn run_streaming(&self, program: &str, args: &[String]) -> Result<Option<i32>, LaunchFailure> {
        Self::stream(self.command(program, args), program)
    }

    fn run_capturing(
        &self,
        program: &str,
        args: &[String],
    ) -> Result<CommandOutcome, LaunchFailure> {
        let output = self
            .command(program, args)
            .output()
            .map_err(|error| LaunchFailure::new(program, &error.to_string()))?;

        Ok(CommandOutcome::new(
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ))
    }
}

// A process started in a directory of the caller's choosing, with the same
// environment as every other process this runner starts. A directory that is
// not there is a program that never started.
impl DirectoryRunner for SystemCommandRunner {
    fn run_streaming_in(
        &self,
        directory: &str,
        program: &str,
        args: &[String],
    ) -> Result<Option<i32>, LaunchFailure> {
        let mut command = self.command(program, args);
        command.current_dir(directory);
        Self::stream(command, program)
    }
}
