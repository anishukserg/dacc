use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-review-binds-tree",
    title: NonEmptyStr::new("Ревью привязки проверки к проверенному коммиту"),
    angle: NonEmptyStr::new(
        "Засчитывается ли проверка только за то, что прочитано: что сравнивается, какие пути прощены и почему, можно ли расширить прощённое без названия, что с прежними записями и с перебазированием."
    ),
    work: crate::work::w_review_binds_tree,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("81ee76efd873c3d6dc7f0eb73fdc29b8abba70a3")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Сравниваются деревья названного коммита и приземляемого (git diff-tree), поэтому перебазирование, не тронувшее путей вне перечня, проверку не обесценивает; прощены записи проверок, журнал, порождённые DACC файлы и derived_paths из dacc.toml дерева родителя — правка в самом приземлении ничего не прощает, а новый путь — ручка ослабления; отсутствующий коммит — отказ review-stale, а не пропуск; прежние записи честно переведены в Reviewed::Unbound."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка 81ee76e (review_binding.rs, land_independence.rs, схема review!) и тестами review_binds_tree, derived_paths_loosening."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Снимок для проверки делается git stash create — висячий коммит без ссылки: сборка мусора может удалить его до приземления, и проверка станет review-stale без вины кода."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Заведено заявкой i-review-snapshot-ref."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Правило вводится той же работой, что и поле reviewed: запись этой проверки на мастере не скомпилировалась бы до схемы. Работа разделена: коммит схемы без правила, затем эта проверка с названным снимком, затем приземление правила, которое судит само себя по ней."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Порядок исполнен без ослабления правила; дерево приземления равно снимку с точностью до этой записи и журнала."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 18),
);
