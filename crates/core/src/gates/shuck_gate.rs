// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::gates::house_rules::house_rules_command::HouseRulesCommand;
use crate::process::command_runner::CommandRunner;

const SUBCOMMAND: &str = "shuck4rust";

// shuck4rust's house rules: the tests of a workspace and their reach -- how each test is written, and what calls each public item.
pub struct ShuckGate<'a> {
    command: HouseRulesCommand<'a>,
}

impl<'a> ShuckGate<'a> {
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

impl Gate for ShuckGate<'_> {
    fn label(&self) -> String {
        String::from("Test rules")
    }

    fn run(&self) -> Result<(), GateFailure> {
        self.command.run()
    }
}
