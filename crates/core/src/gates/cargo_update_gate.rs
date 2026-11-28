// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

// A stage's first step while a repository's tools are in development: the lock
// file moves to the newest compatible version of every dependency, so the tests
// run against what a fresh `cargo install` would resolve, and a fixed advisory
// arrives without anyone asking for it. A requirement in a manifest never
// moves; what the lock file does is committed on its own.
pub struct CargoUpdateGate<'a> {
    runner: &'a dyn CommandRunner,
    manifest_path: String,
}

impl<'a> CargoUpdateGate<'a> {
    pub fn new(runner: &'a dyn CommandRunner, manifest_path: String) -> Self {
        Self {
            runner,
            manifest_path,
        }
    }
}

impl Gate for CargoUpdateGate<'_> {
    fn label(&self) -> String {
        String::from("Update")
    }

    fn run(&self) -> Result<(), GateFailure> {
        let args = vec![
            String::from("update"),
            String::from("--manifest-path"),
            self.manifest_path.clone(),
        ];
        match self.runner.run_streaming("cargo", &args)? {
            Some(0) => Ok(()),
            code => Err(GateFailure::CouldNotRun { exit_code: code }),
        }
    }
}
