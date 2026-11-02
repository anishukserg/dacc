use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-access-new-kinds",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("cargo dacc ls, show, refs and find know the records intake!, component! and rule!: ls takes the kinds intake, component and rule, with the status of an intake equal to its outcome (Open, BecameWork, DecidedBy, Answered, Noted, Rejected), of a component equal to its rules entry (macro or exempt) and of a rule equal to clean or debt by its known debt, and with --status filtering them as it does for the other kinds; a component and a rule have no title, so ls and find print a summary of the fields instead (member, subsystem and owner; measure and parameters); show gives these three kinds a new JSON field \"fields\" (an object of the parsed fields of the record, null for a field the record lacks; the other kinds answer as before, without the field) and prints the fields before the source in text; refs links an intake with the works, decisions, specifications and invariants it names and with the works that name it, a component with its workspace member (kind member) and, when its rules entry is Macro, with every rule, and a rule with its origin decision and with the components under it, and a link that no record names itself carries \"via\": \"rules-entry\" in JSON and (via rules entry) in text; the kind values that find, where and survey print widen by intake, component and rule, drift counts anchors named by these records as referenced, and AGENTS.md gains a line naming ls, show, refs and find with the kinds of ls"),
    how: NonEmptyStr::new(
        "nothing to do: new kinds and keys only. ls takes the kinds intake, component and rule (the status is the outcome of an intake, the rules entry of a component, clean or debt of a rule) and --status filters them; show gives them a JSON field fields; refs links them. A script that matches on the kind of a record in dacc-ls, dacc-show, dacc-refs or dacc-find output adds intake, component and rule (a wildcard arm is enough) and ignores the optional key via in dacc-refs entries. Read these records with cargo dacc ls, show and refs, not with ripgrep over doc/intake, doc/component and doc/rule; cargo dacc emit all refreshes AGENTS.md"
    );
    action: UpgradeAction::None,
);
