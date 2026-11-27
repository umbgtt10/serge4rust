// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::cargo_subcommand::CargoSubcommand;
use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const SUBCOMMAND: &str = "twin4rust";

pub struct TwinGate<'a> {
    subcommand: CargoSubcommand<'a>,
}

impl<'a> TwinGate<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        manifest_path: String,
        packages: Vec<String>,
    ) -> Self {
        Self {
            subcommand: CargoSubcommand::new(runner, SUBCOMMAND, manifest_path, packages),
        }
    }
}

impl Gate for TwinGate<'_> {
    fn label(&self) -> String {
        String::from("Mirrored tests")
    }

    fn run(&self) -> Result<(), GateFailure> {
        match self.subcommand.run()? {
            Some(0) => Ok(()),
            _ => Err(GateFailure::Unmirrored),
        }
    }
}
