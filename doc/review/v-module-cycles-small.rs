use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-module-cycles-small",
    title: NonEmptyStr::new("Один круг по w-module-cycles-small (4f861e2, родитель 820b41e; правка P3 397bd7f): перенос кода без смены поведения, три цикла модулей разорваны по смыслу, API и видимость прежние, база циклов — шесть удалений, находки P3 закрыты"),
    angle: NonEmptyStr::new("Круг 1 по 4f861e2 (родитель 820b41e): ГОДНО С ЗАМЕЧАНИЯМИ, P1 и P2 нет (review-cycles-small). Проверено. (1) Перенос без смены поведения: удалённые строки старого файла сверены с добавленными (git diff -U0, затем diff). event.rs в event_kinds.rs совпадает построчно, добавлены документация модуля и use crate::proof::Proof. git.rs в gitcmd.rs: совпадают документация модуля и тела PINNED, command, read, parents, succeeds, succeeds_with_index. optional.rs в schema.rs: тело и документация limitation_status_class совпадают, must_use и const на месте. event_parse берёт Proof из crate::proof, тип тот же. (2) Разрыв по смыслу: свой граф модулей по всем путям crate::x, crate::{…} и super::x, включая тела функций и подмодули config, затем компоненты сильной связности. В dacc-journal пути от event_parse или event_kinds к event нет, в dacc-cli config, git и gitcmd не входят ни в один цикл, в dacc-work optional ничего не берёт из крейта, schema берёт из optional. Скрытый цикл fold и void в dacc-journal записан в l-cycles-use-edges и к работе не относится. rustqual 1.8.3 с флагами шага (--json --no-fail --config /dev/null) на 4f861e2 сходится с базой. (3) Публичный API: видимость прежняя (git.rs pub use command, read, succeeds и pub(crate) use parents, succeeds_with_index; event_kinds и gitcmd приватные; optional и schema приватные, корень реэкспортирует limitation_status_class из schema, путь нужен crates/dacc-scan/src/plan/limitation_status.rs:39). (4) База tools/baseline/cycles.txt: 0 добавлений и 6 удалений (config, git, event, event_parse, optional, schema). (5) Отклонения исполнителя: mod tests остался в event.rs:239, довод верен. (6) Дубли: find-dup-defs и cargo dupes на 820b41e и 4f861e2 дают те же числа по journal, work и cli; участник кластера parents переехал из git.rs в gitcmd.rs:100, нового дубля нет. (7) Правила: новых expect и allow нет, CHANGELOG не тронут верно. semver-checks дирижёра (semver-small.log): у dacc-journal и dacc-work 0 major; две minor-проверки must_use_added вызваны прежними работами 1.2, в диффе пять атрибутов must_use удалено и пять добавлено вместе с кодом. Не проверялось: гейт, clippy и nextest сам не запускал (беру GATE OK и 3225 passed исполнителя); #[path], пути через макросы и include! не искал; связи через макросы optional_fields! разбор не раскрывает. Правка P3 (397bd7f) тронула только комментарии документации в трёх файлах и сверена дирижёром."),
    work: crate::work::w_module_cycles_small,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("397bd7f459f4dcd70afcb7ee81c4f1826082768a")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-1. Документация SELF_COMMIT отсылала не к тому модулю: crates/dacc-journal/src/event_kinds.rs:42 говорил «в документации модуля», а правило значения self лежит в документации модуля event (crates/dacc-journal/src/event.rs:3-15)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 397bd7f: event_kinds.rs:42 называет документацию модуля event.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-2. ADR ссылается на файл, из которого закрепление ушло: doc/adr/adr-2026-080.rs:78 называет crates/dacc-cli/src/git.rs, а закреплённая настройка лежит в crates/dacc-cli/src/gitcmd.rs."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принята без правки по решению дирижёра: ADR в выпуске 1.1.0, тексты 1.1.0 не переписываются; git.rs остался и отдаёт command прежним путём. Устаревшее описание группы в tools/baseline/dupes.txt (git.rs:219-231, сейчас 101-113) тоже без правки: база защищена, шаг сверяет ключ.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-3. Опечатка в документации модуля crates/dacc-cli/src/git.rs:3: «не зависея» вместо «не завися»."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 397bd7f: git.rs:3 читается «не завися».") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-4 (замечание). Тесты закрепления лежат в crates/dacc-cli/src/git.rs:84-211, а проверяют PINNED из gitcmd; ключ базы дублей tools/baseline/dupes.txt привязан к файлу, при переносе шаг dupes отказал бы. В gitcmd.rs не было сказано, где лежат его тесты."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 397bd7f: документация модуля gitcmd.rs (строки 63-65) называет mod tests модуля git и причину, по которой тесты не переносят.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 22),
);
