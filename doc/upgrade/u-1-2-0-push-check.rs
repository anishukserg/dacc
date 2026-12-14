use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-push-check",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "cargo dacc hook pre-push no longer judges the pushed commits itself: in 1.1.0 it checked the landings in the journal, the external names and the dependency policy (cargo deny), and from 1.2.0 it only refuses archive branches, a push to an address that is not a configured remote (by name, url or pushurl), a pushed commit without a verdict of the current tool version, and a pushed tip without a tip verdict. The checks moved to the new command cargo dacc push-check [<remote>] [--tip <rev>] (decision 83, work w-push-check), which judges the commits not yet on the remote (messages, journal landings, external names, cargo deny on the tip against a fresh advisory database) and records a verdict per commit in .git/dacc-push-verdicts; a verdict holds for the tool version that wrote it and for the current list of external names. A project whose own hook calls cargo dacc hook pre-push gets refusals on every push until push-check has run"
    ),
    how: NonEmptyStr::new(
        "run cargo dacc push-check [<remote>] before every push; for a tag or a branch that is not HEAD name the tip: cargo dacc push-check <remote> --tip <ref>. A repeated run checks only the commits without a verdict of the current tool version, and a new tool version asks for the verdicts again. After the push the range from the remote branch to the tip is empty, so push-check is a command for before the push, not for a runner on a server; a server check calls cargo dacc gate --full, cargo dacc msg-check --range <before>..<after> and cargo dacc gate --journal-only --base <before> --at <after>"
    );
    action: UpgradeAction::Required,
);
