use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-review-durable",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "a review! that names a commit outside the history of the landing commit is refused with the new code review-not-durable by work land, work done and the recheck of landings in the journal (gate --journal-only, pre-push, CI): a review snapshot (cargo dacc review snapshot, git stash create) is such a commit, a clone of the project never receives it; the order of the checks is: the commit exists (review-stale), it is in the history (review-not-durable), the trees agree (review-stale); work done without paths on a clean tree no longer refuses with no-paths-listed and lands a commit that carries only the journal and the regenerated files, cargo dacc commit without paths still refuses; the next: line of review snapshot and AGENTS.md say that the snapshot is for reading and cannot be landed; landings already in the journal whose review names a snapshot stay as they are: a clean clone refuses them, and the boundary that closes them is a separate decision of the owner"
    ),
    how: NonEmptyStr::new(
        "commit the content of the work; have the review! name that commit (reviewed: Reviewed::Commit(CommitSha::new(\"<sha of the content commit>\")), the tree is the same); commit the record; land with cargo dacc work done <w-slug> -m \"<subject>\" without paths: it lands a commit that carries only the journal. A review snapshot (review snapshot, git stash create) is for reading and cannot be landed. After a rebase the review names the rebased commit: record it again, the tree is the same. A work that needs RedBefore (Defect, Divergence, persistent, irreversible) lands only if the landing commit carries the red test: content commit, its revert, the review record, the content again. See adr-2026-079"
    );
    action: UpgradeAction::Required,
);
