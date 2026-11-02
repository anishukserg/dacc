use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-pattern-gap",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("a pattern of ForbiddenPattern, MarkerNear and PatternInventory takes a bounded gap ..N between two parts: from 0 to N tokens of any kind in one statement, N from 1 to 64"),
    how: NonEmptyStr::new(
        "to find a call and a later token in the same statement write a gap between two parts of the pattern, pattern: load ( ) ..12 . ok ( ) or assert ! ( ..32 . is_ok ( ) ) ; a gap skips from 0 to N tokens of any kind and is written as two dots and a plain decimal number right after them, N from 1 to 64 (..0, ..65, ..08, ..0x8, ..8u8, ..8.5, ..1_0 and ...8 are refused with the reason; .. 8 with a space stays the code sign); it stands between two parts, never first or last, at most four to an alternative; the skipped tokens hold no ; and are balanced in ( ) [ ] { }, so a gap never leaves the group it began in; the shortest occurrence counts, and under production_only skipped tokens in test code spoil the occurrence; the ratchet charges for any change of a gap (pattern changed), as a longer gap takes the position of the old occurrence; RequiredAttr takes no gap; nothing to migrate"
    );
    action: UpgradeAction::None,
);
