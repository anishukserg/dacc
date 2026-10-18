use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-rule-forbidden-pattern",
    title: NonEmptyStr::new("Ревью первой обобщённой меры ForbiddenPattern"),
    angle: NonEmptyStr::new(
        "Годится ли формат параметров для остальных мер решения 68, ловит ли шаблон только код, называется ли каждое ослабление, и не бывает ли правило пустым и при этом зелёным."
    ),
    work: crate::work::w_rule_forbidden_pattern,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("52ebabc0192b53cf28570cb468f1ab56597e3487")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Проекция параметров ведётся одной таблицей схемы и строго расширяет прежнюю: для старых мер она побайтно та же, что у 1.0.0, а старый инструмент новую меру отвергает; шаблон сопоставляется по лексемам вне комментариев и строк, область — свой разборщик шаблонов путей без зависимостей; каждое ослабление (шире область, шаблон, ловящий меньше, production_only, рост долга) названо отдельной ручкой; скан проверяет параметры записи при сборке реестра; проверки на крейте-фикстуре — настоящий cargo check."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка f51c6a1 (forbidden.rs, loosen.rs, схема), снимка 0a08d91 (gate/rules/scope.rs) и сверкой S3 52ebabc: разность S2→S3 побайтно равна изменению мастера 6c84712→a596282 (одинаковый patch-id)."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Область, не выбирающая ни одного файла ни в одном члене, молча выключала правило — опечатка в области делала проверку пустой и зелёной."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Исправлено в работе: шаг rules отказывает с кодом rule-scope-empty, сумма сканируемых файлов по всем членам; status показывает то же."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Область отсчитывается от корня члена, и правило действует во всех членах: «только в крейте X» не выразить; один шаблон на правило, без альтернатив; шаблон лексический и обходится переименованием импорта."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Выбор члена передаётся работе w-rule-scope; альтернативы — позже; лексическая граница названа в решении 68 и в документации шаблона."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
