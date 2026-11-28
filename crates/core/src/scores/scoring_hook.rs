// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::process::command_runner::CommandRunner;
use crate::scores::hook_failure::HookFailure;
use crate::scores::library_scorer::LibraryScorer;
use crate::scores::message_scoring::MessageScoring;
use crate::scores::score_failure::ScoreFailure;
use crate::scores::scratch_directory::ScratchDirectory;
use std::env::temp_dir;
use std::fs::read_to_string;
use std::fs::write;
use std::process::id;

// What a commit-msg hook asks of the commit scoring, in one call: the
// library's crates scored as staged, exported into a scratch directory of the
// process's own under the temp dir, and the scores written into the message
// file git hands the hook, above its trailers -- or printed, when no file is
// given.
pub struct ScoringHook<'a> {
    scorer: LibraryScorer<'a>,
    scratch: ScratchDirectory,
}

impl<'a> ScoringHook<'a> {
    // A library of one crate whose directory sits at the repository's root:
    // the block names that directory, with the crate's row alone.
    pub fn single_crate(runner: &'a dyn CommandRunner, directory: String) -> Self {
        let scratch = ScratchDirectory::new(temp_dir(), id());
        Self {
            scorer: LibraryScorer::single_crate(runner, scratch.path(), directory),
            scratch,
        }
    }

    pub fn new(runner: &'a dyn CommandRunner, directory: String, crates: Vec<String>) -> Self {
        let scratch = ScratchDirectory::new(temp_dir(), id());
        Self {
            scorer: LibraryScorer::new(runner, scratch.path(), directory, crates),
            scratch,
        }
    }

    pub fn run(&self, message_file: Option<String>) -> Result<(), HookFailure> {
        let block = self.block()?;
        let Some(path) = message_file else {
            println!("{block}");
            return Ok(());
        };
        let message = read_to_string(&path).map_err(|error| HookFailure::Read {
            path: path.clone(),
            reason: error.to_string(),
        })?;
        write(&path, MessageScoring::new(block).applied_to(&message)).map_err(|error| {
            HookFailure::Write {
                path,
                reason: error.to_string(),
            }
        })
    }

    fn block(&self) -> Result<String, ScoreFailure> {
        let scored = self.scorer.score();
        self.scratch.remove();
        Ok(scored?.render())
    }
}
