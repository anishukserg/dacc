use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-inflight-guard",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 `cargo dacc commit` of the content of a work (not the journal, not the work records, not a review record under <doc>/review/) prints a line before `next:` when a review snapshot of that work (refs/dacc/reviewed/<w-slug>) hangs and the commit carries the trailer `Dacc-Work: <w-slug>`: `warning: review snapshot of <w-slug> hangs and its tree differs from this commit <sha>: a review of the snapshot will not land (review-not-durable); …` when the tree of the commit differs from the tree of the snapshot (the review records, the journal, derived files, a raised doctest_floor and upgrade notes are not counted), `note: review snapshot of <w-slug> holds the tree of this commit: the review must name <sha>, …` when it is the same; in 1.1.0 the commit was silent, the review of the snapshot was left to a later `review-not-durable` of the landing (work w-inflight-content-guard)"
    ),
    how: NonEmptyStr::new(
        "nothing to change in a project: the commit still goes through, the exit code and the verdict (`COMMIT OK <sha>`) are the same, and the line is absent without a snapshot of the work and from the JSON outcome. A script that reads the output of `cargo dacc commit` line by line sees one more line before `next:` and the verdict; the way out the line names is a review that names a commit of the history, this one or a later content commit (a new snapshot only helps to read it)"
    );
    action: UpgradeAction::None,
);
