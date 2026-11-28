// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const BINARY: &str = "cargo-llvm-cov";

// No line, region or function of the packages measured left uncovered: over
// every tier, or over one tier alone -- a repository's conformance tier, say,
// so that its crate holds nothing its specification does not ask for. One tier
// alone is its tests, filtered by the module they live in. What is measured,
// and why every line of it counts, are the repository's words, said when the
// gate fails.
//
// The coverage data an earlier run left is cleared first: cargo-llvm-cov
// merges every test binary under its target directory into the report, and
// binaries another compiler built there before a toolchain change count a
// file's regions twice, reporting lines no test misses as missed. The whole
// directory goes, not `--workspace`'s part of it: that part is what the
// current cargo's own layout names, and binaries built under another layout
// -- 1.99's beside 1.100's -- survive it.
//
// A second coverage gate of the same stage -- one tier alone, after every
// tier -- is built to reuse the build the first left: the same compiler made
// it, once the first had cleared what another left, so clearing it again would
// only make cargo build every dependency anew. cargo-llvm-cov still removes
// the earlier run's profiles and the workspace members' own artifacts, as it
// does before every run.
pub struct CoverageGate<'a> {
    runner: &'a dyn CommandRunner,
    manifest_path: String,
    packages: Vec<String>,
    tier: Option<String>,
    subject: String,
    reason: Option<String>,
    clears: bool,
}

impl<'a> CoverageGate<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        manifest_path: String,
        packages: Vec<String>,
        tier: Option<String>,
        subject: String,
        reason: Option<String>,
    ) -> Self {
        Self {
            runner,
            manifest_path,
            packages,
            tier,
            subject,
            reason,
            clears: true,
        }
    }

    pub fn reusing_build(
        runner: &'a dyn CommandRunner,
        manifest_path: String,
        packages: Vec<String>,
        tier: Option<String>,
        subject: String,
        reason: Option<String>,
    ) -> Self {
        Self {
            clears: false,
            ..Self::new(runner, manifest_path, packages, tier, subject, reason)
        }
    }

    fn cleared(&self) -> Result<(), GateFailure> {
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

    fn scope(&self) -> String {
        match &self.tier {
            Some(tier) => format!("the {tier} tier alone"),
            None => String::from("every tier"),
        }
    }
}

impl Gate for CoverageGate<'_> {
    fn label(&self) -> String {
        format!("Coverage, {}", self.scope())
    }

    fn run(&self) -> Result<(), GateFailure> {
        if !self.runner.is_available(BINARY) {
            return Err(GateFailure::NotInstalled {
                binary: String::from(BINARY),
            });
        }
        if self.clears {
            self.cleared()?;
        }
        let mut args = vec![
            String::from("llvm-cov"),
            String::from("--manifest-path"),
            self.manifest_path.clone(),
        ];
        for package in &self.packages {
            args.push(String::from("--package"));
            args.push(package.clone());
        }
        args.push(String::from("--summary-only"));
        for check in [
            "--fail-uncovered-lines",
            "--fail-uncovered-regions",
            "--fail-uncovered-functions",
        ] {
            args.push(String::from(check));
            args.push(String::from("0"));
        }
        if let Some(tier) = &self.tier {
            args.push(String::from("--"));
            args.push(format!("{tier}::"));
        }
        match self.runner.run_streaming("cargo", &args)? {
            Some(0) => Ok(()),
            _ => Err(GateFailure::Uncovered {
                scope: self.scope(),
                subject: self.subject.clone(),
                reason: self.reason.clone(),
            }),
        }
    }
}
