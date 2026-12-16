use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-hook-verdict",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 the pre-commit hook of a tree with a tool of its own (a tools/ manifest) prints the whole verdict of the external gate, as a direct `cargo dacc gate` does: `GATE OK (16 of 16; extra 1 of 1; attacks 20; tests: profile fast, skipped tests 3, binaries 20)` with the attacks (and the minimum toolchain), the extra steps, the test profile, the steps not run and the form of the nightly, records and journal-only tiers; in 1.1.0 the hook read only the counts and the records tier from the JSON of the gate and printed `GATE OK (16 of 16)`. The JSON verdict of the gate gains `extra_passed` and `extra_total`, present only when the project has extra steps (work w-hook-verdict-tests)"
    ),
    how: NonEmptyStr::new(
        "nothing to change in a project: the line is longer and the exit code of the hook is the same. A script that matched the line of the hook as exactly `GATE OK (<n> of <m>)` or `GATE OK (records tier: <n> of <m>)` matches its start instead (the records tier now ends with `; checked: <packages>`, as in the direct gate). A reader of the JSON verdict that refuses unknown fields reads `extra_passed` and `extra_total` too: the two fields appear only in the verdict of a project with extra steps, and the JSON of a project without them is the same as in 1.1.0"
    );
    action: UpgradeAction::None,
);
