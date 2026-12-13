use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-dupes-names",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "three public additions: dacc_knowledge::DocStatus::name() and dacc_work::WorkState::name() return the lowercase name a status or a work state has in the output of the access commands and the roadmap (draft, active, deprecated, superseded; planned, started, landed, abandoned), and dacc_journal::format::is_full_object_id(text) tells whether a text is a full git object id (40 or 64 lowercase hexadecimal digits)"
    ),
    how: NonEmptyStr::new(
        "nothing is required: the additions break no code. Code that keeps its own match from DocStatus or WorkState to a name can call DocStatus::name() or WorkState::name() instead (LandedFromHistory is named landed, SupersededBy is named superseded, as in the output of the tool); code that checks a full object id by hand can call dacc_journal::format::is_full_object_id"
    );
    action: UpgradeAction::None,
);
