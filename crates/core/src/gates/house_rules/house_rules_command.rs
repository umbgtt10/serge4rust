// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::cargo_subcommand::CargoSubcommand;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const RULE_BROKEN: i32 = 2;

// A house-rules tool -- stern4rust, grout4rust, shuck4rust -- run as a cargo
// subcommand over packages of a manifest. All three state their verdict the
// same way: 0 clean, 2 a rule broken, and anything else non-zero the tool
// failing to run at all. Kept apart so a bad manifest cannot read as a clean
// codebase.
pub struct HouseRulesCommand<'a> {
    subcommand: CargoSubcommand<'a>,
}

impl<'a> HouseRulesCommand<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        tool: &str,
        manifest_path: String,
        packages: Vec<String>,
    ) -> Self {
        Self {
            subcommand: CargoSubcommand::new(runner, tool, manifest_path, packages),
        }
    }

    pub fn run(&self) -> Result<(), GateFailure> {
        match self.subcommand.run()? {
            Some(0) => Ok(()),
            Some(RULE_BROKEN) => Err(GateFailure::RuleBroken),
            code => Err(GateFailure::CouldNotRun { exit_code: code }),
        }
    }
}
