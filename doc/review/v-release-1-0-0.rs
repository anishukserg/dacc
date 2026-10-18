use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-release-1-0-0",
    title: NonEmptyStr::new("Ревью выпуска 1.0.0"),
    angle: NonEmptyStr::new(
        "Поднята ли версия везде, где она живёт; правдивы ли записи перехода, руководство и CHANGELOG; не ослаблено ли правило без обратной силы тем, что версия инструмента сравнялась с версией правила."
    ),
    work: crate::work::w_release_1_0_0,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("26acd6d53cb6883ad9ca22cc2029e42f30df7263")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Версия рабочего пространства и девяти path-зависимостей — 1.0.0 в Cargo.toml и Cargo.lock, version::NEXT_RELEASE — (1, 0, 0); 24 записи upgrade! переименованы в u-1-0-0-* с to = 1.0.0, все 32 идентификатора совпадают с файлами; руководство, GUARANTEES и CHANGELOG называют 1.0.0; upgrade 0.6.0 1.0.0 печатает 24 шага; тесты, clippy, fmt, gate --full зелёные, conformance — L4 всех шести подсистем."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка 26acd6d и отчётом проверок."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "В разделе Upgrade notes не было шага review-binds-tree (0040147): раздел держался руками, и новая запись в него не попала."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Раздел перепорождён из реестра; автоматизация — открытая заявка i-changelog-upgrade-notes."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Версия инструмента сравнялась с версией правила NEXT_RELEASE, поэтому случай «создаваемый коммит закрепляет версию ниже правила» больше не возникает; тест диапазона теперь закрепляет версию инструмента во второй половине и по-прежнему ждёт landing-denied."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято: изменение названо в комментарии теста, правило без обратной силы не ослаблено — коммиты с 0.6.0 освобождены, с 1.0.0 судятся."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Проба диапазона от github/master слабая: 52 коммита закрепляют 0.6.0 и освобождены, а пробный коммит сделан низкоуровневыми командами git после отказа в --no-verify и событий журнала не несёт."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Проба считается справочной и в решение не входит; первое настоящее судимое событие — приземление этой работы под 1.0.0."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 18),
);
