use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-upgrade-notes-generated",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("the Upgrade notes of CHANGELOG.md are generated from the upgrade! records: cargo dacc emit changelog [--check] writes the lines between the markers <!-- dacc:upgrade-notes <version> --> and <!-- /dacc:upgrade-notes --> (each alone at the start of a line), one item per record whose to is that version, in the order of the file names of the records, wrapped greedily at 80 characters with a two-space continuation indent; cargo dacc commit and work done regenerate the file and include it, the gate gains the step changelog (19 steps, and help --format json lists them in a new order), cargo dacc status lists a stale file, and the codes changelog-stale and changelog-block are new"),
    how: NonEmptyStr::new(
        "nothing to do for a release you have not marked: a project without a CHANGELOG.md or without any marker is not judged, and releases older than the oldest marked block are hand-written history that is never judged. To have the notes of a release generated put the line `<!-- dacc:upgrade-notes 1.2.0 -->` (the version is the to of the records) under the paragraph that introduces the list and the line `<!-- /dacc:upgrade-notes -->` after it, run cargo dacc emit changelog [--check] and commit CHANGELOG.md; only the lines between the markers are rewritten. A release newer than the oldest marked block must have its block before its records are committed (changelog-block); a stale block is refused as changelog-stale; commit and work done regenerate it. Removing a marked block needs a Dacc-Loosen trailer. The gate gains the step changelog after rules: read gate_steps of help --format json by name"
    );
    action: UpgradeAction::None,
);
