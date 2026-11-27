// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::process::command_runner::CommandRunner;
use crate::scores::crate_score::CrateScore;
use crate::scores::library_files::LibraryFiles;
use crate::scores::score_failure::ScoreFailure;
use crate::scores::score_sheet::ScoreSheet;
use crate::scores::tool_score::ToolScore;
use crate::scores::tool_score_parser::ToolScoreParser;

const BRAINTAX: &str = "braintax4rust";
const BRAINTAX_TOOL: &str = "cargo-braintax4rust";
const BRAINTAX_TOTAL: &str = "total_braintax";
const CARGO: &str = "cargo";
const GIT: &str = "git";
const GRIP: &str = "grip4rust";
const GRIP_TOOL: &str = "cargo-grip4rust";
const GRIP_TOTAL: &str = "grip_absolute_total";

// A repository's library crates, by name under the directory that holds them
// -- crates/core and crates/spec-model, say -- scored as they are staged: the
// files under them that the index holds -- the one git hands a commit hook --
// exported into a scratch directory, so nothing unstaged is scored, and each
// crate with source there scored by cargo-grip4rust and cargo-braintax4rust.
pub struct LibraryScorer<'a> {
    runner: &'a dyn CommandRunner,
    scratch: String,
    directory: String,
    crates: Vec<String>,
}

impl<'a> LibraryScorer<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        scratch: String,
        directory: String,
        crates: Vec<String>,
    ) -> Self {
        Self {
            runner,
            scratch,
            directory,
            crates,
        }
    }

    pub fn score(&self) -> Result<ScoreSheet, ScoreFailure> {
        let directories: Vec<String> = self
            .crates
            .iter()
            .map(|name| format!("{}/{name}", self.directory))
            .collect();
        let mut listing_args = vec!["ls-files", "-z", "--"];
        listing_args.extend(directories.iter().map(String::as_str));
        let listing = self.capture(GIT, &listing_args)?;
        let files: Vec<String> = listing
            .split('\0')
            .filter(|file| !file.is_empty())
            .map(String::from)
            .collect();
        let library: Vec<&str> = self.crates.iter().map(String::as_str).collect();
        let crates = LibraryFiles::crates(&self.directory, &library, &files);
        if crates.is_empty() {
            return Err(ScoreFailure::NoCrates {
                directory: self.directory.clone(),
            });
        }
        let prefix = format!("--prefix={}/", self.scratch);
        let mut export = vec!["checkout-index", "--force", prefix.as_str(), "--"];
        export.extend(files.iter().map(String::as_str));
        self.capture(GIT, &export)?;
        let mut scores = Vec::new();
        let mut grip_version = String::new();
        let mut braintax_version = String::new();
        for name in crates {
            let directory = format!("{}/{}/{name}", self.scratch, self.directory);
            let grip = self.measured(GRIP, GRIP_TOOL, GRIP_TOTAL, &directory)?;
            let braintax = self.measured(BRAINTAX, BRAINTAX_TOOL, BRAINTAX_TOTAL, &directory)?;
            scores.push(CrateScore {
                name,
                grip: grip.total,
                braintax: braintax.total,
            });
            grip_version = grip.version;
            braintax_version = braintax.version;
        }
        Ok(ScoreSheet::new(
            self.directory.clone(),
            grip_version,
            braintax_version,
            scores,
        ))
    }

    fn capture(&self, program: &str, args: &[&str]) -> Result<String, ScoreFailure> {
        let args: Vec<String> = args.iter().map(|arg| String::from(*arg)).collect();
        let outcome = self.runner.run_capturing(program, &args)?;
        if !outcome.is_success() {
            return Err(ScoreFailure::CommandFailed {
                command: format!("{program} {}", args.join(" ")),
                stderr: String::from(outcome.stderr()),
            });
        }
        Ok(String::from(outcome.stdout()))
    }

    fn measured(
        &self,
        subcommand: &str,
        tool: &str,
        total: &str,
        directory: &str,
    ) -> Result<ToolScore, ScoreFailure> {
        let report = self.capture(CARGO, &[subcommand, "--json", directory])?;
        ToolScoreParser::parse(tool, &report, total)
    }
}
