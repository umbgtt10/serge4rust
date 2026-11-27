# Changelog

The crate's versions.

## [Unreleased]

## [0.2.1] — 2026-11-27

A gate of a repository's own can now fail through serge4rust's `Stage`. Faction, the third repository to move,
runs gates no other repository has -- its chaos binary, and its system tests under slotgate -- built on the `Gate`
trait and the `CommandRunner`, and `GateFailure` had no way for them to say why they failed.

#### Added
- `GateFailure::Own { reason }`: the failure of a gate a repository has of its own, said in its words, exactly as
  it gives them. The repository keeps its own failure type and turns it into this one, its `Display` the reason.

#### Compatibility
- Nothing is removed or changed: every gate, constructor and message reads as in 0.2.0. A `match` on
  `GateFailure` outside the crate that names every variant would need an arm for `Own`; none of the repositories
  on serge4rust has one.

## [0.2.0] — 2026-11-27

The first release with an API: the drill beggar's xtask ran, held once. Taken from beggar's xtask at beggar main
f1e6f7a, the pilot repository, with its tests -- every one of its 121 passes here under the same name -- and made
configurable wherever beggar's words were constants. A repository's `xtask` keeps its `main.rs`: which gates its
stages run, in what order, and its constants.

#### Added
- `process`: the `CommandRunner` trait every gate is constructed against, the `SystemCommandRunner` that runs a
  program found on the `PATH`, the `CommandOutcome` it captures and the `LaunchFailure` of a program that never
  started.
- `gates`: the `Gate` trait; `Stage`, the sequence that runs a stage's gates in order and stops at the first
  failure; the `GateFailure` and `StageFailure` they report, said as beggar's xtask has always said them; and a gate
  per tool -- `SternGate`, `DryGate`, `CrapGate`, `CoverageGate`, `TwinGate`, `IcebergGate` and `DenyGate`.
- `crap`: `CrapReportParser`, which finds crap4rust's JSON report behind the test run's output, and the
  `CrapReport`, `CrapFunction` and `ReportFailure` it reads.
- `scores`: the commit scoring -- `LibraryScorer`, which exports the staged library and scores each crate with
  `cargo-grip4rust` and `cargo-braintax4rust`, the `ScoreSheet` it renders and the `MessageScoring` that writes it
  into a commit message above the trailers, for a `commit-msg` hook.
- Configurable where repositories differ: every gate's packages and manifest; `DryGate`'s path, baseline and floor;
  `CrapGate`'s and `IcebergGate`'s thresholds; `CoverageGate`'s tier and the subject and reason its failure names;
  `DenyGate`'s advisory-database fetch attempts; `LibraryScorer`'s library directory and crates.
- The repository holds itself to its gates: `just stage1` and `just stage2`, its own `xtask` running stern4rust,
  dry4rust, crap4rust, twin4rust, iceberg4rust and cargo-deny over the library, and a `commit-msg` hook scoring it.

#### Changed
- `Stage2` from beggar's xtask is `Stage`: a library's sequence runs whichever stage a repository builds.

## [0.1.0] — 2026-11-27

### Published on crates.io

Holds the name. No API.
