# serge4rust: the plan

Status: **design**. Nothing here is built yet.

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

## ripe4rust

- Every repository declares its stages as ripe4rust's gates (`[workspace.metadata.ripe4rust] gates = [...]`), so
  an upgrade can be judged ripe rather than asked.
- A `ripe` gate reports the plan and fails nothing: an upgrade being available is no breakage.
- To decide: whether the stage-one lock sync takes only what ripe4rust judges ripe, rather than every compatible
  version.
