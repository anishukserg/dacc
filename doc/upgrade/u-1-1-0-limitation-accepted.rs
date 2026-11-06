use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-limitation-accepted",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "a limitation! record can be accepted with a reason: the optional status field (status: LimitationStatus::Accepted(NonEmptyStr::new(\"...\")), written in the section after a semicolon) makes the limitation need no Divergence work and hold no slice; an accepted limitation together with a live Divergence work that names it does not build and the error names the limitation, while a dropped work does not get in the way; cargo dacc status names the number of accepted limitations, and cargo dacc ls limitation shows the status accepted and the reason"
    ),
    how: NonEmptyStr::new(
        "nothing to change: a limitation without the section is live and still needs a Divergence work. To record one the project knowingly will not fix, without a stub work, add the section: limitation!(\"l-x\", title: ..., violated: ...; status: LimitationStatus::Accepted(NonEmptyStr::new(\"why it is not fixed\"))); — use dacc_work::LimitationStatus with the layer crates, dacc::LimitationStatus on the facade. Drop the stub Divergence work and add the section: a dropped work does not get in the way, a planned or started one makes the build refuse, naming the limitation (accepted or declared by a live work, not both). The reason stays visible in cargo dacc status and ls limitation --status accepted; nothing checks that it makes sense. A fixed limitation is marked Resolved, not accepted; see u-1-1-0-limitation-status. See adr-2026-078"
    );
    action: UpgradeAction::None,
);
