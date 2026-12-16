use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-lints-fix-cli",
    title: NonEmptyStr::new("Круг 1 (две части: модули высокого риска и остальное) и круг 2 по d952d8b..4f5ac65: долг линтов dacc-cli снят правкой кода, вывод и коды выхода двух бинарей (d952d8b и 1a526c0) совпали побайтно (232 прогона части R, 136 команд части H); P1 и P2 нет, находки P3 закрыты 4f5ac65 и этой записью"),
    angle: NonEmptyStr::new("Ревью коммитов ae892a0, 125ab9f, 45c7a49, 1a526c0 и 4f5ac65 от родителя d952d8b по правилам брифа исполнителя: исправление — правка кода, без переноса корневого expect в местный, без обхода тем же эффектом, без изменения видимого поведения. Опыт двух бинарей: собраны d952d8b и 1a526c0, каждая команда прогнана с обоими и сверена по выводу и коду выхода — часть R на 116 командных строках без формата и с `--format json` (232 прогона, 232 совпали), часть H на 136 командах; расхождений нет. Сверено чтением: выносы work_done.rs (regenerate под замком журнала, отпускаемым до калитки; check_landing; candidate_for в work_done/candidate.rs), work_next.rs:31 admit под замком журнала, land_rights.rs verify(&Rights) и landings.rs right с Option<&str>, gate/sequence.rs full_tier с прежним порядком шагов, разбор флагов work_new.rs и work_new_flags.rs (флаги не пересекаются, порядок веток равнозначен прежнему match); оракул Relation с assert до judge (tests/grant_landed_oracle.rs:318-336) строже прежнего; Executor (gate/journal_executor.rs:136) биективно заменяет Option<Option<_>> и разбирает все варианты; Hint::Always (hint.rs:16, :56) — не обход, тест полноты охватывает новый вариант. Оставленный долг оправдан: integer_division (19 мест, намеренное деление с округлением), map_err_ignore (25 мест, см. находку 2), struct_excessive_bools (2 места: gate/args.rs и gate.rs — флаги ярусов не взаимоисключающие, перевод на enum — перестройка), mod_module_files (1). LINT-DEBT в dacc-cli: 506 → 383 строки. Круг 2 по 4f5ac65: APPROVED, `cargo dacc rules` — RULES OK, новых атрибутов expect и allow нет."),
    work: crate::work::w_lints_fix_cli,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("4f5ac65097780dd88475447aa5066931ad1c9d2c")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P3] Path::extension расходится со старым `ends_with` на одном входе: файл с именем ровно из расширения (`.toml`, `.rs`, `.md`). Места в crates/dacc-cli/src: gate/journal.rs:144, gate/journal_history.rs:306, hooks/tier.rs:231, loosening/grants.rs:343, loosening.rs:334, loosening/lint_debt.rs:45, work_upgrade.rs:121, inquiry.rs:90, metrics/history.rs:56. Ни один коммит этот вход не называл."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято без правки кода решением дирижёра. Калитка и защита прав теперь отбирают файлы так же, как читатели (crates/dacc-journal/src/lib.rs:140, crates/dacc-scan/src/slug_scan.rs:76): для свёртки и реестра такой файл не событие и не запись. inquiry.rs стал только строже. Вход через loosening/lint_debt.rs:45 требует умысла — модуля через `#[path]`, и тот же путь с любым другим расширением был открыт и до работы. Сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Причина долга map_err_ignore в 125ab9f («текст намеренно без причины») верна не везде. Намеренно причину отбрасывают crates/dacc-cli/src/gate/remote.rs:281, :285, :287 (unavailable() нарочно молчит о машине) и workspace.rs:184. В commit.rs:349, work_done.rs:131, gate.rs:417 и :443, work_context.rs:74, access/place.rs:26 теряется io::Error: пользователь не узнаёт EACCES или ENOSPC."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Причина названа точно этой записью: у Refusal и Fail нет поля source, куда положить io::Error без смены текста, а тексты в этой работе менять нельзя. Долг оставлен с этой причиной, видимое поведение прежнее. Сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Замена unwrap на expect в тестах crates/dacc-cli/tests/ci_policy.rs, trial_version.rs и init_support/mod.rs увеличила число мест expect_used: 3, 4 и 17 против 2, 1 и 15 в reason атрибутов (ci_policy.rs:7, trial_version.rs:15, init_support/mod.rs:9)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято: атрибуты expect_used были до работы, новых нет (круг 2: ни одного нового `#[expect` или `#[allow` в 1a526c0..4f5ac65). N в reason по стандарту — число мест на дату введения, храповик считает атрибуты. Рост назван здесь.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] patch_table (crates/dacc-cli/tests/init_support/mod.rs) после ae892a0 не экранировал путь в строке TOML: обратная косая черта и кавычка в пути ломали бы базовую строку."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4f5ac65: toml_basic (tests/init_support/mod.rs:97) экранирует `\\` и `\"` в верном порядке, двойного экранирования нет. Сверено кругом 2.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 17),
);
