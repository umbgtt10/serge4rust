// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::cargo_subcommand::CargoSubcommand;
use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const RULE_BROKEN: i32 = 2;
const SUBCOMMAND: &str = "stern4rust";

pub struct SternGate<'a> {
    subcommand: CargoSubcommand<'a>,
}

impl<'a> SternGate<'a> {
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

impl Gate for SternGate<'_> {
    fn label(&self) -> String {
        String::from("House rules")
    }

    fn run(&self) -> Result<(), GateFailure> {
        // 2 is a rule broken; anything else non-zero is the tool failing to
        // run at all. Kept apart so a bad manifest cannot read as a clean
        // codebase.
        match self.subcommand.run()? {
            Some(0) => Ok(()),
            Some(RULE_BROKEN) => Err(GateFailure::RuleBroken),
            code => Err(GateFailure::CouldNotRun { exit_code: code }),
        }
    }
}
