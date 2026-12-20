use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-divergence-landing",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 a Divergence or Defect work lands in the commit where its limitation is Resolved: work done and work land judge the full gate on the journal as it will be after the landing, so the ratchet of limitation states sees the work as landed; before, such a landing was refused"
    ),
    how: NonEmptyStr::new(
        "nothing to do. To lift a limitation, write status: LimitationStatus::Resolved(crate::work::<w>) in its record and land the work with it: cargo dacc work done <w> -- <the record file>; this is the only path, since a commit with Resolved before the landing is refused and work land cannot lift it. Content that regen_command generates from (upgrade records, decisions) is committed first with the limitation Live. The review of the work names the content commit; the status change of this one record at the landing does not make it stale, any other change of the record does. A landing that leaves the record Live is refused by the full gate"
    );
    action: UpgradeAction::None,
);
