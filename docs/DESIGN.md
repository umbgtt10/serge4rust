# serge4rust: the plan

Status: **0.3.1 built**: 0.2.0 from beggar's xtask, the pilot, 0.3.0 for faction, the hook in one call, the
coverage gate on clean data and the failures non-exhaustive, and 0.3.1, a second coverage gate reusing the first's
build. Beggar, cartel and faction run on 0.3; the other repositories still carry their copies.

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
  after the first had cleared. cargo-llvm-cov still removes the earlier run's profiles and the workspace members'
  artifacts before every run, so nothing of the first gate's measurement reaches the second's. A second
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

## ripe4rust

- Every repository declares its stages as ripe4rust's gates (`[workspace.metadata.ripe4rust] gates = [...]`), so
  an upgrade can be judged ripe rather than asked.
- A `ripe` gate reports the plan and fails nothing: an upgrade being available is no breakage.
- To decide: whether the stage-one lock sync takes only what ripe4rust judges ripe, rather than every compatible
  version.
