use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-rule-banned-edges",
    title: NonEmptyStr::new("Ревью меры BannedEdges"),
    angle: NonEmptyStr::new(
        "Судит ли скан запрещённое ребро по снимку при сборке реестра, не запрещает ли запрет на опечатку ничего, называется ли сужение видов ослаблением."
    ),
    work: crate::work::w_rule_banned_edges,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("f12d88d35401aecec35b7c02b6a071ac689278f8")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Скан выпускает const-утверждение на каждое ребро снимка от from к to во всех видах, а запрещён ли вид, решает компилятор по записи правила (edge_not_banned: направленно, точно, суждение закрыто для чужой меры); пустой список видов — все виды; член from или to вне снимка — отказ скана, иначе запрет на опечатку ничего бы не запрещал; known у запрета — отказ: у запрета нет долга; ручки edge changed и kinds narrowed сравнивают действующее множество видов."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка f12d88d (dacc-work graph.rs, edges.rs) и мутационными проверками автора на атаках."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
