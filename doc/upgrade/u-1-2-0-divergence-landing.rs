use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-divergence-landing",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 a Divergence work lands in the commit where its limitation is Resolved: work done and work land judge the full gate on the journal as it will be after the landing, so the ratchet of limitation states sees the work as landed; before, such a landing was refused"
    ),
    how: NonEmptyStr::new(
        "nothing to do. To lift a limitation, write status: LimitationStatus::Resolved(crate::work::<w>) in its record and land the Divergence work with it: cargo dacc work done <w> -- <the record file>; this is the only path, since a commit with Resolved before the landing is refused and work land cannot lift it. Content that regen_command generates from (upgrade records, decisions) is committed first with the limitation Live. The review of the work names the content commit; for the one record its origin names, the change of status at the landing does not make it stale if the macro fields other than status are equal (comments and elements outside the fields are not compared); anything else does. A Defect work lands without resolving (Live after its landing is consistent) and gets nothing forgiven: its Resolved goes in a separate commit after the landing"
    );
    action: UpgradeAction::None,
);
