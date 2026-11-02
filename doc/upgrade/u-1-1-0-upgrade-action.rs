use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-upgrade-action",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "an upgrade! record says whether the project must act: the optional field action (UpgradeAction::Required, UpgradeAction::None, or Unmarked for a record of the old form) is written in the section after a semicolon, and cargo dacc upgrade shows the required records first with their how text and the others one line each, within the ceiling of the reading commands; the how text of a record of DACC itself is at most 900 bytes"
    ),
    how: NonEmptyStr::new(
        "nothing to change in your records: a record without the section builds as before and reads as Unmarked, which cargo dacc upgrade shows as required. To say that a record of yours needs no action add a section after the semicolon: how: ...; action: UpgradeAction::None (use dacc_work::UpgradeAction, or dacc::UpgradeAction through the facade; Required is the other value, Unmarked the default). cargo dacc upgrade [<from>] <to> [--full] [--format json] now prints the required records first with their how (for all of them, or for none when they do not fit 8 KB: then one line each and the way to the how, cargo dacc show <id> or --full), then the others one line each with the cut named (shown X of Y); in JSON every record has the field action and how_shown says whether the how is there; cargo dacc ls upgrade --status required lists them. The enum is #[non_exhaustive]; see adr-2026-076"
    );
    action: UpgradeAction::None,
);
