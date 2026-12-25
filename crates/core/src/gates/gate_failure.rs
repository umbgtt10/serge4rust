// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::crap::report_failure::ReportFailure;
use crate::gates::boundary::source_read_failure::SourceReadFailure;
use crate::process::launch_failure::LaunchFailure;
use crate::process::process_end::ProcessEnd;
use std::fmt;

// Each way a gate fails, said exactly as the gate has always said it.
//
// A tool that exits with a code it does not document is one failure whichever
// tool it is: it could not run, so it measured nothing. How its run ended is
// said plainly, its exit code or that a signal terminated it, as the house's
// xtasks said it. A report crap4rust did not produce carries what the run left
// behind -- how it ended, its stderr, the tail of its stdout -- since that is
// the one case where the tool genuinely did not report. A gate of a
// repository's own, which no other repository runs, fails in its own words:
// the reason it gives is said as it gives it.
//
// Non-exhaustive, so a way to fail added later breaks no repository: a match
// outside the crate carries a wildcard arm.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GateFailure {
    AboveCeiling {
        ceiling: String,
    },
    Breached {
        findings: Vec<String>,
    },
    CouldNotRun {
        exit_code: Option<i32>,
    },
    Crappy {
        count: u32,
    },
    DuplicationAdded {
        baseline: String,
    },
    Entangled {
        baseline: String,
    },
    Knotted {
        baseline: String,
    },
    Launch(LaunchFailure),
    MetadataUnreadable {
        reason: String,
    },
    NotInWorkspace {
        package: String,
    },
    NotInstalled {
        binary: String,
    },
    NothingScanned {
        package: String,
    },
    Own {
        reason: String,
    },
    Rejected {
        checks: String,
    },
    RuleBroken,
    SourceUnreadable(SourceReadFailure),
    Uncovered {
        scope: String,
        subject: String,
        reason: Option<String>,
    },
    UnexplainedIgnores {
        ignores: Vec<String>,
    },
    Unmirrored,
    Unreported {
        failure: ReportFailure,
        exit_code: Option<i32>,
        stderr: String,
        stdout_tail: String,
    },
    Unparsable {
        file: String,
        reason: String,
    },
    UnusedDependency,
}

impl From<LaunchFailure> for GateFailure {
    fn from(failure: LaunchFailure) -> Self {
        Self::Launch(failure)
    }
}

impl From<SourceReadFailure> for GateFailure {
    fn from(failure: SourceReadFailure) -> Self {
        Self::SourceUnreadable(failure)
    }
}

impl fmt::Display for GateFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AboveCeiling { ceiling } => {
                write!(formatter, "a file is at or above the ceiling of {ceiling}")
            }
            Self::Breached { findings } => write!(formatter, "{}", findings.join("\n")),
            Self::CouldNotRun { exit_code } => {
                write!(
                    formatter,
                    "could not run, {}",
                    ProcessEnd {
                        exit_code: *exit_code
                    }
                )
            }
            // Singular when there is one: this is the gate's failure line, and
            // "1 crappy functions detected" reads as a bug in the gate rather
            // than as a finding about the code.
            Self::Crappy { count: 1 } => write!(formatter, "1 crappy function detected"),
            Self::Crappy { count } => write!(formatter, "{count} crappy functions detected"),
            Self::DuplicationAdded { baseline } => {
                write!(formatter, "duplication was added beyond {baseline}")
            }
            Self::Entangled { baseline } => write!(
                formatter,
                "the dependency DAG was broken, or a figure rose, beyond {baseline}"
            ),
            Self::Knotted { baseline } => write!(
                formatter,
                "a body's crossings or knot reached its threshold, or rose, beyond {baseline}"
            ),
            Self::Launch(failure) => write!(formatter, "{failure}"),
            Self::MetadataUnreadable { reason } => {
                write!(formatter, "could not read cargo metadata: {reason}")
            }
            Self::NotInWorkspace { package } => {
                write!(formatter, "{package} is not in the workspace")
            }
            Self::NotInstalled { binary } => write!(
                formatter,
                "{binary} is not installed -- run: cargo install {binary}"
            ),
            Self::NothingScanned { package } => {
                write!(formatter, "no source file of {package} was scanned")
            }
            Self::Own { reason } => write!(formatter, "{reason}"),
            Self::Rejected { checks } => write!(formatter, "cargo-deny rejected: {checks}"),
            Self::RuleBroken => write!(formatter, "a house coding rule was broken"),
            Self::SourceUnreadable(failure) => write!(formatter, "{failure}"),
            Self::Uncovered {
                scope,
                subject,
                reason: None,
            } => write!(
                formatter,
                "{scope} leaves lines, regions or functions of {subject} uncovered"
            ),
            Self::Uncovered {
                scope,
                subject,
                reason: Some(reason),
            } => write!(
                formatter,
                "{scope} leaves lines, regions or functions of {subject} uncovered -- {reason}"
            ),
            Self::UnexplainedIgnores { ignores } => write!(
                formatter,
                "cargo-shear ignores without a reason: {}",
                ignores.join(", ")
            ),
            Self::Unmirrored => write!(formatter, "source files without a mirrored test"),
            Self::Unreported {
                failure,
                exit_code,
                stderr,
                stdout_tail,
            } => write!(
                formatter,
                "{failure} ({})\nstderr: {stderr}\nstdout tail:\n{stdout_tail}",
                ProcessEnd {
                    exit_code: *exit_code
                }
            ),
            Self::Unparsable { file, reason } => {
                write!(formatter, "could not parse {file}: {reason}")
            }
            Self::UnusedDependency => write!(formatter, "an unused or misplaced dependency"),
        }
    }
}
