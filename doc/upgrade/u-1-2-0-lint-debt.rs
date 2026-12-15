use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-lint-debt",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 a commit that grows the number of lines with the lint-debt label, or of root #![expect(, #![allow( and #![cfg_attr( lines in *.rs outside the registry directory, is a loosening of the ratchet when the parent commit has a clippy lints table (`[workspace.lints.clippy]` or `[lints.clippy]` in a manifest outside the registry directory): without a Dacc-Loosen trailer the hook and the gate refuse it as loosening-unstated and name the knob (lint debt grew, root lint attributes grew). Counted by git grep -c, a decrease is free (work w-lints-standard)"
    ),
    how: NonEmptyStr::new(
        "pay the debt down instead of growing it: fix the place and remove its root attribute; a deliberate growth carries a Dacc-Loosen: <reason> trailer from a profile that holds the loosen right. A project that sets clippy lints and keeps root #![allow( or #![expect( attributes sees the knob from its first commit on 1.2.0, so count them before the update"
    );
    action: UpgradeAction::Required,
);
