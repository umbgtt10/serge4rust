// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

// What `cargo metadata` says of a manifest's workspace, its own packages
// alone: the document a gate reads the members' manifests from. A cargo that
// cannot read them is a gate that could not run.
pub struct CargoMetadata<'a> {
    runner: &'a dyn CommandRunner,
    manifest_path: String,
}

impl<'a> CargoMetadata<'a> {
    pub fn new(runner: &'a dyn CommandRunner, manifest_path: String) -> Self {
        Self {
            runner,
            manifest_path,
        }
    }

    pub fn read(&self) -> Result<String, GateFailure> {
        let outcome = self.runner.run_capturing(
            "cargo",
            &[
                String::from("metadata"),
                String::from("--no-deps"),
                String::from("--format-version"),
                String::from("1"),
                String::from("--manifest-path"),
                self.manifest_path.clone(),
            ],
        )?;
        if !outcome.is_success() {
            return Err(GateFailure::CouldNotRun {
                exit_code: outcome.exit_code(),
            });
        }
        Ok(String::from(outcome.stdout()))
    }
}
