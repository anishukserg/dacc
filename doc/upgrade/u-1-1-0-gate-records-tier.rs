use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-gate-records-tier",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("the pre-commit hook gives a commit whose paths are all registry records (the adr, rfc, thrust, slice, work, review, limitation, obligation, upgrade, intake and invariant records, the journal, CHANGELOG.md, AGENTS.md and the derived_paths of dacc.toml) a shorter records tier of the gate, which runs the steps of form and freshness, formatting, and clippy, nextest and doc of the registry crate and of the workspace crates that depend on it, and neither the code probe nor the attacks, so a commit of records stops waiting for the checks of code that it did not change; the verdict names the tier (GATE OK (records tier: N of M; checked: ...), and tier and packages in JSON), while every other path, a first commit, a merge, a project with gate_command, a journal that adds a landing, the new flag --commit-tier of cargo dacc commit and cargo dacc gate and the variable DACC_COMMIT_TIER keep the commit tier, landing and CI run the full tier as before, and the proof of a records-tier commit is kept in its own file, dacc-proofs/records/<hash>, which only a records-tier commit reads and an older cargo-dacc never sees"),
    how: NonEmptyStr::new(
        "nothing to change to keep the old cost: a project with gate_command and a registry that is not a workspace member already keep the commit tier; otherwise a commit of records now tests only the registry crate and the crates that depend on it through Cargo, so a crate that reads registry files without that dependency is not tested by such a commit: add the dependency, or commit with cargo dacc commit --commit-tier (DACC_COMMIT_TIER=1 for a plain git commit); derived_paths widens the records tier, so list only generated files that are not code there; keep gate --full in CI"
    );
    action: UpgradeAction::None,
);
