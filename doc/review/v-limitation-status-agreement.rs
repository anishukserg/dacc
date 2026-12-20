use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-limitation-status-agreement",
    title: NonEmptyStr::new("Два круга по работе w-limitation-status-agreement (коммит 4dccc9e): круг 1 — CHANGES REQUESTED (P2-1, P3-1…P3-5), круг 2 — APPROVED с P3 (все шесть закрыты, новые N-1 и N-2 закрыты коммитом); 12 проб обхода защиты, call_scan равнозначен на 3 000 052 входах, 2414 команд двух бинарей совпали побайтно, опыты на вакуумность для P2-1 и N-1"),
    angle: NonEmptyStr::new("Круг 1 (поверх ce856f4, незакоммиченное дерево), пункты 1–8: защита без дыр — 12 проб обхода в frozen-registry (тень типа, `use … as`, `#[cfg]`, приманка на глубине 1, `use shadow::*`), отказ со slug; утверждение верно в обеих формах (79 утверждений на 79 файлов doc/limitation); один разбор в dacc-scan, копий в dacc-cli нет (record.rs:10-12, limitation.rs:55-61); команды прежние байт в байт (33 команды на HEAD, 19 на временном реестре); limitation_status_class (crates/dacc-work/src/optional.rs:189-195); тесты, в том числе красный на родителе a_shadow_type_is_refused_with_the_slug; upgrade u-1-2-0-limitation-agreement; размеры, линты, `cargo dacc rules`. Круг 2, пункты 1–5: закрытие находок круга 1; call_scan ведёт себя как прежде — старая и новая цепочка литералов сверены на 52 краевых случаях и 3 000 000 случайных строк (3 000 052 входа, расхождений нет); 2414 команд двух бинарей совпали побайтно (stdout, stderr, код выхода), на отдельном чекауте с сырой строкой и символьным литералом расходятся только статусы, как и должно быть; дубли, исключения, размеры; логи исполнителя через `cargo dacc digest`. Опыты на вакуумность: подмена `let … else { continue }` на `unwrap_or(StatusForm::Live)` в plan/limitation_status.rs:23-28 (P2-1) и отключение ветви сырой строки в record_text.rs:75 (N-1). Закрытие N-1 и N-2 сверено по `git show 4dccc9e`."),
    work: crate::work::w_limitation_status_agreement,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("69eff244ba75654731825af2eb97382f3aa4e3f1")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] Тест an_unreadable_value_is_not_asserted вакуумен (crates/dacc-scan/tests/limitation_status_agreement_build.rs:80-94, crates/dacc-scan/tests/support/limitation_registry.rs:136-140): помощник HIDDEN задавал Live, и ошибочное утверждение нечитаемой записи как Live не роняло сборку. Ветвь «нет файла — утверждения нет» (crates/dacc-scan/src/plan/limitation_status.rs:21) не проверялась ничем."),
            state: FindingState::Resolved { note: NonEmptyStr::new("HIDDEN стал принятым (support/limitation_registry.rs:134-139), записи работы у него нет; добавлены юнит-тесты plan/limitation_status.rs:59-90 (a_record_without_a_file_gets_no_assertion, an_unreadable_record_is_skipped_and_a_readable_one_is_named). Круг 2: опыт на вакуумность повторён — `let … else { continue }` заменено на `unwrap_or(StatusForm::Live)`, упали три теста (в одном сборка дала E0080 l-hidden has the status class Live); без мутации все пять тестов зелёные.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Честная запись с сырой строкой (нечётное число кавычек внутри) не собиралась, а сообщение винило тип-тень: лексер record_text не знал сырых строк и символьных литералов (crates/dacc-scan/src/record_text.rs:26-38, :87-89, :141-145; сообщение — plan/limitation_status.rs:37; how — doc/upgrade/u-1-2-0-limitation-agreement.rs:11). Статус читался как Live."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Лексика перенесена из call_scan в record_text.rs:25-82 (is_raw_start, skip_string, skip_char, skip_literal); её зовут value_end, record_fields, strip_comments, а также call_scan.rs:38 и record.rs:102. Копий в call_scan нет, пара find-dup-defs skip_string исчезла. Круг 2: на чекауте с сырой строкой в title статус читается верно. Оговорка N-1 закрыта отдельной находкой ниже.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Новый `pub fn without_status_class` (crates/dacc-scan/tests/support/registry_build.rs:197) лёг под чужое корневое `#![expect(unreachable_pub, ...)]` (registry_build.rs:17, долг на 7 мест): храповик считает строки, и долг вырос молча."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Функция стала `pub(crate) fn` (support/registry_build.rs:191). Сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Дубль тестового помощника между крейтами: crates/dacc-scan/src/limitation_form_tests.rs:6-11 и crates/dacc-cli/src/access/limitation.rs:157-162 (find-dup-defs: record/tests::record, normalized-exact)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Помощник record и тест слов удалены из access/limitation.rs; тесты берут константу HEAD (:160) и the_reading_names_the_status_and_its_payload (:164). Круг 2: группы record/tests::record в find-dup-defs больше нет.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Документация называла закрытую границу открытой: crates/dacc-cli/src/access/facts.rs:26-28 («читается по тексту неверно, граница названа ограничением l-status-read-from-text») и DACC.md:202 («to be closed by … the planned work w-limitation-status-agreement»)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("access/facts.rs:22-27 и DACC.md:202 описывают утверждение и закрытую границу. Сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] При переносе тестов потеряна проверка field_string(section, \"status\") == Some(\"Принято\"): в HEAD она стояла в crates/dacc-cli/src/record.rs:368, field_string осталась в dacc-cli, а её тест ушёл с соседями в record_text_tests.rs."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Возвращена тестом a_string_field_of_the_optional_section_is_read (record.rs:200-207), в нём field_string(section, \"status\") == Some(\"Принято\"). Тест прошёл в nextest исполнителя (круг 2).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Сырая строка в сборочном тесте не держала лексику, случай вакуумен (N-1): AcceptedRawReason ставила сырую строку в причину status, последнее поле записи (crates/dacc-scan/tests/support/limitation_registry.rs:131-133, комментарий в limitation_status_agreement_build.rs:77-82). Опыт круга 2: `'r' if is_raw_start` заменено на `'R' if is_raw_start` в record_text.rs:75 — все три сборочных теста оставались зелёными (юнит-тесты лексики мутацию ловили)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта коммитом 4dccc9e: вариант AcceptedRawTitle в crates/dacc-scan/tests/support/limitation_registry.rs (:54, :132-133) ставит сырую строку с нечётным числом кавычек в title, статус остаётся обычным Accepted. Теперь отключённая лексика читает статус как Live, и сборка падает. Сверено по `git show 4dccc9e`.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] `skip_string` открыта без нужды, её doc неверен (N-2): crates/dacc-scan/src/record_text.rs:37-41 — `pub fn`, doc называет её общей с call_scan; снаружи модуля её никто не зовёт, call_scan берёт skip_literal."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта коммитом 4dccc9e: `fn skip_string` в record_text.rs:40 приватна, ссылка на call_scan из doc убрана; поверхность dacc-scan меньше на одну функцию. Сверено по `git show 4dccc9e`.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Наблюдение круга 2, не находка: string_literal (crates/dacc-scan/src/record_text.rs, логика с HEAD не менялась) не знает сырых строк, и заголовок вида r#-строки с кавычкой внутри показывается обрезанным."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Не регрессия: показ одинаков до и после работы, разбор статуса читает запись верно; починка показа — вне исхода работы.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Соображение круга 1 о посадке: после landed у w-limitation-status-agreement ограничение l-status-read-from-text остаётся Live, а храповик LiveYetAWorkLanded не соберёт реестр, пока запись не станет Resolved."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Полная калитка `work done` идёт по дереву до записи события landed (crates/dacc-cli/src/work_done.rs:218-246), поэтому посадка проходит; ограничение снимается отдельным коммитом сразу после посадки, и этот коммит согласован (Resolved посаженной работой).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Привязка ревью к 4dccc9e устарела: посадка отказана хуком (LiveYetAWorkLanded), дефект 1.1.0 — работа Divergence не приземлялась под храповиком; его закрыла работа w-divergence-landing (6884c08..2cf6a6a, своё ревью v-divergence-landing), исход этой работы обещал невозможное снятие отдельным коммитом после посадки."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Перепривязано дирижёром к 69eff24 узкой сверкой дельты 4dccc9e..69eff24: в файлах этой работы изменены только советы отказов храповика (crates/dacc-scan/src/plan.rs:460-461), абзац DACC.md:202 и порождённые CHANGELOG.md и crates/dacc-cli/upgrade-steps.txt — это правки w-divergence-landing под её ревью; сверка класса статуса, разбор записи и лексика литералов не тронуты. Исход исправлен 69eff24: снятие — в коммите посадки, cargo dacc work done -- запись ограничения.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 20),
);
