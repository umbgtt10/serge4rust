// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

const RUST: &str = ".rs";
const SOURCE: &str = "/src/";

// The library crates, under the library's directory, that a listing of files
// holds source for, each once and in the order the library names them. A
// manifest or a test alone is nothing to score.
pub struct LibraryFiles;

impl LibraryFiles {
    pub fn crates(directory: &str, library: &[&str], files: &[String]) -> Vec<String> {
        library
            .iter()
            .filter(|name| Self::holds_source(&format!("{directory}/{name}"), files))
            .map(|name| String::from(*name))
            .collect()
    }

    // Whether a listing holds a source file of the crate in a directory --
    // `crates/core`, or `core` at the repository's root.
    pub fn holds_source(directory: &str, files: &[String]) -> bool {
        let source = format!("{directory}{SOURCE}");
        files
            .iter()
            .any(|file| file.starts_with(&source) && file.ends_with(RUST))
    }
}
