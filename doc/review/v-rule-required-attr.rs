use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-rule-required-attr",
    title: NonEmptyStr::new("Ревью меры RequiredAttr"),
    angle: NonEmptyStr::new(
        "Требует ли мера включённый lint вместо того, чтобы повторять его проверку; честно ли сравнение атрибутов и что мера не видит."
    ),
    work: crate::work::w_rule_required_attr,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("84a0a2eac07709c8f3f4b2b9943c9c179a4ae735")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Мера ищет атрибут, а не судит код: проверку делает компилятор или clippy, правило гарантирует, что её не выключили (принцип решения 68). Совпадение — токен в токен на верхнем уровне корневого файла; подчинения нет ни в одну сторону, с обоснованием: перекрытие уровней lint-ов атрибутами модулей сделало бы любое рассуждение о подчинении ложным. Корень, которого нет среди сканируемых файлов, — ошибка, а не проход; долг — единица на корень под двусторонним храповиком; любое изменение attr — ручка."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка 84a0a2e (attr.rs, check.rs, loosen.rs) и мутационными проверками автора."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Мера не видит уровней lint-ов из [lints] манифеста, из RUSTFLAGS и атрибутов на модулях; проект, пишущий атрибут в корне иначе, записывает долг или правит корень."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято как названная граница в документации attr.rs и в материале среза."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
