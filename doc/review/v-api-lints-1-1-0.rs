use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-api-lints-1-1-0",
    title: NonEmptyStr::new("Восемь мест линтов стандарта: три изменения публичного API названы в Upgrade notes, журнал и флаг совместимы, образцы 1.1 поправлены до публикации по существу верно; разбор tools/release/check молча теряет строку метода с новым обобщённым параметром, а NonEmpty::is_empty держит allow, хотя есть механическая правка без allow и без ломки API"),
    angle: NonEmptyStr::new("Содержание — 90969de и 482dd73, запись названа 482dd73. Читано: git show обоих коммитов, постановка штаба (ответ о циклах и ломке API, п. 2), записи w-api-lints-1-1-0 и s-1-1-0-api-lints, ADR-2026-076, стандарт линтов. Проверено: rg старых имён Discharge и MutationProof вне истории — пусто; проект-пилот с dacc.toml закреплён на 0.6.0 и переименованных имён не использует. Лог target/release/check-1797177854989-2605491.log разобран функциями самого tools/release/check: все 45 предметов названы по существу (контекст каждого имени в Upgrade notes 1.1.0). Пробы: копии tools/release/check до и после 482dd73 в /tmp на подставленных случаях (заметка api-lints вырезана; добавлена строка method_requires_different_generic_type_params); крейт в /tmp под стандартом (pedantic deny, allow_attributes deny, avoid-breaking-exported-api = false) для is_empty и для expect без clippy.toml; вывод типа HashSet через collect. Шаблоны строк взяты из бинаря cargo-semver-checks 0.51.0. Тесты: tools/agent/test frozen, upgrade, fold_the_journal, written (dacc-cli) и proof (dacc-journal) — OK 2, 8, 2, 25, 3."),
    work: crate::work::w_api_lints_1_1_0,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("482dd7356691dded8a3fd589c776639d9d49efb8")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[средняя] 482dd73 сделал шаг semver проходимым без названия предмета (tools/release/check:106-110). Шаблон cargo-semver-checks 0.51.0 для метода `{{name}}::{{method}} ({{old}} -> {{new}} generic types)` (и `const generics`) не несёт слова вида; после отбрасывания скобок остаётся один токен, `len(parts) >= 2` ложно, и строка выпадает молча. До 482dd73 предметом было `types)`, его не находило ни одно имя — отказ. Проба: реальный лог плюс одна строка `Marker::spans (0 -> 1 generic types) in /x/src/marker.rs:12` под method_requires_different_generic_type_params при неизменных Upgrade notes: до правки — «3 of 46 failed checks not named … types) (method_requires…)», после — «45 failed checks vs 1.0.0, all named in Upgrade notes», то есть 46-я поломка исчезла и из счёта. Вырезанная заметка api-lints ловится и после правки (6 of 45 not named). Предложение: строку под «Failed in:», из которой не вышел предмет, считать нераспознанной и отказывать; при одном токене брать его; закрепить разбор тестом на образцах строк всех форм с вида и без него (function/method generic, `, previously in file`)."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[средняя] NonEmpty::is_empty держит `#[allow(clippy::unused_self, reason)]` (crates/dacc-core/src/nonempty.rs:37-43), а outcome работы обещает «nonempty is_empty — expect с постоянной причиной», outcome среза — «исправлены или помечены #[expect]», стандарт — «#[allow] не бывает» и allow_attributes = deny: при стандарте 1.2 это место снова нарушение. Довод автора о самом expect верен: проба без clippy.toml даёт «this lint expectation is unfulfilled» (unused_self подчиняется avoid-breaking-exported-api). Но место правится механически, без allow, без expect и без ломки API: `pub const fn is_empty(&self) -> bool { self.len() == 0 }` (len — const fn, len_zero внутри is_empty не срабатывает). Проба на крейте под стандартом: эта форма чиста, прежняя `{ false }` даёт «unused `self` argument». Предложение: так и поправить, сохранив документацию «всегда false» как следствие инварианта; если allow оставить — исправить outcome работы и завести запись на 1.2, а не только комментарий."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Совместимость журнала доказана тестами, флага — нет. Ключ держат crates/dacc-journal/src/event.rs:568 (литерал `mutation_proof = …` и обратное чтение) и crates/dacc-cli/tests/journal_written_keys.rs:129; журнал, записанный до правки, — examples/frozen-registry/journal.toml:27 (файл не менялся), его сворачивает crates/dacc-cli/tests/frozen_registry_tools.rs:300 (w-frozen-decision landed). Но ни один тест не передаёт `--mutation-proof`: rg по crates/dacc-cli/tests пуст, и подмена ветки crates/dacc-cli/src/work_land.rs:153 на Proof::AntiVacuum прошла бы. Пробел прежний, правка его не создала. Предложение: тест в work_land_proofs.rs — land с `--mutation-proof m` пишет `mutation_proof = \"m\"`."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Шаг semver сверяет предмет словом где угодно в Upgrade notes, а предметом берёт последний токен строки (tools/release/check:89-91, 106-110). Для части шаблонов 0.51.0 это не предмет: `X::m now takes N parameters instead of M, in …` даёт `M,`, `{{fn}} requires {{feature}}` — имя фичи. Сейчас все 45 предметов названы по существу (сверено по контексту каждого имени), но частые слова (Rule, Measure, scope, tests, optional) совпали бы и случайно. Прежнее, не от этой работы. Предложение: разбирать предмет по известным формам шаблонов или требовать имя вместе с владельцем (`Тип::Вариант`, `Тип.поле`) одной строкой."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Upgrade notes (doc/upgrade/u-1-1-0-api-lints.rs:11): «a call with a std HashSet compiles as before» неверно для вызова, где множество выводится на месте: `check_inline_links(t, f, &v.iter().copied().collect())` теперь E0283 type annotations needed (проба), раньше тип выводился из параметра. Предложение: дописать в how «a set built in the call (collect) needs its type: HashSet<&str>»."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 14),
);
