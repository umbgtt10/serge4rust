# Open points

What the library knows it owes, and what waits for which release.

## Regroup `gates/` at the next breaking release

`src/gates/` holds 21 files since 0.3.7 added `OctopusGate`, one more than stern4rust's directory-file-count
allows; `stern4rust-baseline.json` records that one offence (owner, 2026-12-25). Three more debts sit in the same
folder, recorded in `mudball4rust-baseline.json` since 0.3.6: `gates/boundary/source_scan.rs` and
`gates/house_rules/house_rules_command.rs` import `gates/gate_failure.rs`, and the second
`gates/cargo_subcommand.rs`, files of their parent folder.

One regrouping clears all four: the gate kit -- `Gate`, `GateFailure`, `Stage`, `StageFailure` and the helpers the
gates share -- into a folder of its own, beside the tools' gates, `boundary/` and `house_rules/`, which then import
it as a sibling. It moves public paths every repository's xtask imports (`gate::Gate` in some 55 places,
`gate_failure` in 39, `stage` in 20), so it is a breaking release, 0.4.0, and each repository changes its imports
when it takes it. One knot to untie first: `GateFailure` names `boundary/`'s `SourceReadFailure`, so moving it out
of `gates/` as it stands would make a loop between the two folders.
