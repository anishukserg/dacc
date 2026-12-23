use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-lint-debt",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 a commit that grows the number of lines with the lint-debt label, or of root #![expect(, #![allow( and #![cfg_attr( lines in *.rs outside the registry directory, is a loosening of the ratchet when the parent commit already sets clippy lints in a manifest outside the registry directory (a `[workspace.lints.clippy]` or `[lints.clippy]` table, or the same keys written as `clippy.<lint> = …`, `clippy = { … }` or `lints.clippy.<lint> = …`): without a Dacc-Loosen trailer the hook and the gate refuse it as loosening-unstated and name the knob (lint debt grew, root lint attributes grew). Counted by git grep -c, a decrease is free (work w-lints-standard). The range checks (msg-check --range, push-check, the recheck of the journal in the gate) judge this knob only for a commit whose Cargo.lock pins dacc-work 1.2.0 or higher; a fresh landing (work land, work done) and the commit being created judge it always (work w-loosening-knob-since)"
    ),
    how: NonEmptyStr::new(
        "existing root attributes do not matter: only a growth of the count against the parent is a knob, an equal or smaller count is free. Pay the debt down instead of growing it: fix the place and remove its root attribute. A deliberate growth carries a Dacc-Loosen: <reason> trailer from a profile that holds the loosen right. Lint debt growth is judged like the files of u-1-2-0-quality-files: by every commit of the work at landing, by unpushed commits at push-check"
    );
    action: UpgradeAction::Required,
);
