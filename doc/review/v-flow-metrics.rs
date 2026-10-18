use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-flow-metrics",
    title: NonEmptyStr::new("Ревью метрик потока"),
    angle: NonEmptyStr::new(
        "Детерминированы ли метрики, сходятся ли с git и с тем, что говорят калитка и status, и не ломает ли запись времени захвата смешанные версии инструмента."
    ),
    work: crate::work::w_flow_metrics,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    // Запись до привязки проверки к дереву: прочитанный коммит не назван.
    reviewed: Reviewed::Unbound,
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Определения записаны в документации модулей; часы не участвуют (два прогона с паузой совпадают побайтно); число долга идёт через тот же known_debt, что калитка и status; захваты в полёте считает одна функция claims::in_flight для work next и metrics; 498 из 820 служебных коммитов, 5 коммитов w-readme-badges и цикл w-import-attestation сверены с git независимо."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено отчётом и тестами flow_metrics и work_claims."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Захват получил вторую строку claimed_at, и старый инструмент читает новый захват как брошенный: рабочие копии одного репозитория на разных версиях могут взять одну работу дважды."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Записано шагом перехода u-0-7-0-claim-time: обновлять инструмент всех рабочих копий вместе."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Доля служебных коммитов 60,7 % посчитана по всей истории и не показывает, снизил ли её work done (решение 63) — для этого нужно окно."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Заведено заявкой i-metrics-window."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Раздел Upgrade notes в CHANGELOG.md — вывод upgrade, который держится руками: новая запись upgrade! не попадает в него сама, и калитка этого не видит."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Заведено заявкой i-changelog-upgrade-notes."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 18),
);
