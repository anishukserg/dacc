use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-upgrade-notes-generated",
    title: NonEmptyStr::new("Ревью порождаемых Upgrade notes"),
    angle: NonEmptyStr::new(
        "Ушла ли ручная копия, не прощает ли привязка проверки ручную прозу CHANGELOG и не сужается ли проверка молча снятием разметки."
    ),
    work: crate::work::w_upgrade_notes_generated,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("7a1c65a3a44f6d53ca75d47ea3e755e3921458df")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Блоки Upgrade notes между маркерами порождаются из записей upgrade! генератором DACC в прежнем формате (блок 1.0.0 воспроизведён побайтно), коммит их перепорождает, шаг калитки changelog отказывает на устаревшем блоке и на выпуске без блока; проза вне маркеров не трогается; проект без маркеров не затронут."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимков 8cb8e4b и c943aa8 и тестами upgrade_notes_changelog."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Работа, добавившая запись upgrade! после проверки, получала бы review-stale: work done перепорождает CHANGELOG после снимка."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Исправлено в работе: привязка прощает различие CHANGELOG, только если обе стороны равны после вычистки содержимого помеченных блоков с сохранением маркеров; неразбираемая сторона — расхождение; правка прозы и снятие маркера — review-stale."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Снятие разметки старейшего блока молча сужало бы то, что судит калитка."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Исправлено в работе: ручка changelog block removed (удаление, отступ, переименование, удаление файла) требует Dacc-Loosen. Снимок S3 7a1c65a сверен с S2 c943aa8: изменения автора побайтно те же, loosening.rs отличается ровно изменением мастера, CHANGELOG — добавленным пунктом required-attr."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
