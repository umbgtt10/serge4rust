# serge4rust: the plan

Status: **0.3.4 built**: 0.2.0 from beggar's xtask, the pilot, 0.3.0 for faction, the hook in one call, the
coverage gate on clean data and the failures non-exhaustive, 0.3.1, a second coverage gate reusing the first's
build, 0.3.2, ripe4rust's gates, 0.3.3, plain words for how a run ended and a runner for a directory, which
stingy4rust's xtask copies, and 0.3.4, the CRAP gate on clean data too. Beggar, cartel and faction run on 0.3; ripe4rust moves with 0.3.2; the other
repositories still carry their copies.

---

## The inventory it starts from (2026-11-27)

- 22 repositories carry their own `xtask`: about 55,000 lines of source and about 800 test files.
- About 45 files recur across 8 to 22 of them: the gate trait and sequence, the command runner and its outcome,
  the launch, report, gate and stage failures, a gate for each `*4rust` tool and for `cargo-deny`,
  `cargo-shear`'s and the lock sync's, the commit scoring, and a dependency-boundary check.
- They have drifted: the command runner exists in 12 versions, the gate failure in 12, the CRAP and file-risk
  gates in 9 each.

---

## What goes in, what stays

- **In:** the machinery, a gate per tool -- configurable where repositories legitimately differ, such as
  dry4rust's minimum size, stern4rust's scope, crap4rust's thresholds, cargo-deny's fetch retries -- the commit
  scoring and its hook, and their tests, once.
- **Out:** each repository's `main.rs` -- which gates its stages run, in what order -- and the gates only one
  repository has.

---

## How it comes in

1. Built from the newest of the copies, the others reconciled into it.
2. A repository moves to it when its `xtask` changes anyway, never all at once, its gates' output the same
   before and after the move.
3. A new repository starts on it and never carries a copy.

---

## 0.2.0: the pilot

Built from one copy, beggar's xtask (beggar main f1e6f7a), rather than reconciled from all of them: beggar is the
pilot, and cartel's xtask, the next to move, is the same code under another name. The others are reconciled into
it as each moves.

- **Four modules, beggar's own:** `process` (the command runner), `gates` (the trait, the sequence, the failures,
  a gate per tool), `crap` (crap4rust's report) and `scores` (the commit scoring). Paths are
  `serge4rust::<module>::<file>::<Type>`, one type per file, as the xtask had them: a repository's `main.rs`
  changes its imports from `xtask::` to `serge4rust::` and nothing else of their shape.
- **Every test came with the code,** under the same name: beggar's 121, now 127 with the six the parameters below
  were written against, test first.
- **What was beggar's is a parameter:** the subject and reason the coverage failure names (`CoverageGate::new`),
  the library's directory and crates the scoring reads (`LibraryScorer::new`, `ScoreSheet::new`, the `NoCrates`
  failure), and cargo-deny's fetch attempts (`DenyGate::new`), named above as a legitimate difference. Packages,
  manifests, thresholds, baselines and floors already were.
- **A gate says what it has always said.** The failures' words are unchanged, so beggar's stage 2 reads the same
  after the move as before it; beggar passes its own subject and reason to keep its coverage failure word for word.
- **`Stage2` is `Stage`:** a library's sequence runs whichever stage a repository builds.
- **Thresholds stay strings,** as the xtask had them: a ceiling reaches the tool as it was written, never as a
  float formatted in the current locale.
- **The fakes stay in the tests.** `FakeCommandRunner` and `FakeGate` are the library's test support, not its API;
  a repository with a gate of its own tests it with a fake of its own, until one is wanted here.
- **The library holds itself to its gates:** its own `xtask` runs stern4rust, dry4rust, crap4rust, twin4rust,
  iceberg4rust and cargo-deny over it, and its commits carry its scores. Beggar never ran crap4rust, twin4rust,
  iceberg4rust or dry4rust over its xtask; here they found it clean but for one near-duplicate,
  `TwinGate::run` beside `SternGate::run`, which `dry4rust-baseline.json` records as inherited.

Not in 0.2.0: gates for stingy4rust and ripe4rust, `cargo-shear`'s and the lock sync's gates, the
dependency-boundary check, and the few lines of hook glue each `main.rs` still writes -- a scratch directory named,
the message file read and written.

Decided for 0.3, at the owner's word (2026-11-27), and done in 0.3.0:

- **The hook glue moves in:** the scratch directory, and the message file read and written, so a repository's
  `commit-msg` support is one call.
- **Coverage over the library itself,** measured first, then held in its own stage 2.
- **The near-duplicate goes:** `TwinGate::run` and `SternGate::run` share one shape; once it is removed, nothing
  in `dry4rust-baseline.json` remains. The floor stays 25, the `*4rust` tools' own.
- **Neutral fixtures:** the moved tests name beggar's packages; they will name packages of no repository.
- **Kept as decided:** `Stage`, not `Stage2`; the fakes stay test support until a repository wants them.

---

## 0.3.0: what the next repositories need

Built on 2026-11-27. 0.2.1, written for faction and never released, is part of it.

- **A repository's own gates fail in their own words.** Faction, the third repository to move, has gates no other
  repository runs -- its chaos binary, its system tests under slotgate -- which stay in its `xtask`, as the gates
  only one repository has do. They implement `Gate` against the `CommandRunner` and run in `Stage`;
  `GateFailure::Own { reason }` carries their failure, said exactly as they give it. The repository keeps its own
  failure type, with its own tests, and turns it into this one; `Stage` names the gate before it.
- **The failures are non-exhaustive:** `GateFailure`, `ScoreFailure`, `ReportFailure` and `HookFailure`, so a way
  to fail added later breaks no repository; a `match` outside the crate carries a wildcard arm. Adding `Own` to an
  exhaustive enum was breaking, and so is this, once: hence 0.3.0. `StageFailure` and `LaunchFailure` are structs
  with private fields and needed nothing.
- **The runner hands processes an environment:** `SystemCommandRunner::with_environment`, beside `new()`, taken
  from faction's copy with its tests, so faction drops the copy.
- **The hook glue moved in:** `ScoringHook::new(&runner, directory, crates).run(message_file)` is a `commit-msg`
  hook's work -- the scratch directory under the temp dir, the scoring, the message file read and written, or the
  block printed -- with `HookFailure` saying what `main.rs` said. A repository's hook support is the runner and that
  call. Checked byte for byte against the glue it replaces.
- **Coverage is measured from clean data.** `CoverageGate` runs `cargo llvm-cov clean` before its report: after a
  toolchain change, test binaries the other compiler left were merged into the report and read as missed
  coverage, as beggar met on 2026-11-27. `--workspace` was not enough: it leaves the binaries of a cargo whose
  layout differs, 1.99's beside 1.100's; the whole coverage directory goes, the dependencies built again.
- **Cleared once a stage (0.3.1).** A stage with two coverage gates -- every tier, then one tier alone, as
  beggar's, cartel's and faction's -- paid that rebuild twice. `CoverageGate::reusing_build`, beside `new`, takes
  the same arguments and skips the clear: the build it measures on is the first gate's, made by the same compiler
  after the first had cleared. cargo-llvm-cov still removes the earlier run's profiles and the artifacts of the
  packages it measures before every run, so nothing of the first gate's measurement reaches the second's. (0.3.4
  corrects what this said, "the workspace members' artifacts": only the packages the run names.) A second
  constructor rather than a parameter: `new` keeps its meaning, so 0.3.1 breaks no repository.
- **Coverage over the library itself:** 97.74% of regions, 97.37% of functions, 98.97% of lines at the start,
  100% of each now, held by `CoverageGate` in its own stage 2. To reach the runner's lookup with no `PATH` at all,
  which no test can unset safely, the lookup is a struct of its own, `SearchPath`, handed its directories.
- **The near-duplicate is gone:** `TwinGate::run` and `SternGate::run` share `CargoSubcommand`, a struct with one
  method; dry4rust finds nothing at the floor of 25, and the baseline records nothing. The file stays: the gate
  reads it, and dry4rust refuses a baseline that is not there.
- **Neutral fixtures:** the tests name packages of no repository -- `widget`, `widget-harness`, crates `core` and
  `model` -- where they named beggar's.
- **Kept as decided:** `Stage`, not `Stage2`; the fakes stay test support until a repository wants them.

---

## 0.3.2: ripe4rust's gates

Built on 2026-11-28 for ripe4rust, the fourth repository to move. Its xtask ran three gates the library did not
have, and two the library had in a form it could not express; each came in beside what was there, so beggar's,
cartel's and faction's gates are what they were.

- **Three gates, generic, with their tests.** The technology-free core, `BoundaryGate`; cargo-shear's,
  `ShearGate`, with `IgnoreReasons` in a module of its own, `shear`, as crap4rust's report has `crap`; the lock sync,
  `CargoUpdateGate`. Everything ripe4rust set is a parameter: the boundary's package, allowed crates, crate root,
  required attributes, directories and forbidden modules, macros and methods are a `BoundaryRule` its `main.rs`
  builds, as iceberg4rust's, which shares the gate, will. The boundary's seams -- `SourceFiles` and
  `DiskSourceFiles`, `PackageDependencies`, `CrateRootAttributes` -- came with it, the same constructor taking them.
- **What ripe4rust's gates could say the library could not:** dry4rust's exclusions, a scan from a workspace's root
  with its xtask and its tests left out by full path -- `DryGate::excluding`, beside `new` -- and the scores of a
  library that is one crate at the repository's root, `core/`, whose block names that directory and has no total line
  -- `ScoringHook::single_crate`, beside `new`, byte for byte the block ripe4rust's commits carry. `new` could not
  even list such a crate: it reads each one as `<directory>/<name>`. Each is a second constructor, as
  `CoverageGate::reusing_build` is: `new` keeps its meaning.
- **Said as ripe4rust said it,** where a gate found what it exists to find or could not see what it was asked to
  judge: the findings, unexplained exceptions, an unused dependency, unreadable metadata, a package not in the
  workspace, a source unread or unparsable, nothing scanned -- new `GateFailure` variants, which the enum's
  `#[non_exhaustive]` admits, and `ScoreFailure::NoSource`. An exit code a tool does not document stays one failure
  whichever gate meets it, `CouldNotRun`, as since 0.2.0: ripe4rust's copies said some of those differently --
  `could not run, exit code 2`, `exit code Some(101)` -- and keeping that would take a second vocabulary for one
  failure. No green run shows them.
- **`cargo metadata` once:** the boundary and shear gates both read the members' manifests from it, through
  `CargoMetadata`, as `SternGate` and `TwinGate` stream through `CargoSubcommand`.
- **Under the library's file-risk ceiling of 5.** ripe4rust's boundary gate scored 6.01, under its ceiling of 7: the
  root's and the files' findings are `SourceScan`'s here, an object with tests of its own, and the gate keeps the
  manifest's. The disk walk lists every directory through one listing, so a subdirectory that cannot be read fails as
  the first does, and a portable test reaches it.
- **syn 3,** `full` and `visit`, which the tree already held through `serde_derive`; the port from ripe4rust's syn 2
  needed nothing but the collector's let-chain rewritten. `rust-version` stays 1.85, measured: the library builds,
  and its tests pass, on 1.85.0, and syn 3.0.10's own floor is 1.71.
- **Held to them, but for one.** Stage 2 runs the shear gate second, after stern4rust, and stage 1 starts with the
  lock sync, `cargo xtask sync`, as ripe4rust's does, while the library is in development. The technology-free gate
  cannot apply here: it asks a package to be `no_std`, to reach no process, file system, environment or stdout, and
  running tools, reading their files and printing their reports is this library's work. Its xtask is the same.

---

## 0.3.3: plain words, and a runner for a directory

Built on 2026-11-28. Additive, as 0.3.1 and 0.3.2 were, and held to it: no public item removed or re-signatured,
and no trait gains a required method -- the repositories implement serge's traits in their test fakes, and every
one of those still compiles. beggar's, cartel's and faction's xtasks were checked, every target, against it.

- **How a run ended is said plainly,** at the owner's word. `CouldNotRun` printed its `Option` with `{:?}` --
  `could not run, exit code Some(2)`, `could not run, exit code None` -- which 0.3.2 kept rather than take a second
  vocabulary for one failure. It now says what the house's xtasks said before serge4rust, for every gate alike:
  `could not run, exit code 2`, and for a run a signal ended, `could not run, terminated by signal`. `Unreported`,
  the one other failure that prints an exit code, says it the same way. The words are `ProcessEnd`'s, a record of
  the exit code with its `Display`, so a repository's own gate can say it as the library does. A variant, a field or
  a signature: none moved; a repository's test that asserts the old text takes the new.
- **A program started in a directory of the caller's choosing.** `CommandRunner` starts every program in the
  caller's directory, so stingy4rust's xtask keeps a `DirectoryRunner` and a `SystemDirectoryRunner` of its own for
  its own-budget gate, which runs cargo inside a fixture's workspace. `DirectoryRunner` is that trait here,
  `run_streaming_in(directory, program, args)`, with stingy's semantics -- streamed, the exit code answered, a
  program that never started a `LaunchFailure` -- and `SystemCommandRunner` implements it, with the environment it
  hands every process. A trait of its own rather than a method on `CommandRunner`: a required method would break
  every fake, and a trait here declares rather than implements, so there is no default to give one. Proved with a
  cargo alias defined in one scratch directory's configuration, under the target directory so the pinned compiler
  runs: one line of `cargo version` there, no such command beside it, alike on Linux, macOS and Windows, where
  stingy's test streamed a whole `cargo metadata` document into the log.
- **Two test strengths restored,** lost in the migrations: `ToolScoreParser`'s not-JSON test asserts the parser's
  reason again, not only the tool's name, and the dry gate has a test for a run with no exit code.
- **The toolchain at 1.100.1:** serge's own ripe round, `cargo ripe4rust plan` judging it ripe against both stages,
  applied and checked as the plan prescribes, the coverage directory removed first. `rust-version` stays 1.85: the
  code reaches for nothing newer.

---

## 0.3.4: the CRAP gate on clean data

Built on 2026-11-29, after two consumers' CRAP gates scored well-tested functions as barely covered: one scored a
fully tested function at 24% after an edit and `stern4rust --fix` reordered its file; at another, the clear its
xtask ran ahead of its CRAP gates left stale builds behind.

- **What goes stale, read in cargo-llvm-cov 0.9.1.** Before every run it cleans, with `cargo clean --package`, only
  the workspace members the run names (`clean_partial`, over `workspace_members.included`); to report, it hands
  `llvm-cov export` every executable under its directory whose name is any workspace member's target
  (`object_files`, over `workspace_members` -- all of them). A member's binary another run left is reported with
  this run's profiles. llvm-cov keeps one record per function name, the first object's, and objects go sorted by
  path: a validation package named `<library>-ladder` sorts before the library, `build/<library>-ladder/...`
  before `build/<library>/...`, so its copy of a function whose structure the reorder did not change was the one
  kept -- this run's counts at the lines the function had then, counts on comments and blank lines. A copy under
  another crate hash keeps its own record, never run. crap4rust adds up every record starting inside a function's
  lines.
- **Reproduced** in a scratch workspace of two members, `alpha` and `alpha-ladder`, whose tests call alpha: every
  function measured at 100% over both; the functions reordered under a comment; `cargo crap4rust --package alpha`
  then scored them 0% and 50%, `cargo llvm-cov report --text` showing counts on the comment lines. A 1.99 build in
  the coverage directory did the same through a 1.100 `cargo llvm-cov clean --workspace`, which left every one of
  its `deps/` binaries: the other consumer's gate cleared with `--workspace`, a day after its move from 1.99.
- **The fault is cargo-llvm-cov's,** and is not patched here: its clean is narrower than what it reports. crap4rust
  asks for an ordinary run, `cargo llvm-cov --json --package <each>`, and keeps no data of its own. The house's
  exposure was the CRAP gate: it measures coverage, through crap4rust, and cleared nothing, while the coverage gate
  has cleared since 0.3.0 -- and in the first consumer, as here, the CRAP gate runs first, on what the last stage
  left.
- **The clear is one object, `CoverageClear`,** `cargo llvm-cov clean --manifest-path <manifest>` once
  cargo-llvm-cov is found, the whole directory, both gates holding one; a clear that fails is a gate that could not
  run, and nothing is measured. `CrapGate::new` clears; `CrapGate::reusing_build`, beside it with the same
  arguments, does not, as `CoverageGate`'s pair. A gate behind one that cleared in the same stage reuses safely: the
  same compiler built from the same sources, so another package's copy of a function sits at the lines it has,
  and crap4rust keeps the better of two records at one line. Checked in the scratch workspace: one clear, the
  ladder's CRAP run, then alpha's on its build, alpha's functions at 100% beside the ladder's never-run copies.
- **`new` changes its meaning, in a patch.** It is the fix: a CRAP gate built as every repository builds it now
  measures from clean data without a line of theirs changing. The price is the dependencies built again where the
  clear runs; a stage pays it once by building every later measuring gate with `reusing_build`. The library's own
  stage 2 does: its CRAP gate clears, its coverage gate reuses.

---

## ripe4rust

- Every repository declares its stages as ripe4rust's gates (`[workspace.metadata.ripe4rust] gates = [...]`), so
  an upgrade can be judged ripe rather than asked.
- A `ripe` gate reports the plan and fails nothing: an upgrade being available is no breakage.
- Decided, at the owner's word: stage 1 runs no lock sync. ripe4rust's compatible units do that job -- `just ripe`
  plans each move and the round applies it under the declared gates -- and a blind sync inside them would move more
  than the upgrade being checked. `CargoUpdateGate` stays in the library; the library's own stage 1 no longer runs
  it.
