// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const BASELINE: &str = "octopus4rust-baseline.json";
const BINARY: &str = "cargo-octopus4rust";
const KNOTTED: i32 = 2;

pub struct OctopusGate<'a> {
    runner: &'a dyn CommandRunner,
    manifest_path: String,
}

impl<'a> OctopusGate<'a> {
    pub fn new(runner: &'a dyn CommandRunner, manifest_path: String) -> Self {
        Self {
            runner,
            manifest_path,
        }
    }
}

impl Gate for OctopusGate<'_> {
    fn label(&self) -> String {
        String::from("Octopus structs")
    }

    fn run(&self) -> Result<(), GateFailure> {
        if !self.runner.is_available(BINARY) {
            return Err(GateFailure::NotInstalled {
                binary: String::from(BINARY),
            });
        }

        // octopus4rust reads its baseline and its configuration beside the
        // manifest. 2 is a body whose crossings or knot reached a threshold or
        // rose above that baseline; 1 is a workspace it could not read, which
        // means it judged nothing.
        let args = [
            String::from("octopus4rust"),
            String::from("--manifest-path"),
            self.manifest_path.clone(),
        ];
        match self.runner.run_streaming("cargo", &args)? {
            Some(0) => Ok(()),
            Some(KNOTTED) => Err(GateFailure::Knotted {
                baseline: String::from(BASELINE),
            }),
            code => Err(GateFailure::CouldNotRun { exit_code: code }),
        }
    }
}
