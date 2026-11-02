use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-history-evidence",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("the gate step journal judges a new landed event with evidence = \"history\": until now such an event, written into the journal by hand, passed the whole gate without a right of landing, an independent review or any proof, because the landing recheck exempts a restoration from history; the gate now takes a new one only in the form cargo dacc journal import writes it and otherwise refuses with the code history-evidence-invalid, naming the journal entry and the reason, and a fix line"),
    how: NonEmptyStr::new(
        "nothing to change in a project that restores its past with cargo dacc journal import before it works through the journal: both --land <work> and --land <work>=<commit> pass. The gate step journal now refuses a NEW landed event with evidence = \"history\" written by hand (history-evidence-invalid). A restoration is accepted only in the form the import writes: (1) a commit of the journal alone (journal.toml, the former journal directory, derived_paths), not a merge; (2) the work has no other event; (3) the named commit exists, lies before the commit that records it, and carries no work trailer or this work's; (4) it and every commit with the work's trailer predate the first commit whose journal holds an event. A work done after the journal began is landed with work next and work done, or work land <w-slug> --commit <revision>. Events already in the base are not judged"
    );
    action: UpgradeAction::Required,
);
