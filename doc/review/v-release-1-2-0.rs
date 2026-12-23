use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-release-1-2-0",
    title: NonEmptyStr::new("Выпуск 1.2.0: тексты и дата"),
    angle: NonEmptyStr::new("Ревьюер прочитал коммиты 3898c1c и b397a5f и сверил каждую новую фразу с кодом. Пункт о каталогах тестов сверен со стражем в dacc-core (test_helpers) и коммитом 801fad8. Фраза о крейтах макросов сверена с `git diff v1.1.0` их src. Фраза README сверена с командой upgrade и порождением блока Upgrade notes. Проверку выпуска читал по логу, сам не запускал. Правки по замечаниям сверил дирижёр (правило Б)."),
    work: crate::work::w_release_1_2_0,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("7e109b01acad049bbd1c4d2613a74505f7dcb19e")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P3] CHANGELOG.md:72-76 пункт о w-tests-temp-leak говорил, что тесты никогда не убирали свои каталоги. Часть стражей убирала. Копились каталоги упавших и убитых прогонов и тестов без уборки, а имена были разной формы."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 7e109b0: пункт переписан; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] CHANGELOG.md:72-76 «clears the directories of dead pids» неточно: уборка идёт только на Linux и только когда создаётся новый каталог того же имени. Не сказано, что интеграционные тесты кладут каталоги под каталог сборки (CARGO_TARGET_TMPDIR)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 7e109b0: оба уточнения в пункте; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] CHANGELOG.md:72-76 «the product does not change» неточно для опубликованного dacc-core: он получил скрытый признак test-helpers вне умолчания."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 7e109b0: пункт называет признак, поведение инструмента не меняется; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] CHANGELOG.md (пункт о линтах и крейтах макросов) и README.md:92-94 (фраза о переходе) длиннее соседних строк."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 7e109b0: строки перенесены до ≤ 99 знаков; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] README.md:92-94 фраза о переходе 1.1.0 → 1.2.0 читалась как два источника, хотя Upgrade notes порождены из тех же записей."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 7e109b0: фраза переписана; сверено дирижёром.") },
        },
    ],
    authors: nonempty_str!["Claude Sonnet"],
    decided_at: dacc_core::date!(2026, 12, 23),
);
