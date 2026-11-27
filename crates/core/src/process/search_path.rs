// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use std::env::consts::EXE_SUFFIX;
use std::env::split_paths;
use std::ffi::OsString;
use std::path::PathBuf;

// The directories a program is looked for in, in order -- the PATH as the
// operating system hands it over, or none when it is not set: the first that
// holds a file of the program's name is where the program is. No search path
// at all finds nothing, rather than the current directory searched in its
// place.
pub struct SearchPath {
    directories: Option<OsString>,
}

impl SearchPath {
    pub fn new(directories: Option<OsString>) -> Self {
        Self { directories }
    }

    pub fn locate(&self, program: &str) -> Option<PathBuf> {
        let directories = self.directories.as_ref()?;
        let file_name = format!("{program}{EXE_SUFFIX}");
        split_paths(directories)
            .map(|directory| directory.join(&file_name))
            .find(|candidate| candidate.is_file())
    }
}
