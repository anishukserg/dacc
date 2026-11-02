use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-typed-discharge",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("the discharge of a known-debt entry is a typed reference: DebtDischarge::ByWork or DebtDischarge::ByDebt; the string discharge of decision 55 is gone"),
    how: NonEmptyStr::new(
        "replace every string discharge of a known-debt entry with DebtDischarge::ByWork(crate::work::<work>) or, for a debt of the product registry, DebtDischarge::ByDebt(crate::debt::<DEBT>) after naming the flat debt ids file with the dacc.toml key debt_ids; match on DebtDischarge must name both variants; rule_discharges_live takes the product debt status table (debt::STATUS) as a third argument; a debt entry discharged by a closed or unknown product debt is a build error naming the debt"
    );
    action: UpgradeAction::Required,
);
