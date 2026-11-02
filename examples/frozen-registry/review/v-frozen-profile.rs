use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-frozen-profile",
    title: NonEmptyStr::new("Чтение работы по решению"),
    angle: NonEmptyStr::new("Собирается ли запись, каков её состав."),
    work: crate::work::w_frozen_decision,
    reviewer: Reviewer::Profile(crate::admission::a_frozen_agent),
    reviewed: Reviewed::Commit(CommitSha::new("0123456789abcdef0123456789abcdef01234567")),
    findings: &[Finding {
        text: NonEmptyStr::new("Находка решена."),
        state: FindingState::Resolved {
            note: NonEmptyStr::new("Пояснено, как именно."),
        },
    }],
    authors: nonempty_str!["Проверяющий"],
    decided_at: dacc_core::date!(2026, 11, 2),
);
