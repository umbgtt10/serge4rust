// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const BINARY: &str = "cargo-llvm-cov";

// The coverage data an earlier run left, cleared before a gate measures.
// cargo-llvm-cov reports every test binary under its directory named for any
// workspace member, and cleans before a run only the packages that run names:
// a binary another run left -- another package's, built against older sources,
// or another compiler's -- is read with the fresh profiles, its copy of each
// function at the lines it had then. The whole directory goes, not
// `--workspace`'s part of it: that part is what the current cargo's own layout
// names, and binaries built under another layout -- 1.99's beside 1.100's --
// survive it.
pub struct CoverageClear<'a> {
    runner: &'a dyn CommandRunner,
    manifest_path: String,
}

impl<'a> CoverageClear<'a> {
    pub fn new(runner: &'a dyn CommandRunner, manifest_path: String) -> Self {
        Self {
            runner,
            manifest_path,
        }
    }

    pub fn run(&self) -> Result<(), GateFailure> {
        if !self.runner.is_available(BINARY) {
            return Err(GateFailure::NotInstalled {
                binary: String::from(BINARY),
            });
        }
        let args = vec![
            String::from("llvm-cov"),
            String::from("clean"),
            String::from("--manifest-path"),
            self.manifest_path.clone(),
        ];
        match self.runner.run_streaming("cargo", &args)? {
            Some(0) => Ok(()),
            code => Err(GateFailure::CouldNotRun { exit_code: code }),
        }
    }
}
