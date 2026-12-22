use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-gate-dup-defs",
    title: NonEmptyStr::new("Два круга по 023031f, 25e7210 (правка 921c60a) и 921c60a с патчем владельца (правка 0cbf133): адаптер find-dup-defs ключует члена ERROR-кластера собственным именем, код 1 — отчёт только у него, ввод такого адаптера — ручка, база сверена самим адаптером; находки закрыты"),
    angle: NonEmptyStr::new("Круг 1 по 023031f и 25e7210 (родитель c015f46) и патчу владельца: НЕ ГОДНО, две P2, пять P3 (review-dup-defs). Проверено: вердикт шага — код 1 принят только для адаптера find-dup-defs с базой, иной код и строка stderr — отказ; разбор отчёта отказывает на не-JSON, хвосте, отсутствии groups или summary.total, расхождении счётчика, пустом отчёте, неизвестном уровне, члене без file или line; ручки команды, яруса, тайм-аута, версии, базы и смены адаптера; база патча — вывод адаптера. Обход вердикта не найден. Круг 2 по 921c60a и owner.patch (dacc.toml и tools/baseline/dup-defs.txt): ГОДНО С ЗАМЕЧАНИЯМИ, четыре P3 (review-dup-defs-r2). Проверено: имя члена читается на всех 223 ERROR-местах дерева (FUNCTION 174, CONSTANT 33, CLASS 9, METHOD 7) и на 31 форме определения; вставка одноимённого члена выше прежнего даёт новый ключ `|#2` и отказ; переходы настройки шага — ручки, снятие базы у шага с адаптером — отказ настройки; база пересчитана независимо (find-dup-defs 0.19.7 и порт правила адаптера): 223 строки совпали побайтно. Дирижёр сверил сам: 921c60a — правка круга 1 и две строки ассерта; восемнадцать мутаций круга 1 (свои, ревьюера, новые) настоящие и убиты на тестовой машине; база проверена адаптером в `gate --full` на тестовой машине с проверочной строкой `gate_command = \"true\"` (заменяет шаги cargo, среди них deny без базы уязвимостей на машине; в дерево не попала): шаг dup_defs прошёл без «not in» и «gone», минус одна строка базы — отказ; после 0cbf133 тот же прогон прошёл по новому коду; пять мутаций круга 2 убиты. Принято без правки: близкий дубль TestTree::write и Fixture::file тестов dacc-rules (cargo dupes near 127→128) — помощники тестов двух крейтов, общий код потребовал бы нового dev-крейта."),
    work: crate::work::w_gate_dup_defs,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("3a011e74b0d92f3d43582b68b4f97e04e6c2338b")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1 P2-1. Ключ строки базы `вид|имя кластера|файл`: у кластеров проходов cross-name и type-3 имя склеено из имён членов и зависит от состава (19 из 78 ERROR-кластеров, 43 строки базы из 226) — удаление или переименование одного дубля меняет ключи прочих членов и роняет шаг."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 921c60a: ключ `вид|имя члена|файл` (`|#N` при одном имени в файле), имя читается из дерева по строке определения `file:line`, не прочиталось — отказ шага с местом; имя кластера — в описании; тест смены состава кластера; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1 P2-2. find-dup-defs 0.19.7 молча пропускает каталоги `build`, `dist`, `target`, `node_modules` как компонент пути; граница l-dup-defs-blind и README их не называли, а такой файл собирается, и шаги сборки его не ловят."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 921c60a: каталоги названы в violated и границе l-dup-defs-blind, в README dacc-cli и в шапке модуля адаптера; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-1. Команды шагов в патче владельца брали каталоги членов без examples/frozen-facade и examples/frozen-registry (члены doc/workspace.tsv)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта патчем владельца: оба каталога в командах dup_defs и dup_defs_report, комментарий называет четыре члена examples; база пересобрана под них; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-2. Ввод адаптера, который принимает ненулевой код выхода как отчёт, у существующего шага без адаптера проходил свободно и снимал строгость прежнего шага."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 921c60a: ручка «extra step `a` adapter set (…)» для адаптера с непустым Adapter::report_codes (loosening/extra_steps.rs), тест setting_the_adapter_on_a_plain_step_is_a_loosening; мутация снятия ветки убита; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-3. Пробелы тестов отказов: член без `line`, проверка формы членов кластеров WARNING и INFO, отчёт без kind, name, severity или members; три мутации ревьюера ожидались выжившими."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 921c60a: тесты отказов; одиннадцать мутаций ревьюера убиты на тестовой машине, выжившая `.insert` вместо `.or_insert` закрыта ассертом описания в том же коммите; сверено дирижёром и кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-4. Новый близкий дубль строителей отчёта в тестах (cargo dupes near)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято без правки решением дирижёра: строители собирают отчёты разных форматов (cargo-dupes и find-dup-defs), общий строитель смешал бы их.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-5. Ночной отчёт dup_defs_report с `--error-thickness 1000` показывает ERROR уровнем WARNING, и комментарий патча этого не называл."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта патчем владельца: комментарий называет, что уровень ERROR в ночном отчёте не виден и находки шага — в журнале шага dup_defs; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N1. Чтение имени члена почти не покрыто тестами: выжили четыре мутации — вид выпал из ключа, слова после `const` сужены до `fn`, убраны `default`, `trait`, `union`, `mod`, поиск слова без проверки конца."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 0cbf133: формы const unsafe fn, const extern \"C\" fn, default fn, trait, union, `const fn_x`, `r#type` и отказы в the_name_is_read_after_visibility_and_modifiers, юнит двух видов одного имени и файла; мутации m1–m5 убиты на тестовой машине; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N2. member_name читал `fn r#type` как `r` (обмен сырых членов файла невидим); однострочная обёртка читается по имени обёртки; атрибут на строке определения и `pub` отдельной строкой — отказ, а README обещал чтение после видимости и модификаторов."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 0cbf133: сырой идентификатор читается целиком (`r#type`); прочие формы не менялись (rustfmt их разносит) и названы в README: строка определения держит видимость, модификаторы, слово и имя вместе, иначе отказ с местом, у однострочной обёртки — имя обёртки; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N3. Ключ — голое имя члена без пути `impl` или модуля: обмен копий между двумя `impl` одного файла с тем же видом и именем метода в одном коммите шаг не видит."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято решением дирижёра: путь `impl` потребовал бы второго разбора Rust; граница названа в README dacc-cli и в violated l-dup-defs-blind (0cbf133); сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N4. Шапка модуля адаптера говорила «Строки отсортированы по ключу», а строки идут по кортежу вида, имени и файла; на вердикт не влияет — сверка множествами."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 0cbf133: шапка называет порядок кортежа и сверку множествами ключей; сверено дирижёром.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 22),
);
