use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-build-dir-sweep",
    title: NonEmptyStr::new("Два круга по ветке (ea10792…ca3dac5, база ac31eac): три P2 и четыре P3 круга 1 и четыре P3 круга 2 закрыты; перенос в master коммитами 77cdaf5, c58c6a7 и 7068414, все находки закрыты"),
    angle: NonEmptyStr::new("Сверено: мутации m1–m8 (sweep-logs/mut), 17 мутаций правки круга 1 (sweep-logs/fix1) и мутации P3; замер на копии каталога сборки 431 МБ: сборка после чистки идёт не с нуля; проба verifier по N1 (шаг без JSON падал на проверке каталога); что вне каталога сборки ничего не удаляется (круг 1, «Что проверено»). После переноса в master весь dacc-cli на тестовой машине: 2111 прошли, 0 упали."),
    work: crate::work::w_build_dir_sweep,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("7068414519123932290fd7b1ab71d488b7f20e11")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1 P2-1. Время записи не спасает запись, если журнал знает её хэш давно: цикл «удалил — пересобрали — удалил»."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта dbaeac8 (ветка): время единицы — max(журнал, самое новое внутри записи), мутация max убита; сверено кругом 2; перенесено в master коммитами A–C (77cdaf5, c58c6a7, 7068414).") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1 P2-2. Каталоги с неизвестным хэшем судились по mtime самого каталога; хэш бинарей и examples не попадал в журнал."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта dbaeac8 (ветка): каталоги судятся по самому новому времени внутри, хэш бинаря берётся у соседа по (dev, ino) или из .fingerprint; мутации убиты; сверено кругом 2; перенесено в master коммитами A–C (77cdaf5, c58c6a7, 7068414).") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1 P2-3. Чистка удаляла то, что соседний прогон dacc использует вне замков cargo."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта dbaeac8 (ветка): замок dacc-sweep/use.lock, общий у сборки, исключительный без ожидания у чистки; мутации замка убиты; сверено кругом 2; перенесено в master коммитами A–C (77cdaf5, c58c6a7, 7068414).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-1. Отказанный каталог шумит в каждом прогоне; cargo dacc sweep молчит о ссылке."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта dbaeac8 (ветка): отметка часа и при отказе, sweep называет отказ; сверено кругом 2; перенесено в master коммитами A–C (77cdaf5, c58c6a7, 7068414).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-2. Выживающие по рассуждению мутации: let _held, shows_digest, settled()."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта dbaeac8 и 5d002d7 (ветка): точка наблюдения и тесты замков и шагов без JSON, граница incremental; все мутации убиты; сверено кругом 2; перенесено в master коммитами A–C (77cdaf5, c58c6a7, 7068414).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-3. Тексты: абзац run в README без пометки 1.2.0, назначение run, неполное ограничение."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта dbaeac8 (ветка): README, описание run и ограничение l-build-dir-sweep-scope дополнены; сверено кругом 2; перенесено в master коммитами A–C (77cdaf5, c58c6a7, 7068414).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-4. cargo dacc run --manifest-path чистит каталог чужого проекта окном текущего дерева, не названо."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта dbaeac8 (ветка): названо в ограничении, README и описании run; сверено кругом 2; перенесено в master коммитами A–C (77cdaf5, c58c6a7, 7068414).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N1. Замок use.lock и каталог dacc-sweep/ появлялись в каталогах шагов без JSON (проба на тестовой машине)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта ca3dac5 (ветка): замок берут только шаги с JSON, тест шага без JSON закреплён; перенесено в master коммитами A–C (77cdaf5, c58c6a7, 7068414).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N2. Общий замок ждал без срока и молча."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта ca3dac5 (ветка): строка ожидания на stderr, затем ожидание конца чистки; перенесено в master коммитами A–C (77cdaf5, c58c6a7, 7068414).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N3. Лишние stat в hard_linked: имя сверялось после stat."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта ca3dac5 (ветка): имя сверяется до stat; перенесено в master коммитами A–C (77cdaf5, c58c6a7, 7068414).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N4. package_name неверно разбирал форму git+ с запросом."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта ca3dac5 (ветка): запрос отрезается, форма git+ в тесте; перенесено в master коммитами A–C (77cdaf5, c58c6a7, 7068414).") },
        },
    ],
    authors: nonempty_str!["Claude Sonnet"],
    decided_at: dacc_core::date!(2026, 12, 23),
);
