// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::boundary::source_files::SourceFiles;
use crate::gates::boundary::source_read_failure::SourceReadFailure;
use std::fs::DirEntry;
use std::fs::read_dir;
use std::fs::read_to_string;
use std::io::Error;
use std::path::Path;
use std::path::PathBuf;

// The `.rs` files beneath a directory on disk, in path order. A directory that
// does not exist is a failure rather than an empty tree, so a moved folder
// cannot pass the scan by holding nothing; an entry that cannot be read is the
// directory's failure too.
pub struct DiskSourceFiles;

impl DiskSourceFiles {
    pub fn new() -> Self {
        Self
    }

    fn failure(path: &Path, error: &Error) -> SourceReadFailure {
        SourceReadFailure {
            path: path.to_path_buf(),
            reason: error.to_string(),
        }
    }

    // Every directory beneath the first is listed as it is found, through the
    // one listing that can fail, so a subdirectory that cannot be read fails
    // the walk as the first would.
    fn walk(dir: &Path) -> Result<Vec<PathBuf>, SourceReadFailure> {
        let mut pending = vec![dir.to_path_buf()];
        let mut files = Vec::new();
        while let Some(next) = pending.pop() {
            let entries: Vec<DirEntry> = read_dir(&next)
                .and_then(|entries| entries.collect())
                .map_err(|error| Self::failure(&next, &error))?;
            for path in entries.iter().map(DirEntry::path) {
                if path.is_dir() {
                    pending.push(path);
                } else if path.extension().is_some_and(|extension| extension == "rs") {
                    files.push(path);
                }
            }
        }
        Ok(files)
    }
}

impl Default for DiskSourceFiles {
    fn default() -> Self {
        Self::new()
    }
}

impl SourceFiles for DiskSourceFiles {
    fn read(&self, file: &Path) -> Result<String, SourceReadFailure> {
        read_to_string(file).map_err(|error| Self::failure(file, &error))
    }

    fn rust_files(&self, dir: &Path) -> Result<Vec<PathBuf>, SourceReadFailure> {
        let mut files = Self::walk(dir)?;
        files.sort();
        Ok(files)
    }
}
