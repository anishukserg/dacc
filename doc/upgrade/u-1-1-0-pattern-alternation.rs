use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-pattern-alternation",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("a pattern of ForbiddenPattern, MarkerNear and PatternInventory takes alternatives separated by |, and the code sign | is written \\|"),
    how: NonEmptyStr::new(
        "to forbid several spellings with one rule write alternatives separated by | in the pattern of ForbiddenPattern, MarkerNear or PatternInventory: pattern: \".unwrap( | .expect(\". There are no groups: a bare | always separates alternatives of the whole pattern, so write the path in every alternative (angarabase::A | angarabase::B). At one position the longest alternative wins, matches never overlap, the order is free. The code sign | is written \\| (a raw string r\"a \\|\\| b\" in a rule! record, or \"a \\\\|\\\\| b\"). Refused: an empty alternative, the same alternative twice, a backslash followed by anything but |. The ratchet (Dacc-Loosen trailer) charges for a dropped alternative that no remaining one covers and for a new alternative that contains an old one or overlaps it at an end; any other added alternative, a reorder and an ordinary narrowing are free; adr-2026-070"
    );
    action: UpgradeAction::None,
);
