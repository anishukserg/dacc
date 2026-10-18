use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-rule-pattern-inventory",
    title: NonEmptyStr::new("Ревью меры PatternInventory"),
    angle: NonEmptyStr::new(
        "Не дублирует ли мера ForbiddenPattern с известным долгом, не прячет ли постоянные места под долг и не обходит ли ёмкость долга, называется ли каждое ослабление."
    ),
    work: crate::work::w_rule_pattern_inventory,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("3200bc0230ca2a27f7f48dc5e74c2bc2a5a35ab0")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Инвентарь — поле записи правила, а не known: закреплённое место не долг, не имеет условия погашения и не входит в debt_capacity, иначе сотни мест unsafe переполнили бы ёмкость. Exact по сути двусторонний храповик без смысла долга, единственное новое сравнение — RatchetDown без устаревшей записи; поиск вхождений переиспользует судью ForbiddenPattern, ручки шаблона и области общие; новая ручка mode relaxed; закрепление мест при вводе правила требует Dacc-Loosen, как исходный долг."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено отчётом и сверкой S 01a6bb0 и S2 3200bc0: patch-id тридцати файлов автора совпадает, собственная правка loosening.rs та же, CHANGELOG получил только пункт записи перехода."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "В RatchetDown снижение не записывается само: emit читает записи, а не исходники, и файл, потерявший места, допускает возврат к прежнему числу, пока закрепление не понижено."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято как названная цена режима в inventory.rs, материале среза и записи перехода; понижение — ужесточение без трейлера."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
