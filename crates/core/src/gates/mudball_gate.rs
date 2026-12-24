// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const BASELINE: &str = "mudball4rust-baseline.json";
const BINARY: &str = "cargo-mudball4rust";
const ENTANGLED: i32 = 2;

pub struct MudballGate<'a> {
    runner: &'a dyn CommandRunner,
    manifest_path: String,
}

impl<'a> MudballGate<'a> {
    pub fn new(runner: &'a dyn CommandRunner, manifest_path: String) -> Self {
        Self {
            runner,
            manifest_path,
        }
    }
}

impl Gate for MudballGate<'_> {
    fn label(&self) -> String {
        String::from("Dependency DAG")
    }

    fn run(&self) -> Result<(), GateFailure> {
        if !self.runner.is_available(BINARY) {
            return Err(GateFailure::NotInstalled {
                binary: String::from(BINARY),
            });
        }

        // mudball4rust reads its baseline and its configuration beside the
        // manifest. 2 is an offence or a figure risen beyond that baseline; 1 is
        // a workspace it could not judge, which means it measured nothing.
        let args = [
            String::from("mudball4rust"),
            String::from("--manifest-path"),
            self.manifest_path.clone(),
        ];
        match self.runner.run_streaming("cargo", &args)? {
            Some(0) => Ok(()),
            Some(ENTANGLED) => Err(GateFailure::Entangled {
                baseline: String::from(BASELINE),
            }),
            code => Err(GateFailure::CouldNotRun { exit_code: code }),
        }
    }
}
