use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-6-0-landing-right",
    from: NonEmptyStr::new("0.5.2"),
    to: NonEmptyStr::new("0.6.0"),
    subject: NonEmptyStr::new("work land requires the landing right"),
    how: NonEmptyStr::new(
        "set DACC_EXECUTOR to an admission profile with landing: true before cargo dacc work land; a profile without the landing right is refused with landing-denied; the profile is an admission! record in doc/admission/<profile>.rs: dacc_work::admission!(\"a-maintainer\", identity: dacc_work::Identity::Human { name: NonEmptyStr::new(\"Name\") }, rights: dacc_work::Rights { authorship: true, landing: true, irreversible: true, loosen: false }); the scan reads the directory doc/admission, so it must exist; since 0.7.0 the rights are decided on the tree of the PARENT of the landed commit, so the record must be in a commit before the work that uses it is landed (see the notes on loosen and admission_approved_through)"
    ),
);