use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-limitation-accepted",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "a limitation! record can be accepted with a reason: the optional field accepted (Some(NonEmptyStr::new(\"...\"))), written in the section after a semicolon, makes the limitation need no Divergence work and hold no slice; the reason together with a live Divergence work that names the limitation does not build and the error names the limitation, while a dropped work does not get in the way; cargo dacc status names the number of accepted limitations, and cargo dacc ls limitation shows the status accepted and the reason"
    ),
    how: NonEmptyStr::new(
        "nothing to change in your records: a limitation without the section builds and behaves as before, so a Divergence work still has to declare it. To record a limitation the project knowingly will not fix, without a stub work, add the section: limitation!(\"l-x\", title: ..., violated: ...; accepted: Some(NonEmptyStr::new(\"why it is not fixed\"))); (dacc::NonEmptyStr through the facade). Drop the stub Divergence work and add the section: a dropped work does not get in the way, a planned or started one makes the build refuse, naming the limitation (accepted or declared by a live work, not both). Nothing checks that the reason makes sense; it stays visible: cargo dacc status shows the number of accepted limitations and cargo dacc ls limitation --status accepted lists them with their reasons. See adr-2026-077"
    );
    action: UpgradeAction::None,
);
