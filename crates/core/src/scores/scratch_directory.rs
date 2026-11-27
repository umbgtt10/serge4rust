// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use std::fs::remove_dir_all;
use std::path::PathBuf;

const PREFIX: &str = "xtask-grip-braintax-";

// Where the staged library is exported to be scored: a directory of the
// process's own under a base -- the temp dir -- so nothing unstaged is read,
// and removed again once the scoring is done, whether or not it succeeded.
pub struct ScratchDirectory {
    path: PathBuf,
}

impl ScratchDirectory {
    pub fn new(base: PathBuf, process: u32) -> Self {
        Self {
            path: base.join(format!("{PREFIX}{process}")),
        }
    }

    pub fn path(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }

    // A directory that was never made, by a scoring that failed before it
    // exported anything, is nothing to remove and no failure of its own.
    pub fn remove(&self) {
        let _ = remove_dir_all(&self.path);
    }
}
