// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const BINARY: &str = "cargo-dry4rust";
const CEILING_EXCEEDED: i32 = 1;

pub struct DryGate<'a> {
    runner: &'a dyn CommandRunner,
    path: String,
    excludes: Vec<String>,
    baseline: String,
    min_nodes: String,
}

impl<'a> DryGate<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        path: String,
        baseline: String,
        min_nodes: String,
    ) -> Self {
        Self::excluding(runner, path, Vec::new(), baseline, min_nodes)
    }

    // A scan of the path with these paths left out of it: a workspace scanned
    // from its root, its tests and its xtask excluded, so a copy from one crate
    // into another is seen.
    pub fn excluding(
        runner: &'a dyn CommandRunner,
        path: String,
        excludes: Vec<String>,
        baseline: String,
        min_nodes: String,
    ) -> Self {
        Self {
            runner,
            path,
            excludes,
            baseline,
            min_nodes,
        }
    }
}

impl Gate for DryGate<'_> {
    fn label(&self) -> String {
        String::from("Duplication")
    }

    fn run(&self) -> Result<(), GateFailure> {
        if !self.runner.is_available(BINARY) {
            return Err(GateFailure::NotInstalled {
                binary: String::from(BINARY),
            });
        }

        // dry4rust matches an exclusion as a substring of each file's path, so
        // every exclusion is best an absolute directory under the scanned path: a
        // bare word such as `tests` would also match a checkout that happens to
        // sit under a directory of that name, and exclude everything.
        let mut args = vec![
            String::from("dry4rust"),
            String::from("--path"),
            self.path.clone(),
        ];
        for exclude in &self.excludes {
            args.push(String::from("--exclude"));
            args.push(exclude.clone());
        }
        // Zero ceilings against the baseline: what the baseline records was here
        // before the gate was, and anything beyond it is what a change added. The
        // baseline was recorded at this floor and only matches at this floor.
        args.extend([
            String::from("--baseline"),
            self.baseline.clone(),
            String::from("--min-nodes"),
            self.min_nodes.clone(),
            String::from("check"),
            String::from("--max-exact"),
            String::from("0"),
            String::from("--max-near"),
            String::from("0"),
        ]);

        // 1 is the tool's own "a ceiling was exceeded"; 2 is a configuration or a
        // baseline it refused, which means it measured nothing.
        match self.runner.run_streaming("cargo", &args)? {
            Some(0) => Ok(()),
            Some(CEILING_EXCEEDED) => Err(GateFailure::DuplicationAdded {
                baseline: self.baseline.clone(),
            }),
            code => Err(GateFailure::CouldNotRun { exit_code: code }),
        }
    }
}
