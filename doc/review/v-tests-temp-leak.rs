use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-tests-temp-leak",
    title: NonEmptyStr::new("Два круга по f0c9e43 и e3e2b81 (ветка), перенос в master коммитами 801fad8 и b171ec1741b65961b4e31695b529f9be5bf8b7c8: один страж каталогов сценариев тестов с уборкой; удаление непустого каталога, живой pid, признак test-helpers и счётчики закрыты; находки закрыты"),
    angle: NonEmptyStr::new("Круг 1 по f0c9e43 (родитель fabfca5): НЕ ГОДНО, одна P2 и шесть P3 (review-leak). Круг 2 по e3e2b81 и feaf301: одна P3 косметическая (review-leak-r2). Сверено: мутанты исполнителя mut-1..7 и мутант remove_dir_all → remove_dir убиты; замер на тестовой машине: +43 каталога dacc-* за прогон до правки, 0 после; проба защиты .cargo/mutants.toml: правка даёт loosening-unstated."),
    work: crate::work::w_tests_temp_leak,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("b171ec1741b65961b4e31695b529f9be5bf8b7c8")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1 P2-1. crates/dacc-core/src/test_helpers.rs:71 и tests/scenario_dir.rs:31-44: удаление на успехе проверено только на пустом каталоге, мутант remove_dir_all → remove_dir выживает."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта e3e2b81 (ветка): тест успеха пишет файлы и вложенный каталог, мутант убит; перенесено в master коммитами 801fad8 и b171ec1741b65961b4e31695b529f9be5bf8b7c8; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-1. scenario_dir.rs:80, test_helpers.rs:101-107: живой pid проверен только на pid 1, мутант is_alive → pid == 1 выживает."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта e3e2b81 (ветка): тест живого дочернего процесса, мутант убит; перенесено в master коммитами 801fad8 и b171ec1741b65961b4e31695b529f9be5bf8b7c8.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-2. crates/dacc-core/Cargo.toml:23-25, src/lib.rs:73, tools/nightly/mutants:83: без признака test-helpers мутанты и тесты стража тихо пропадают."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта e3e2b81 и feaf301 (ветка): файл стража исключён в .cargo/mutants.toml, файл назван в quality_files; перенесено в master коммитами 801fad8 и b171ec1741b65961b4e31695b529f9be5bf8b7c8.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-3. hooks_cases/lock_race.rs:12-20 и dacc-scan: счётчики LINT-DEBT в оставшихся expect устарели, калитка их не судит."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта e3e2b81 (ветка): счётчики пересчитаны; перенесено в master коммитами 801fad8 и b171ec1741b65961b4e31695b529f9be5bf8b7c8.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-4. doc/work/w-tests-temp-leak.rs:11: исход не называет dev-зависимость фасада dacc (crates/dacc/Cargo.toml:27-29)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта e3e2b81 (ветка): зависимость названа в исходе; перенесено в master коммитами 801fad8 и b171ec1741b65961b4e31695b529f9be5bf8b7c8.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-5. test_helpers.rs:101-104: живость по /proc/<pid> неверна в другом пространстве pid."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта e3e2b81 (ветка): в шапке названа граница пространства pid; перенесено в master коммитами 801fad8 и b171ec1741b65961b4e31695b529f9be5bf8b7c8.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-6. crates/dacc-scan/src/debt.rs:48-53, lib.rs:227: фикстуры скана под каталогом сборки видят dacc.toml самого DACC (registry_bypass.rs:46, trial_advice.rs:47)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято без правки, решение дирижёра. Та же связь была у прежних тестов под CARGO_TARGET_TMPDIR. Ключа debt_ids в dacc.toml нет. Если он появится, в корень фикстуры кладётся пустой dacc.toml.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 P3-7. dacc.toml:137: строка комментария в 125 знаков длиннее соседних (93-99)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта в коммите b171ec1741b65961b4e31695b529f9be5bf8b7c8 (master): хвост строки перенесён, калитка приняла без Dacc-Loosen.") },
        },
    ],
    authors: nonempty_str!["Claude Sonnet"],
    decided_at: dacc_core::date!(2026, 12, 23),
);
