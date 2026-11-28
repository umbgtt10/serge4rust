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
// -- crates/core and crates/spec-model, say -- or a library of one crate whose
// directory sits at the repository's root -- core, say -- scored as they are
// staged: the files under them that the index holds -- the one git hands a
// commit hook -- exported into a scratch directory, so nothing unstaged is
// scored, and each crate with source there scored by cargo-grip4rust and
// cargo-braintax4rust.
pub struct LibraryScorer<'a> {
    runner: &'a dyn CommandRunner,
    scratch: String,
    directory: String,
    crates: Vec<LibraryCrate>,
    single: bool,
}

// A crate of the library: its name in the scores, and its directory from the
// repository's root.
struct LibraryCrate {
    pub name: String,
    pub directory: String,
}

impl<'a> LibraryScorer<'a> {
    pub fn single_crate(runner: &'a dyn CommandRunner, scratch: String, directory: String) -> Self {
        Self {
            runner,
            scratch,
            crates: vec![LibraryCrate {
                name: directory.clone(),
                directory: directory.clone(),
            }],
            directory,
            single: true,
        }
    }

    pub fn new(
        runner: &'a dyn CommandRunner,
        scratch: String,
        directory: String,
        crates: Vec<String>,
    ) -> Self {
        let crates = crates
            .into_iter()
            .map(|name| LibraryCrate {
                directory: format!("{directory}/{name}"),
                name,
            })
            .collect();
        Self {
            runner,
            scratch,
            directory,
            crates,
            single: false,
        }
    }

    pub fn score(&self) -> Result<ScoreSheet, ScoreFailure> {
        let mut listing_args = vec!["ls-files", "-z", "--"];
        listing_args.extend(
            self.crates
                .iter()
                .map(|library_crate| library_crate.directory.as_str()),
        );
        let listing = self.capture(GIT, &listing_args)?;
        let files: Vec<String> = listing
            .split('\0')
            .filter(|file| !file.is_empty())
            .map(String::from)
            .collect();
        let crates: Vec<&LibraryCrate> = self
            .crates
            .iter()
            .filter(|library_crate| LibraryFiles::holds_source(&library_crate.directory, &files))
            .collect();
        if crates.is_empty() {
            return Err(self.nothing_staged());
        }
        let prefix = format!("--prefix={}/", self.scratch);
        let mut export = vec!["checkout-index", "--force", prefix.as_str(), "--"];
        export.extend(files.iter().map(String::as_str));
        self.capture(GIT, &export)?;
        let mut scores = Vec::new();
        let mut grip_version = String::new();
        let mut braintax_version = String::new();
        for library_crate in crates {
            let directory = format!("{}/{}", self.scratch, library_crate.directory);
            let grip = self.measured(GRIP, GRIP_TOOL, GRIP_TOTAL, &directory)?;
            let braintax = self.measured(BRAINTAX, BRAINTAX_TOOL, BRAINTAX_TOTAL, &directory)?;
            scores.push(CrateScore {
                name: library_crate.name.clone(),
                grip: grip.total,
                braintax: braintax.total,
            });
            grip_version = grip.version;
            braintax_version = braintax.version;
        }
        Ok(self.sheet(grip_version, braintax_version, scores))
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

    // A library of crates under a directory with none staged has no crate to
    // score; a single crate, no source.
    fn nothing_staged(&self) -> ScoreFailure {
        let directory = self.directory.clone();
        if self.single {
            ScoreFailure::NoSource { directory }
        } else {
            ScoreFailure::NoCrates { directory }
        }
    }

    // A single crate's sheet has no total: the sum of one is itself.
    fn sheet(
        &self,
        grip_version: String,
        braintax_version: String,
        scores: Vec<CrateScore>,
    ) -> ScoreSheet {
        let directory = self.directory.clone();
        if self.single {
            ScoreSheet::without_total(directory, grip_version, braintax_version, scores)
        } else {
            ScoreSheet::new(directory, grip_version, braintax_version, scores)
        }
    }
}
