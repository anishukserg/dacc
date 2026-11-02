use dacc::{nonempty_str, CommitSha, Finding, FindingState, NonEmptyStr, Reviewed, Reviewer};

dacc::review!("v-facade-profile",
    title: NonEmptyStr::new("Чтение работы по решению образца фасада"),
    angle: NonEmptyStr::new("Собирается ли реестр на одном фасаде, каков его состав."),
    work: crate::work::w_facade_decision,
    reviewer: Reviewer::Profile(crate::admission::a_facade_agent),
    reviewed: Reviewed::Commit(CommitSha::new("0123456789abcdef0123456789abcdef01234567")),
    findings: &[Finding {
        text: NonEmptyStr::new("Находка решена."),
        state: FindingState::Resolved {
            note: NonEmptyStr::new("Пояснено, как именно."),
        },
    }],
    authors: nonempty_str!["Проверяющий"],
    decided_at: dacc::date!(2026, 11, 2);
);
