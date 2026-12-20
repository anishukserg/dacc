use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-third-party-deps",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "a project can require a record for every direct third-party dependency of its workspace members: doc/workspace.tsv has a new seventh field ext= with the direct dependencies of the member that are not members, as <name>:<kind>:<source> (kind normal, build or dev, source registry, git or path; for example ext=chrono:normal:registry,syn:build:registry), ordered by name and then normal, build, dev, and the registry has a new record kind third_party in doc/third_party/ (slug tp-<package>, fields title and package), read by ls, show, find, refs and where. The check is on only when the directory doc/third_party/ exists: then the build of the registry crate refuses a dependency without a record, a record of a package that no member depends on directly and two records of one package (ScanError::ThirdParty), and a snapshot without ext= (ScanError::StaleSnapshot). A registry without the directory builds as before, and a snapshot of 1.1.0 with six fields is read"
    ),
    how: NonEmptyStr::new(
        "nothing to do for a project without doc/third_party/: its registry builds as before. A project that wants the check runs cargo dacc emit workspace and commits the snapshot (it gains the ext= field), then adds doc/third_party/tp-<package>.rs, one per direct third-party dependency of any member and any kind, the dacc crates the project depends on among them: dacc::third_party!(\"tp-<package>\", title: NonEmptyStr::new(\"what the package gives\"), package: NonEmptyStr::new(\"<package>\"),); (dacc_work::third_party! on the layer crates). The slug is the file name, package is the name in Cargo.lock. A script that reads the snapshot takes ext= as the seventh tab-separated field, absent in a snapshot of 1.1.0"
    );
    action: UpgradeAction::None,
);
