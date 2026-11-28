// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::cargo_metadata::CargoMetadata;
use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;
use crate::shear::ignore_reasons::IgnoreReasons;
use std::path::Path;

const BINARY: &str = "cargo-shear";
const FOUND: i32 = 1;

// Every declared dependency is one the code uses, in the section that uses it.
// The exceptions are read first: one without its reason fails the gate before
// cargo-shear runs, since cargo-shear would honour it.
pub struct ShearGate<'a> {
    runner: &'a dyn CommandRunner,
    metadata: CargoMetadata<'a>,
    manifest_path: String,
}

impl<'a> ShearGate<'a> {
    pub fn new(runner: &'a dyn CommandRunner, manifest_path: String) -> Self {
        Self {
            runner,
            metadata: CargoMetadata::new(runner, manifest_path.clone()),
            manifest_path,
        }
    }

    fn explained(&self) -> Result<(), GateFailure> {
        let document = self.metadata.read()?;
        let ignores = IgnoreReasons::new()
            .unexplained(&document)
            .map_err(|error| GateFailure::MetadataUnreadable {
                reason: error.to_string(),
            })?;
        if ignores.is_empty() {
            Ok(())
        } else {
            Err(GateFailure::UnexplainedIgnores { ignores })
        }
    }

    fn workspace_root(&self) -> String {
        Path::new(&self.manifest_path)
            .parent()
            .map(|root| root.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}

impl Gate for ShearGate<'_> {
    fn label(&self) -> String {
        String::from("Dependencies")
    }

    fn run(&self) -> Result<(), GateFailure> {
        if !self.runner.is_available(BINARY) {
            return Err(GateFailure::NotInstalled {
                binary: String::from(BINARY),
            });
        }
        self.explained()?;

        // --locked: the gate reads the lock file and never writes it.
        // --deny-warnings: an optional dependency no feature's code uses fails
        // as an unused one does.
        let args = vec![
            String::from("shear"),
            String::from("--locked"),
            String::from("--deny-warnings"),
            self.workspace_root(),
        ];

        // 1 is cargo-shear's own finding; 2, or anything else, is the tool
        // failing to run, so it judged nothing.
        match self.runner.run_streaming("cargo", &args)? {
            Some(0) => Ok(()),
            Some(FOUND) => Err(GateFailure::UnusedDependency),
            code => Err(GateFailure::CouldNotRun { exit_code: code }),
        }
    }
}
