// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const BINARY_PREFIX: &str = "cargo-";

// A cargo subcommand a gate streams over packages of a manifest -- `cargo
// <subcommand> --manifest-path <manifest> --package <each>` -- once its
// binary, cargo-<subcommand>, is found installed. What its exit code means is
// the gate's to say.
pub struct CargoSubcommand<'a> {
    runner: &'a dyn CommandRunner,
    subcommand: String,
    manifest_path: String,
    packages: Vec<String>,
}

impl<'a> CargoSubcommand<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        subcommand: &str,
        manifest_path: String,
        packages: Vec<String>,
    ) -> Self {
        Self {
            runner,
            subcommand: String::from(subcommand),
            manifest_path,
            packages,
        }
    }

    pub fn run(&self) -> Result<Option<i32>, GateFailure> {
        let binary = format!("{BINARY_PREFIX}{}", self.subcommand);
        if !self.runner.is_available(&binary) {
            return Err(GateFailure::NotInstalled { binary });
        }

        let mut args = vec![
            self.subcommand.clone(),
            String::from("--manifest-path"),
            self.manifest_path.clone(),
        ];
        for package in &self.packages {
            args.push(String::from("--package"));
            args.push(package.clone());
        }

        Ok(self.runner.run_streaming("cargo", &args)?)
    }
}
