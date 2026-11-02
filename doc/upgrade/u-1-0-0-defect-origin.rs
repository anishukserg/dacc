use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-defect-origin",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("dacc_work::WorkOrigin has a new variant Defect { specification, violated }: a defect fix named by the broken promise itself, without a separate limitation! record; work land requires --red-before for it exactly as for Divergence"),
    how: NonEmptyStr::new(
        "add a wildcard or a Defect arm to every exhaustive match on dacc_work::WorkOrigin (WorkOrigin is deliberately not #[non_exhaustive]); to fix a defect, create the work with cargo dacc work new <w-slug> --origin defect --rfc <rfc-slug> --violated \"<the broken promise>\" instead of declaring a limitation! record first; keep Divergence and limitation! for known limitations you want to list, not as the price of every fix; the work lands only with --red-before <test> (the test must fail on the parent commit), and an empty violated text does not compile"
    );
    action: UpgradeAction::Required,
);
