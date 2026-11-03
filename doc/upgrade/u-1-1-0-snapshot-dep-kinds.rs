use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-snapshot-dep-kinds",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("doc/workspace.tsv names the kind of every dependency: the deps= field lists the dependencies on members of the same workspace as <name>:<kind>, kind is normal, build or dev (for example deps=dacc-core:normal,dacc-journal:dev); a dependency declared in several kinds is one entry per kind, entries are ordered by name and then normal, build, dev; external crates are not in the snapshot; the header of the file describes the format; the snapshot of 1.0.0 (names without kinds, a one-line header) is stale"),
    how: NonEmptyStr::new(
        "only a project that keeps doc/workspace.tsv does this: without that file the gate steps workspace and rules are not run, and there is nothing to regenerate. There, run cargo dacc emit workspace and commit doc/workspace.tsv (cargo dacc commit regenerates it itself). The snapshot of 1.0.0 (names without kinds, a one-line header) is stale: until it is regenerated the build of the registry crate is refused with ScanError::StaleSnapshot, and the gate step workspace and cargo dacc status report it stale with this fix. In the new snapshot deps= lists the dependencies on members of the same workspace as <name>:<kind>, kind normal, build or dev (deps=dacc-core:normal,dacc-journal:dev), one entry per kind, ordered by name, then normal, build, dev; external crates are not in it. A script of the project that reads deps= splits an entry at the colon. Nothing else in the project changes"
    );
    action: UpgradeAction::Required,
);
