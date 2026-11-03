use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-project-init",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("a new command, cargo dacc init [--doc <directory>] [--dry-run] [--format json] (decision 75), starts DACC in a git tree: a registry crate on the facade dacc as a workspace member, dacc.toml, AGENTS.md, drafts of the first records, the profile of the owner and the command that lands the first work; and a registry directory that is missing, adr apart, now counts as empty, so no .gitkeep stub is needed; cargo dacc work new writes the record in the form of its registry"),
    how: NonEmptyStr::new(
        "nothing to change in a project that already keeps a registry: init refuses a tree that has dacc.toml or the registry directory. A registry with .gitkeep stubs builds as before, and a stub may be deleted: a missing directory other than adr is an empty one, while adr stays required and a registry without a decision is refused as before; the price is that a typo in the name of a registry directory (doc/invariants instead of doc/invariant) gives an empty kind of records and no error, because only adr is required and the rest is held by the links between records and the tests of the project. cargo dacc work new reads the manifest of the registry: a dacc-work dependency keeps the direct form byte for byte, a dacc dependency alone gets dacc::work! and use dacc::{...}, and a manifest it cannot read that way gets the direct form"
    );
    action: UpgradeAction::None,
);
