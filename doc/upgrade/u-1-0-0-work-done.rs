use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-work-done",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("the ritual is shorter: cargo dacc work done <w-slug> (-m <text> | -F <file>) [-- <paths>] lands a work in one commit with one run of the full gate, regenerates AGENTS.md, the workspace snapshot and the rule projections, raises the attack floor, and closes the slice when the last work lands; the executor comes from git config dacc.executor <profile> (DACC_EXECUTOR overrides it); cargo dacc status gives the position and the next command"),
    how: NonEmptyStr::new(
        "declare the work and its slice first with a commit of its own: cargo dacc work new <w-slug> --slice <s-slug> --origin toil --justification <text> --taxon <subsystem of your taxonomy.rs> --radius local --title <text> --outcome <text> writes doc/work/<w-slug>.rs (radius names are lower case: local, crate, contract, persistent, irreversible; a Toil work takes no radius above local); the slice file is written by hand; commit with cargo dacc commit -F <file> -- <paths> (untracked files are included only when named); then cargo dacc work done <w-slug> -F <file> -- <paths> with the content, naming directories and files, never target; a Toil work declares a radius no higher than Local; the tree must hold the admission record of the executor in the PARENT commit, a refusal landing-denied or unlanded-grant means the profile or its grant is not in force there"
    );
    action: UpgradeAction::None,
);
