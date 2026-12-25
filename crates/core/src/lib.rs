// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

#![forbid(unsafe_code)]

//! **The house's quality gates, as a library.**
//!
//! Every repository runs the same drill: formatting, lints and tests, then the
//! *4rust tools and cargo-deny, each as a gate in a staged sequence driven by
//! the repository's xtask. `serge4rust` holds that drill once, so an xtask
//! keeps only what is its own -- which gates its stages run, in what order,
//! and its constants.
//!
//! - [`process`]: the `CommandRunner` every gate is constructed against, the
//!   `DirectoryRunner` for a program started in a directory of its own, and
//!   the `SystemCommandRunner` that runs the real tools, either way.
//! - [`gates`]: the `Gate` trait, `Stage`, the sequence that stops at the
//!   first failure, the failures they report, and a gate per tool --
//!   stern4rust, grout4rust, shuck4rust, cargo-shear, octopus4rust,
//!   mudball4rust, dry4rust, crap4rust, cargo-llvm-cov, twin4rust,
//!   iceberg4rust, cargo-deny, the lock sync -- and the technology-free
//!   boundary, read with syn.
//! - [`crap`]: crap4rust's JSON report, found behind its test run's output.
//! - [`shear`]: the exceptions a workspace makes to cargo-shear, each held to
//!   its reason.
//! - [`scores`]: the commit scoring -- grip and braintax of the staged
//!   library, written into a commit message by `ScoringHook`, a `commit-msg`
//!   hook's one call.
//!
//! Whatever repositories set differently -- packages, thresholds, baselines,
//! floors, the library's directory, the words a coverage failure adds -- is a
//! constructor's parameter, never a constant here.

pub mod crap;
pub mod gates;
pub mod process;
pub mod scores;
pub mod shear;
