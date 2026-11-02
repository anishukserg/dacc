use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-loosen-right",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("the Rights of every admission! record gains the field loosen; work land refuses a commit that loosens the ratchet to a profile without it"),
    how: NonEmptyStr::new(
        "add `loosen: false` to the rights of each admission! record, and `loosen: true` only for the profile that may land a commit carrying a Dacc-Loosen trailer; a record without the field no longer compiles; the loosen: true of the maintainer is itself a grant of rights, and in a project that has no profile holding loosen yet nobody can land it normally: it goes into the one bootstrap commit of u-1-0-0-admission-approved-through, landed by the maintainer profile as DACC_EXECUTOR=<maintainer> cargo dacc work done <w-slug> -m \"<TYPE>(scope): initial approval of admission rights\" --trailer \"Dacc-Loosen: initial approval of rights at the upgrade\" -- dacc.toml doc/admission/<maintainer>.rs, which also sets admission_approved_through; that grant counts as landed by this landing; optionally set loosen_requires_signature = \"true\" in dacc.toml to require a signed loosening commit (git verify-commit)"
    );
    action: UpgradeAction::Required,
);
