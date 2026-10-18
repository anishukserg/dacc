use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-rule-acyclic",
    title: NonEmptyStr::new("Ревью меры Acyclic"),
    angle: NonEmptyStr::new(
        "Находит ли проверка цикл в любой части графа, не зависит ли от порядка рёбер, закрыто ли суждение и честно ли снято предупреждение компилятора о долгом вычислении."
    ),
    work: crate::work::w_rule_acyclic,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("59d82d7ac2fe85ec8d2ca9994c7210cf398c21a0")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "graph_is_acyclic — топологическое удаление (Кан) на массивах фиксированной длины в const-контексте: цикл в любой части графа находится, порядок рёбер не важен, петля на себя — цикл, повторное ребро учитывается и снимается дважды; ребро на имя вне членов и чужая мера — не ацикличен; живые рёбра выбирает kinds правила, скан передаёт все. Путь цикла в сообщении — подсказка скана, вердикт за компилятором; known у правила — отказ: цикл не долг одного члена."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка 59d82d7 (dacc-work graph.rs, cycles.rs), атаками с контролями и мутационной проверкой фильтра видов."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "На 400 членах и 800 рёбрах срабатывал запрещающий по умолчанию lint long_running_const_eval; утверждение скана помечено #[allow(long_running_const_eval)]."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято: lint ограничивает время вычисления, а не верность; снятие стоит на порождённом утверждении, а не на крейте, тест на 300 членах проходит за секунды."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
