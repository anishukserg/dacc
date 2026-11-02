use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-tool-tree-compat",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "a newer tool works with a tree that pins an older dacc-work of the same major, from 1.1, and leaves the generated files to the pinned version: commit and work done do not regenerate AGENTS.md, the workspace snapshot, the rule projections and the upgrade-notes blocks (regen_command still runs), the gate steps directives, workspace, rules projections and changelog are not run, status does not call the files stale, and emit refuses with the new code generated-by-pin; tool-version-drift stays for a tree newer than the tool, of another major or pinned below 1.1, and commit, work done and every kind of emit (--check too) now check the version before they regenerate or write anything"
    ),
    how: NonEmptyStr::new(
        "nothing to do: a release no longer forces a commit on a project. Raise the pin (the dacc version of the registry, then cargo update) when the project wants the new release, and run cargo dacc emit all then. Until that, the files the pinned release generated are read by the pinned build and not rewritten by the tool, and a newer tool says so in one line: status shows generated:, commit and work done print not regenerated:, the gate names its four freshness steps as not run. A script that runs emit all against an older pin gets generated-by-pin, and emit all --check exits 0 without judging. A pin below 1.1 is refused as before: raise it to 1.1 or newer."
    );
    action: UpgradeAction::None,
);
