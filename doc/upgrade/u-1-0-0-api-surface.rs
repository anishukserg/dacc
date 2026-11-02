use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-api-surface",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new(
        "dacc_core::BreakingRef and dacc_core::GateRef are removed (the scan never generated them); dacc_scan::ScanError is #[non_exhaustive] and its Parse variant now carries `position: Option<Position>` and the record path instead of the bare module stem"
    ),
    how: NonEmptyStr::new(
        "replace BreakingRef and GateRef with the reference of the record kind you mean (AdrRef, SupersededRef, ...); add a wildcard arm to every match on ScanError and read ScanError::Parse { file, position, detail } with the new field (or `..`); ScanError now implements std::error::Error, so `?` into Box<dyn Error> works"
    );
    action: UpgradeAction::Required,
);
