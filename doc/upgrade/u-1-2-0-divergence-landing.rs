use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-divergence-landing",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 a Divergence or Defect work lands in the commit where its limitation is Resolved: work done and work land judge the full gate on the journal as it will be after the landing, so the ratchet of limitation states sees the work as landed; before, such a landing was refused"
    ),
    how: NonEmptyStr::new(
        "nothing to do. To lift a limitation, write status: LimitationStatus::Resolved(crate::work::<w>) in its record and land the work with the record in the same commit: cargo dacc work done <w> -- <the record file>, or work land <w> after a commit that holds it. An ordinary commit that marks a limitation Resolved by a work that has not landed is still refused, and a landing that leaves the record Live is refused by the full gate before the commit"
    );
    action: UpgradeAction::None,
);
