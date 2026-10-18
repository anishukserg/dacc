use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-snapshot-dep-kinds",
    title: NonEmptyStr::new("Ревью вида зависимости в снимке рабочего пространства"),
    angle: NonEmptyStr::new(
        "Честно ли снимок называет вид зависимости, не превращает ли неизвестное в обычное, и что видит проект со снимком прежнего формата."
    ),
    work: crate::work::w_snapshot_dep_kinds,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("edd4fef0274f071d420f00ebc4ebefe79d60db2e")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Вид берётся из поля kind cargo metadata (null — normal, build, dev); отсутствующий или неизвестный вид — отказ emit workspace, а не тихий normal; зависимость в нескольких видах — по записи на вид, порядок детерминирован; снимок прежнего формата — workspace-stale с исправлением emit workspace, а скан его читает, чтобы сборка реестра не упала раньше шага калитки."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка edd4fef и тестами workspace_snapshot, component_completeness."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Скан проверяет deps=, но не хранит вид: хранить его пока некому. Работы w-rule-banned-edges, w-rule-acyclic, w-rule-lints-inherited должны добавить типизированные зависимости и отказывать на записи без вида с исправлением emit workspace."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Передаётся в промпты этих работ среза s-workspace-graph."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Словарь видов записан дважды — Kind в инструменте и KINDS в скане."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято: тот же прецедент, что у имени файла снимка; у скана нет открытого API для этого."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
