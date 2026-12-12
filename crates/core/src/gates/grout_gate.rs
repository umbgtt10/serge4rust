// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::gates::house_rules::house_rules_command::HouseRulesCommand;
use crate::process::command_runner::CommandRunner;

const SUBCOMMAND: &str = "grout4rust";

// grout4rust's house rules: the design of a workspace -- how a dependency comes in, and what a type lets out.
pub struct GroutGate<'a> {
    command: HouseRulesCommand<'a>,
}

impl<'a> GroutGate<'a> {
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

impl Gate for GroutGate<'_> {
    fn label(&self) -> String {
        String::from("Design rules")
    }

    fn run(&self) -> Result<(), GateFailure> {
        self.command.run()
    }
}
