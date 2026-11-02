use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-claim-time",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("the claim a worktree takes on a work (the ref refs/dacc/claims/<work>) gains a second line, claimed_at=<journal time>, the time of the started event; metrics reads it for the claims in flight; a claim written by the new cargo-dacc looks abandoned to the old one"),
    how: NonEmptyStr::new(
        "upgrade the cargo-dacc of every worktree of the repository together: a claim written by the new tool looks abandoned to the old one, which reads both lines as the owner path, matches no live worktree and lets its own work next take the work over; claims written before the upgrade (one line, worktree=<root>) are read as before and show claim time unknown in metrics; no migration of existing claims is needed, and a claim is released when its work lands or is dropped; if worktrees on different tool versions were mixed, run cargo dacc status in each and check that no work is held twice"
    );
    action: UpgradeAction::Required,
);
