use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-third-party-deps",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 a project can require a record for every direct third-party dependency of its workspace members: doc/workspace.tsv has a new seventh field ext= with the direct dependencies of the member that are not members, as <name>:<kind>:<source> (kind normal, build or dev, source registry, git or path; for example ext=chrono:normal:registry,syn:build:registry), ordered by name and then normal, build, dev, and the registry has a new record kind third_party in doc/third_party/ (slug tp-<package>, fields title and package), read by ls, show, find, refs and where. The check is on only when the registry has at least one third_party! record and the project keeps doc/workspace.tsv (without the snapshot there is nothing to compare with, and the build passes): then the build of the registry crate refuses a dependency without a record, a record of a package that no member depends on directly and two records of one package (ScanError::ThirdParty), and a snapshot without ext= (ScanError::StaleSnapshot). A registry without records builds as before, and a snapshot of 1.1.0 with six fields is read"
    ),
    how: NonEmptyStr::new(
        "only a project that keeps doc/workspace.tsv does this: run cargo dacc emit workspace and commit the snapshot (cargo dacc commit regenerates it itself). Until then the gate step workspace, cargo dacc rules and cargo dacc status report it stale; the registry build is not refused, a snapshot of six fields is read. A project that wants the check of third-party records adds doc/third_party/tp-<package>.rs, one per direct third-party dependency of any member and any kind, the dacc crates among them: dacc::third_party!(\"tp-<package>\", title: NonEmptyStr::new(\"what the package gives\"), package: NonEmptyStr::new(\"<package>\"),); (dacc_work::third_party! on the layer crates). Only such records turn the check on. The slug is the file name, package is the name in Cargo.lock. A script that reads the snapshot takes ext= as the seventh tab-separated field, absent in 1.1.0"
    );
    action: UpgradeAction::Required,
);
