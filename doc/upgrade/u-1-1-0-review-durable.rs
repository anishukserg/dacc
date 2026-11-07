use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-review-durable",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "a review! that names a commit outside the history of the landing commit is refused with the new code review-not-durable by work land, work done and the recheck of landings in the journal (gate --journal-only, pre-push, CI): a review snapshot (cargo dacc review snapshot, git stash create) is such a commit, a clone of the project never receives it; the order of the checks is: the commit exists (review-stale), it is in the history (review-not-durable), the trees agree (review-stale); work done without paths on a clean tree no longer refuses with no-paths-listed and lands a commit that carries only the journal and the regenerated files, cargo dacc commit without paths still refuses; the next: line of review snapshot and AGENTS.md say that the snapshot is for reading and cannot be landed; landings already in the journal whose review names a snapshot stay as they are: a clean clone refuses them, and the boundary that closes them is a separate decision of the owner"
    ),
    how: NonEmptyStr::new(
        "commit the content of the work; have the review! name that commit (reviewed: Reviewed::Commit(CommitSha::new(\"<sha of the content commit>\")), the tree is the same); commit the record; land with cargo dacc work done <w-slug> -m \"<subject>\" without paths: it lands a commit that carries only the journal. A review snapshot (review snapshot, git stash create) is for reading and cannot be landed. After a rebase the review names the rebased commit: record it again, the tree is the same. RedBefore of a journal-only landing is taken from the nearest earlier commit of the work (its Dacc-Work trailer) that adds or changes test files: red on its parent, green on the landed tree. See adr-2026-079"
    );
    action: UpgradeAction::Required,
);
