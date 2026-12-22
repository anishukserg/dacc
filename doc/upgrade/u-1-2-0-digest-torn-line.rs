use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-digest-torn-line",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 digest reads a cargo JSON line that has text after the value (the stderr of cargo between the line and its newline in the log of a nextest step) as the cargo message plus a line of text, and a refused cargo JSON line names why: cut inside a value, not valid JSON, or nested deeper than 1024 levels; in 1.1.0 such a line was refused with `unreadable cargo JSON line (deeper than 1024 levels, cut or not JSON)` whatever the cause, and its message was lost, among them the cause of a linker error without a span (work w-digest-torn-line)"
    ),
    how: NonEmptyStr::new(
        "nothing to change: the digest of a log with such a line now names the error itself (and for a linker error the section errors without a span) instead of the unreadable line. A script that matched the whole text `deeper than 1024 levels, cut or not JSON` matches the start `unreadable cargo JSON line` now, and the reason follows in the brackets: `cut inside a value`, `not valid JSON` or `nested deeper than 1024 levels`"
    );
    action: UpgradeAction::None,
);
