use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-limitation-agreement",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 the scan generates, for each limitation record whose status it reads from the text (Live, Accepted or Resolved, or no status section), a constant assertion that the status class read from the text equals the class of the value the compiler sees (dacc_work::limitation_status_class): a type shadowing LimitationStatus in the record file, or any other divergence, is a build error naming the limitation slug (work w-limitation-status-agreement)"
    ),
    how: NonEmptyStr::new(
        "nothing to do for a registry whose status text and value agree: it builds as before. A record whose status is not one of the three literal forms is not asserted. The text reader now knows raw strings and char literals: ls, show and status read such a record by its real status, not as it was misread before. If the build names a limitation, write its status in one of the three literal forms and remove the type or constant that shadows it"
    );
    action: UpgradeAction::None,
);
