// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::gates::house_rules::house_rules_command::HouseRulesCommand;
use crate::process::command_runner::CommandRunner;

const SUBCOMMAND: &str = "stern4rust";

// stern4rust's house rules: the shape and the style of a workspace -- its
// layout, its manifests, its headers and how its source reads.
pub struct SternGate<'a> {
    command: HouseRulesCommand<'a>,
}

impl<'a> SternGate<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        manifest_path: String,
        packages: Vec<String>,
    ) -> Self {
        Self {
            command: HouseRulesCommand::new(runner, SUBCOMMAND, manifest_path, packages),
        }
    }
}

impl Gate for SternGate<'_> {
    fn label(&self) -> String {
        String::from("House rules")
    }

    fn run(&self) -> Result<(), GateFailure> {
        self.command.run()
    }
}
