// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::gates::boundary::source_files::SourceFiles;
use serge4rust::gates::boundary::source_read_failure::SourceReadFailure;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

// The seam the boundary gate reads source through, faked once so its tests
// share one fake: files held in memory, and a directory it was neither given a
// file under nor told of is one it cannot list.
pub struct InMemorySourceFiles {
    files: BTreeMap<PathBuf, String>,
    directories: BTreeSet<PathBuf>,
}

impl InMemorySourceFiles {
    pub fn new() -> Self {
        Self {
            files: BTreeMap::new(),
            directories: BTreeSet::new(),
        }
    }

    // A directory it can list though it holds no file: a scan that sees
    // nothing.
    pub fn with_directory(mut self, path: &str) -> Self {
        self.directories.insert(PathBuf::from(path));
        self
    }

    pub fn with_file(mut self, path: &str, contents: &str) -> Self {
        self.files
            .insert(PathBuf::from(path), String::from(contents));
        self
    }
}

impl Default for InMemorySourceFiles {
    fn default() -> Self {
        Self::new()
    }
}

impl SourceFiles for InMemorySourceFiles {
    fn read(&self, file: &Path) -> Result<String, SourceReadFailure> {
        self.files.get(file).cloned().ok_or(SourceReadFailure {
            path: file.to_path_buf(),
            reason: String::from("not held"),
        })
    }

    fn rust_files(&self, dir: &Path) -> Result<Vec<PathBuf>, SourceReadFailure> {
        let files: Vec<PathBuf> = self
            .files
            .keys()
            .filter(|path| path.starts_with(dir))
            .cloned()
            .collect();
        if files.is_empty() && !self.directories.contains(dir) {
            return Err(SourceReadFailure {
                path: dir.to_path_buf(),
                reason: String::from("not held"),
            });
        }
        Ok(files)
    }
}
