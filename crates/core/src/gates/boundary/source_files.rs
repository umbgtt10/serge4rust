// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::boundary::source_read_failure::SourceReadFailure;
use std::path::Path;
use std::path::PathBuf;

// Where the boundary gate reads source from: a file's text, and the `.rs`
// files beneath a directory, in path order.
pub trait SourceFiles {
    fn read(&self, file: &Path) -> Result<String, SourceReadFailure>;

    fn rust_files(&self, dir: &Path) -> Result<Vec<PathBuf>, SourceReadFailure>;
}
