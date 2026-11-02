use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-landing-executor",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("the journal names who landed a work: the gate and landed events gain an optional field executor (the profile whose landing right was checked); work land and work done always write it, the fold exposes it (Journal::landed_by), metrics counts landings per executor and work state shows who landed; dacc_journal::Kind::Gate and Kind::Landed have a new field executor: Option<String>"),
    how: NonEmptyStr::new(
        "old events need no migration: the field is optional when read, and an event without it folds and gates exactly as before; add executor: None (or a profile) to every struct literal of Kind::Gate and Kind::Landed in code that builds events, and `..` or an executor binding to exhaustive patterns on them; declare the executor of the landing with git config dacc.executor <profile> (DACC_EXECUTOR overrides it) naming a doc/admission/<profile>.rs record that holds the landing right, which work land and work done already required; the gate refuses a new journal.toml event of kind gate or landed that names no executor (a landing restored from history excepted) or names one with no admission record in the tree before the commit, with the code journal-executor-unknown"
    );
    action: UpgradeAction::Required,
);
