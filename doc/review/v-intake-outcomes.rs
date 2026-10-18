use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-intake-outcomes",
    title: NonEmptyStr::new("Ревью исходов заявки Answered и Noted"),
    angle: NonEmptyStr::new(
        "Закрывают ли новые исходы заявку честно: проверяется ли Noted только для наблюдений компиляцией, не сходятся ли новые исходы с работой, видит ли их калитка срока закрытыми."
    ),
    work: crate::work::w_intake_outcomes,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("57f3433c68361a4d557f037a0799cd4aa5a60eb7")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "KnowledgeRef (решение, спецификация, инвариант) — типизированная ссылка, несуществующая запись — E0425; Noted не у наблюдения — const-утверждение E0080; сверка с работами перечисляет закрытые исходы явно, без подстановки _, и Answered и Noted с работой Request не сходятся; калитка срока, status, метрики и уровни видят их закрытыми; восемь атак с контролями, мутационная проверка утверждения Noted проведена; руководство помечает два пробела закрытыми в 1.1."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка 6bc6b7c, сверкой S2 a452255 и S3 57f3433 по хэшам файлов и тестами intake_ttl, intake_outcomes."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Автоподъём точного пола атак в work done меняет dacc.toml после снимка, а dacc.toml не прощён привязкой проверки: работа, добавляющая атаки, получила бы review-stale на собственном приземлении."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Здесь пол поднят в самом снимке S3; расхождение механизмов будет заведено заявкой после приземления."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Вывод cargo test показал два блока doctest-ов dacc_work (36 и 51) — возможная причина скачка числа атак из заявки i-attack-count-flake."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Передаётся в работу w-attack-count-flake."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
