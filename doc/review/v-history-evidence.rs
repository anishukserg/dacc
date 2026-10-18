use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-history-evidence",
    title: NonEmptyStr::new("Ревью восстановления из истории"),
    angle: NonEmptyStr::new(
        "Закрыт ли путь мимо прав и независимости через событие evidence = history, не наказана ли честная история импорта и честно ли названо, чего проверка не различает."
    ),
    work: crate::work::w_history_evidence,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("618f332f3c8dbe14205b79fd206547427a7bb573")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Новое событие landed с evidence = history принимается, только если записано так, как пишет импорт: коммит одного журнала (и порождённых путей проекта), у работы нет других событий, названный коммит в истории и не чужой работы, а он и все коммиты с трейлером этой работы лежат в графе истории строго до первого коммита с событиями журнала — по графу, а не по датам, которые пишет автор коммита. Это сильнее предложенного проверяющим правила: оно не пропускает сегодняшний коммит кода с написанной руками записью «из истории»."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка cacfba0 (journal_history.rs) и сверкой S2 618f332: patch-id изменений автора по его четырнадцати файлам до и после перемотки совпадает, CHANGELOG получил только пункт записи перехода."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Граница: запись одного журнала, написанная руками для работы без событий, все коммиты которой старше журнала, неотличима от импорта и проходит; коммит без трейлера принимается на слово человека, как у импорта; мелкий клон в CI отказывает закрыто."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято как названная граница в journal_landing.rs, journal_history.rs, GUARANTEES.md и записи перехода."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
