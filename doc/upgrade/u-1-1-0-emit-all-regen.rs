use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-emit-all-regen",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "cargo dacc emit all regenerates everything generated, as its name says: AGENTS.md, the workspace snapshot, the rule projections and the upgrade-notes blocks of CHANGELOG.md, then the regen_command of dacc.toml, with the same generators that commit and work done call; it names each changed file and the number of unchanged ones, a failing step is a refusal with the new code regen-failed, and emit all --check compares the same files at once without writing and without running regen_command"
    ),
    how: NonEmptyStr::new(
        "nothing to do: the command now does what its name says. cargo dacc emit all also writes doc/workspace.tsv, the rule projections and the upgrade-notes blocks of CHANGELOG.md when the project has them, and runs regen_command; a file the project never had is not created (emit workspace and emit rules create them) and the answer names it. Unlike in commit, a failing generator or regen_command is a refusal with the code regen-failed, and what was written stays. emit all --check names every stale file at once with the code of the first, writes nothing and does not run regen_command, because a foreign command may write files. The answers changed: emit all prints regenerated: <path> per file and emit all: N changed, M unchanged instead of AGENTS.md written, and --check starts with emit all --check: fresh: <files> instead of AGENTS.md is fresh; a script that matches the old lines adapts"
    );
    action: UpgradeAction::None,
);
