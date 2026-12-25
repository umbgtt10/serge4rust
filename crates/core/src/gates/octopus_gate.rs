// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::cargo_subcommand::CargoSubcommand;
use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const BASELINE: &str = "octopus4rust-baseline.json";
const KNOTTED: i32 = 2;
const SUBCOMMAND: &str = "octopus4rust";

pub struct OctopusGate<'a> {
    subcommand: CargoSubcommand<'a>,
}

impl<'a> OctopusGate<'a> {
    pub fn new(runner: &'a dyn CommandRunner, manifest_path: String) -> Self {
        Self {
            subcommand: CargoSubcommand::new(runner, SUBCOMMAND, manifest_path, Vec::new()),
        }
    }
}

impl Gate for OctopusGate<'_> {
    fn label(&self) -> String {
        String::from("Octopus structs")
    }

    // octopus4rust reads its baseline and its configuration beside the manifest,
    // over every member, so the subcommand names no package. 2 is a body whose
    // crossings or knot reached a threshold or rose above that baseline; 1 is a
    // workspace it could not read, which means it judged nothing.
    fn run(&self) -> Result<(), GateFailure> {
        match self.subcommand.run()? {
            Some(0) => Ok(()),
            Some(KNOTTED) => Err(GateFailure::Knotted {
                baseline: String::from(BASELINE),
            }),
            code => Err(GateFailure::CouldNotRun { exit_code: code }),
        }
    }
}
