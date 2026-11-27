// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

#![forbid(unsafe_code)]

//! **The house's quality gates, as a library.**
//!
//! Every repository runs the same drill: formatting, lints and tests, then the
//! *4rust tools -- stern4rust, dry4rust, crap4rust, twin4rust, iceberg4rust,
//! stingy4rust, ripe4rust -- and cargo-deny, each as a gate in a staged
//! sequence. Today each repository carries its own copy of that drill in its
//! xtask, and the copies drift. `serge4rust` will hold it once: the gate trait,
//! the command runner, the failures they report, and a configurable gate for
//! each tool, so an xtask keeps only what is its own -- which gates its stages
//! run, in what order.
//!
//! **Status: design.** This release holds the name and carries no API yet; the
//! first release with one is 0.2.0. The plan is in the repository's
//! `docs/DESIGN.md`.

pub mod crap;
pub mod gates;
pub mod process;
pub mod scores;
