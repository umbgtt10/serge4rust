# serge4rust

## Meaning

`serge4rust` is the house's quality gates as a library: the machinery every
repository's `xtask` runs -- the `Gate` trait, the staged sequence, the command
runner and the failures they report -- a configurable gate for each tool, and
the commit scoring and its hook support. A repository's `xtask` keeps only its
`main.rs`: which gates its stages run, in what order, and its constants.

`docs/DESIGN.md` holds the plan and is authoritative. Read it before changing
anything.

## Boundary Rule

This repository is **SELF-CONTAINED**.

The LLM **SHALL NOT cross its boundaries without asking**.

That means:
- do not inspect, edit, or rely on files outside `serge4rust/` unless the user explicitly asks
- do not pull assumptions from sibling repositories or crates
- do not propose cross-repository changes by default

The repositories that take their gates from serge4rust are its users, not its
code: a change they need is made here, released, and taken there in a change of
their own.

## Quality Gates

### Mandatory after every change

Run:

`just stage1`
`just stage2`

If either gate is not green, the work is not complete.

Both run identically on Windows, Linux and macOS, and CI,
`.github/workflows/ci.yml`, runs the same two commands on all three -- the
platforms the repositories building their xtask on this library gate on, and
no second definition of the gates to drift out of step.

Stage 1 is formatting, clippy over every target and tests -- cargo built-ins
only, so it works on a fresh checkout with none of the house tools installed.
It moves no lock file: `just ripe` plans each compatible move, and the round
applies it under both stages, where a `cargo update` would move more than the
upgrade being checked. `CargoUpdateGate` stays in the library; no stage here
runs it.

Stage 2 is `cargo xtask stage2`: the library's own gates, run by the library
over itself -- stern4rust, grout4rust, shuck4rust, cargo-shear, octopus4rust, mudball4rust against
`mudball4rust-baseline.json`, dry4rust against
`dry4rust-baseline.json`, crap4rust, coverage by cargo-llvm-cov, twin4rust,
iceberg4rust and cargo-deny, in that order. A gate this library provides is a
gate it holds itself to. The three house-rules tools run over `serge4rust` **and** `xtask`, and
cargo-shear over the workspace; the rest over the library, `serge4rust`. crap4rust, the first to measure
coverage, clears the coverage data before it does; coverage, on the build it left, holds the library to every
line, region and function. dry4rust scans `crates/`,
what `dry4rust.toml` leaves in, at the floor of 25 the *4rust tools use; its
baseline is empty since 0.3.0 took the near-duplicate out (`CargoSubcommand`),
and the file stays because the gate always passes `--baseline`. Re-record it
only to drop groups that are gone, at the same floor:
`cargo dry4rust --path "$PWD" --min-nodes 25 --baseline "$PWD/dry4rust-baseline.json" baseline`.

octopus4rust reads both packages and refuses a struct holding injected
collaborators whose crossings -- methods writing two of them on one path --
reach 6, or whose knot reaches 8, its defaults, or whose figures rise above
`octopus4rust-baseline.json`. It runs before mudball4rust: its corrections move
methods and create files, which the folder rule then measures. The library held
no such struct when the gate arrived (0.3.7), so there is no baseline file; one
is recorded only at the owner's word: `cargo octopus4rust --write-baseline`.
Its file, `src/gates/octopus_gate.rs`, made `src/gates/` hold 21 files, one more
than stern4rust allows; `stern4rust-baseline.json` records that one offence until
the breaking release that regroups the folder, `docs/OPEN_POINTS.md`.

mudball4rust reads both packages and holds each import between a crate's files,
and each dependency between them, to one DAG that follows the folder tree. Its
baseline holds the three offences the library had when the gate arrived (0.3.6):
`gates/boundary/source_scan.rs` and `gates/house_rules/house_rules_command.rs`
import `gates/gate_failure.rs`, and the second `gates/cargo_subcommand.rs`, files
of their parent folder. Clearing them moves public paths -- `gate_failure`, or
the two subfolders' files -- so it waits for a breaking release; until then the
gate fails on a fourth. Re-record the baseline only to drop what is gone:
`cargo mudball4rust --write-baseline`.

`cargo install just`
`cargo install cargo-stern4rust`
`cargo install cargo-grout4rust`
`cargo install cargo-shuck4rust`
`cargo install cargo-octopus4rust`
`cargo install cargo-mudball4rust`
`cargo install cargo-dry4rust`
`cargo install cargo-crap4rust`
`cargo install cargo-llvm-cov`
`cargo install cargo-twin4rust`
`cargo install cargo-iceberg4rust`
`cargo install --locked cargo-shear --version 1.14.0`
`cargo install --locked cargo-deny --version 0.20.2`

### Upgrades are planned by ripe4rust

`just ripe` runs `cargo ripe4rust plan`: every upgrade the workspace could
take, judged ripe, worth asking about or not yet, against the gates
`[workspace.metadata.ripe4rust]` declares in `Cargo.toml` -- `just stage1`,
then `just stage2`. It prints the plan and applies nothing; applying an
upgrade is a change of its own, on the owner's word.

`cargo install cargo-ripe4rust`

### Every commit carries the library's scores

Every commit message carries the grip and braintax of the library's crate,
`core` under `crates/`, and their ratio, scored as the commit stages it, as
beggar's does. `.githooks/commit-msg` runs `cargo xtask grip-braintax` on the
message's file, which writes the scores in as a paragraph of their own above
the trailers, under a title naming the releases of `cargo-grip4rust` and
`cargo-braintax4rust` -- scores of different releases do not compare. The files
under it that the index holds are exported into a scratch directory and scored
there, so nothing unstaged counts. An amend scores again, in place of the
earlier scores; a message with no words is left alone, so git still aborts its
commit; a scoring that fails stops the commit, and `--no-verify` skips it,
deliberately -- never use it. Git runs a repository's own hooks only where a
clone asks it to: `just hooks`, once a clone, on each machine.
`cargo xtask grip-braintax` with no file prints the scores.

`cargo install cargo-grip4rust`
`cargo install cargo-braintax4rust`

## Layout

A workspace laid out by role, as the *4rust tools' and the bookkeepers' are:
`crates/core/` is the library, package `serge4rust`, and `xtask/` runs its
gates, taking them from `crates/core` by path. A crate at the repository root
would put `xtask/` inside its package directory, and stern would read the
xtask's files as the crate's.

The library is five modules: `process/` (the command runners), `gates/` (the
gate trait, the sequence, the failures and a gate per tool, the
technology-free boundary's seams in `gates/boundary/`), `crap/` (reading
crap4rust's report), `shear/` (cargo-shear's exceptions and their reasons) and
`scores/` (the commit scoring). `crates/core/tests/` is
its unit tier, one test file per source file, under every rule; the fakes every
gate test shares are in `tests/gates/support/`.

## Strict Rules

### Test-driven

Tests are written first and seen failing before any implementation.

### Test preservation

**NEVER remove a test without explicitly asking the user first.**

### Assertion integrity

**NEVER relax a test assertion without explicitly asking the user first.**

### No re-export shims

Every `use` points directly to the module where the symbol is defined.

### Nothing of one repository's

Package names, thresholds, baselines, floors, directories, a project's name in
a message: whatever one repository's gates say differently from another's is a
parameter its `main.rs` passes, never a constant here.

### Said as it has always been said

A gate's output is what a repository's history and its readers know it by. A
failure keeps its words through a move or a refactor; a repository that moves
onto serge4rust sees the same gates, in the same order, with the same verdicts
and the same lines as before. How a run ended is said plainly, as the house's
xtasks said it before serge4rust -- `exit code 2`, `terminated by signal` --
never as a value's debug form, `Some(2)` or `None`.

## Orthogonality, trait surface and cognitive complexity

**When changing productive code, always maximize orthogonality and testable surface through traits, and minimize cognitive complexity.**

Specifically:
- prefer extracting behavior behind traits so individual pieces can be tested and swapped independently
- prefer small, focused methods with a single responsibility over large methods with many branches
- prefer named structs with methods over free functions operating on external state
- when `crap4rust` or a reviewer flags a function as too complex, reduce it by extracting internal structs with methods and adding integration coverage — not by extracting standalone helper functions
- never increase cognitive complexity to pass a test; find the root cause and fix it there
- make constructors depend on traits, not directly on concrete implementations
- ALL dependencies are injected through the SINGLE constructor and stored in the struct
- apply the same split recursively to nested dependencies: trait first, state/data model second, concrete implementation third

## User coding standards

- one struct per file
- do not use fully qualified paths; use `use` imports instead
- no unnecessary comments in code
- no `&mut` input parameters; prefer return values (`&mut self` is allowed in traits and impl blocks)
- only use `pub mod` in `mod.rs` and `lib.rs`
- one test file per source file, named `<source file name>_tests.rs`
- in `all_tests.rs`, reference test files one by one without `#[path = ...]`
- AAA (`Arrange`, `Act`, `Assert`) structure in tests; `// Arrange & Act` or `// Act & Assert` where two merge
- the header in `docs/header.txt` on every Rust source file
- **test naming**: `<method>_<description>_<outcome>` where `<method>` is the function called in the Act section
