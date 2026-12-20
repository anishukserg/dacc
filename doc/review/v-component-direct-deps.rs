use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-component-direct-deps",
    title: NonEmptyStr::new("Два круга по 4d259d0 и cc4d799 и находка дирижёра: проверка сторонних прямых зависимостей верна, обещание 1.1 сохранено, все восемь находок закрыты"),
    angle: NonEmptyStr::new("Круг 1 по 4d259d0 (родитель 7c2d18b): CHANGES REQUESTED. Совместимость: `git diff 7c2d18b 4d259d0 -- examples crates/dacc-cli/tests/frozen_registry.rs` пуст, снимок из шести полей без каталога читается (workspace.rs:569-573), compat-тесты 21/21. Проверка полноты: нет записи, лишняя, две на пакет, нет `package:`, устаревший снимок. Снимок: порядок детерминирован, классы registry, git, path, незнакомый класс — отказ эмита. Вид записи: ScanError::ThirdParty вместо Coverage (error.rs:14), level/checks.rs, gate/rules.rs:168, access/locate.rs:152, loosening/reference.rs:143 менять не нужно. Рефакторинг scan_checked и scan_optional: поведение компонентов и intake прежнее (plan.rs:217-236). Пол атак compile_fail 141 → 142: одна атака declare_ref! на ThirdPartyRef (dacc-core/src/refs.rs:35), ужесточение. Тексты: how 705 байт, CHANGELOG только в 1.2.0. Дубли: cargo dupes на обоих коммитах, повторённой логики нет. Четыре мутации (third_party.rs:53, :94, :56 и ветка `[_]`) красные. Находки круга 1: P2-1, P3-1…P3-6. Круг 2 по cc4d799 (родитель 4d259d0), APPROVED: сверены находки круга 1 и дифф. Опыт со снимком 1.1 из шести полей без каталога: сборка dacc-doc проходит, `emit workspace --check` и `rules` отвечают workspace-stale, status называет файл устаревшим. Три мутации: условие third_party.rs:54 «всегда включена» и «всегда выключена», `SourceClass::from_name` без `path` (роняет workspace_snapshot.rs:286). Замечание круга 2, не находка: doc-комментарий сквозного теста workspace_snapshot.rs:224-228 обещает «классы те же», равенство держат юнит-тест the_source_class_name_and_its_parse_are_inverse и одно перечисление. Находок: круг 1 — 7, круг 2 — 0, плюс находка дирижёра до коммита 4d259d0; итого 8, все закрыты."),
    work: crate::work::w_component_direct_deps,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("cc4d799dbd1e650e281bf896a2a34d7c970d4540")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P1] Находка дирижёра по промежуточному дереву исполнителя до коммита 4d259d0: исполнитель подправил замороженные образцы examples/frozen-registry и examples/frozen-facade (записи third_party, поле ext= в workspace.tsv) и пересчитал FROZEN_HASH и FACADE_HASH в crates/dacc-cli/tests/frozen_registry.rs, чтобы прошёл tool_tree_compat_e2e. Это нарушает опубликованное обещание 1.1.0 (GUARANTEES.md:227). Причина — бриф дирижёра: старый снимок давал StaleSnapshot."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта до коммита решением дирижёра (п. 8 «Компоненты»): проверка включается по запросу проекта, снимок из шести полей читается, образцы и хэши возвращены. В 4d259d0 и cc4d799 examples/ и frozen_registry.rs не менялись (`git diff 7c2d18b cc4d799 -- examples crates/dacc-cli/tests/frozen_registry.rs` пуст). Проверено: compat-тесты на 4d259d0 — 21 passed без правки образцов, полный nextest 2409; на cc4d799 nextest 2412 (target/dacc-run/nextest-1797751044210-2304579.log) и compat 21 (nextest-1797751445121-2964651.log), оба сняты за минуту до коммита. Сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] upgrade u-1-2-0-third-party-deps говорит «nothing to do» (doc/upgrade/u-1-2-0-third-party-deps.rs:11, :13 `UpgradeAction::None`), а генератор всегда пишет седьмое поле и новый заголовок (crates/dacc-cli/src/workspace.rs:114-118), шаг калитки сверяет снимок по тексту (gate/freshness.rs:67). После подъёма закрепления до 1.2.0 у любого проекта с doc/workspace.tsv калитка, `rules` и `status` называют снимок устаревшим, пока не выполнен `emit workspace`. Против определения Required (crates/dacc-work/src/optional.rs:128-131), прецедент u-1-1-0-snapshot-dep-kinds. Опыт круга 1: `emit workspace --check` → workspace-stale, rc=1."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта cc4d799: doc/upgrade/u-1-2-0-third-party-deps.rs:13 — `UpgradeAction::Required`, how 868 байт (≤ 900); upgrade-steps.txt:1200-1213 и CHANGELOG.md:322-354 совпадают с записью, `emit all --check` fresh. Опыт круга 2 на cc4d799 со снимком 1.1: `cargo build -p dacc-doc` rc=0, `emit workspace --check`, `rules` — workspace-stale, `status` — stale с лечением `emit workspace`; перепорождение при commit — regen.rs:169, :194-202. Все четыре утверждения how подтверждены.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Текст StaleSnapshot называет записи, а судит каталог: crates/dacc-scan/src/third_party.rs:60 «the registry has third_party records», условие на :53 — каталог. Пустой каталог и снимок из шести полей давали этот текст без записей."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта cc4d799: crates/dacc-scan/src/third_party.rs:54 — условие `records.is_empty()`, текст (:59) стал правдой. Тест a_snapshot_without_the_ext_field_is_stale_when_a_record_exists проверяет текст (tests/component_completeness.rs:324-325). Мутации условия «всегда включена» и «всегда выключена» красные (круг 2).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Каталог есть, а снимка нет: проверки молча нет (crates/dacc-scan/src/plan/optional.rs:277, subject upgrade «only on when the directory doc/third_party/ exists»). Пустой каталог git не хранит, поэтому после удаления последней записи проверка есть в локальном дереве, но нет в клоне и в gate-tree."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта cc4d799: проверку включают записи, а не каталог, поэтому дерево и клон судятся одинаково. Тест without_a_third_party_record_there_is_no_check (tests/component_completeness.rs:232) покрывает случаи без каталога и с пустым каталогом. Граница «нет снимка — нет сверки» названа в subject upgrade и в doc-комментарии модуля (third_party.rs:10-14). Сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Subject не по соглашению 1.2.0: doc/upgrade/u-1-2-0-third-party-deps.rs:8 начинается с «a project can require…», 8 из 9 других записей 1.2.0 начинаются с «from 1.2.0»."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта cc4d799: doc/upgrade/u-1-2-0-third-party-deps.rs:8 начинается с «from 1.2.0». Сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] У `third_party!` нет необязательной секции: crates/dacc-work/src/third_party.rs:13-25. У `Component` есть `optional: ComponentOptional` и секция после `;` (component.rs:33-52). После выпуска 1.2.0 любое новое поле, например колонки стандарта, сломает каждую запись формы 1.2."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Перенесена в работу w-component-columns того же среза s-1-2-0-components (решение дирижёра п. 9 «Компоненты»): columns добавляет записи поля и вводит секцию до закрытия среза и выпуска 1.2.0. Круг 2 её не судил.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Словарь класса источника определён в двух крейтах без сквозной сверки: crates/dacc-cli/src/workspace_deps.rs:50-80 пишет `registry`, `git`, `path`, crates/dacc-scan/src/workspace_ext.rs:7-23 читает. Строки `git` и `path` из настоящего вывода `emit workspace` (kinds_repo в tests/workspace_snapshot.rs) сканом не читались ни в одном тесте."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта cc4d799: перечисление `SourceClass` одно, `pub` и `#[non_exhaustive]` (crates/dacc-scan/src/workspace_ext.rs:9-41, экспорт lib.rs:83); в cli осталась `fn source_class(&Value)` (crates/dacc-cli/src/workspace_deps.rs:52-69). Сквозной тест the_scan_reads_the_source_classes_the_emitter_wrote (crates/dacc-cli/tests/workspace_snapshot.rs:230) не пустой: мутация `from_name` без `path` роняет его на :286. Semver: изменение минорное для dacc, dacc-scan и dacc-work.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Пробелы тестов: нет переименованной зависимости (`x = { package = \"serde\" }`) в kinds_repo и повтора в `[target.'cfg(..)'.dependencies]`; фасадной формы `dacc::third_party!` (её предлагает how) нет ни в одном сборочном тесте. Замечание про rerun_tests.rs было без требования правки."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта cc4d799: a_renamed_dependency_is_recorded_under_its_package_name (crates/dacc-cli/src/workspace.rs:432) — `rename: \"alias\"` и повтор `serde` дают одну запись `serde:normal:registry`; facade_form_of_a_third_party_record_builds (crates/dacc/tests/facade.rs:210) собирает `dacc::third_party!` в форме из how, `ThirdPartyRef` добавлен в проверку ссылок (:110). Сверено кругом 2.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 20),
);
