use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-cfg-test-stmt",
    title: NonEmptyStr::new("Ревью границы #[cfg(test)] на выражении-операторе"),
    angle: NonEmptyStr::new(
        "Держит ли scan_unit границу тестового элемента на всех формах оператора, может ли эвристика знаков-продолжений съесть производственный код, чем оправдан каждый знак набора, один ли потребитель меняется у макроса и у калитки, и красны ли новые тесты на родителе по сути дефекта. Второй проход — по дельте edf1e86..db6e59a: закрыла ли стража на втором `.` range-дыру, сохранился ли постфикс, не появились ли новые перерезы и точно ли названа граница пустого `;`. Третий проход — по дельте db6e59a..fc48c27: замена комментария в scan_unit дословно по предписанию, сверка текста комментария с поведением is_test на воспроизведении `fn f() { #[cfg(test)] if t() { } ; prod(); }`. Четвёртый проход — перебазирование: контентные коммиты w-cfg-test-stmt сняты с master для приземления работы одним коммитом по ритуалу, записи журнала, реестра и ревью воспроизведены (страховочная ветка backup/pre-rebase-20261028); дельта fc48c27..52b3d24c — три файла гранта a-qwen и воспроизведённая запись ревью прохода-3; scan.rs и scan_tests.rs байт-идентичны fc48c27."
    ),
    work: crate::work::w_cfg_test_stmt,
    reviewer: Reviewer::Profile(crate::admission::a_claude_sonnet),
    reviewed: Reviewed::Commit(CommitSha::new("52b3d24c777ae3793f24cc2e3a53539c5cfd5aec")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Обещанный исход достигнут: #[cfg(test)] на выражении-операторе без `;` (if, if/else, else-if цепочка, match, unsafe-блок, let-else, async-блок, const-блок, блок с меткой, замыкание, return, вызов макроса) покрывает ровно этот оператор, а следующий оператор остаётся производственным — и в счёте строк, и в пометке токенов."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("157 lib-тестов dacc-rules на снимке db6e59a зелёные; пробы ревизора на 12 формах из задания дают ожидаемый счёт, в том числе с комментарием и raw-строкой между блоком и следующим токеном и с вложенным #[cfg(test)]. Случай 10 теста adversarial_review_cases подтверждает пометку токенов: t внутри if тестовый, p следующего оператора — нет."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Знаки, с которых оператор может начинаться (`*`, `-`, `&`, `|`, `<`, `(`, `[`, `!`), блок заканчивают: следующий оператор остаётся производственным."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Проба на шестнадцати производственных операторах после `#[cfg(test)] if a { t(); }` — `prod();`, `-prod();`, `*prod = 1;`, `&prod;`, `!prod;`, `(prod)();`, `[prod];`, `<prod as U>::f();`, `prod! {}`, `prod::m! {}`, `let prod = 1;`, `return prod();`, `unsafe { prod(); }`, `async { prod(); };`, `let c = |x| { prod(); };`, `'a: { prod(); }`: ни в одном is_test у `prod` не истинно. Перерезов на снимке ноль."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Набор знаков-продолжений оправдан целиком: каждый знак нужен реальной конструкции, и после правки ни один из них не может начинать оператор — `.` остался в наборе условно, только как постфикс."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Пробы подтверждают: `>` — const-генерик `let x: Foo<{ 1 }> = y();`, `in` — `for S { a } in v { … }`, `+ / % ^` — бинарный оператор после блочного выражения, `=` — `let S { a } = t();` и `=>` ветки match, `?` — `unsafe { f() }?;`, `else` и `as` — цепочка if/else и `{ 1 } as u8`, `.` — `.to_string()` на match, `.b` на структурном литерале и `.await` на async-блоке. Второй `.` единицу обрывает, потому что `..` и `..=` начинают оператор-диапазон; цена — недорез на `{ … }..{ … }`, он назван в находке про недорезы."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Дыра в запрещённом направлении закрыта: оператор, начинающийся с `..`, `..=` или `..`, больше не съедается как тестовый — `.` продолжает единицу только как постфикс, а второй `.` её обрывает."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Правка в continues_after_block на снимке db6e59a: ветка `if self.punct(at, '.') { return !self.punct(at + 1, '.'); }`, а `.` убран из набора знаков; `..=` лексер отдаёт как `.`, `.`, `=`, поэтому стража ловит и его. Подтверждено тремя способами. Красный до: тест a_range_statement_after_a_test_block_stays_production на edf1e86 падает с left: Ok(3) против right: Ok(4), на 7fa248a проходит. Пробы ревизора: восемь форм — `..x;`, `..=x;` и `..;` после if, match, loop, unsafe, голого блока и let-else — дают 4 производственные строки из 6 вместо прежних 3. Постфикс сохранён: `.to_string()` на match, `.b` на структурном литерале, `?` на unsafe, `.m()` на if/else и `.await` на async-блоке дают 3 из 5, как и до правки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Недорезы перечислены и направлены в допустимую сторону: guard-ветка `S { a } if p => { … }` и or-pattern `S { a } | S { b } => { … }` (единица кончается на блоке паттерна, потому что `if` и `|` — знаки начала следующего оператора), бинарные `-`, `(` и `[` сразу после блочного выражения, операнд диапазона `{ … }..{ … }` и постфикс на голом блоке `{ … }.m();`."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Измерено пробами на снимке db6e59a: guard-ветка и or-pattern дают 8 производственных строк из 9 при идеале 5; бинарные `-`, `(` и `[` после блока — 4 вместо 3; `{ t(); 1 }..{ 5 };` — 4 вместо 3, это цена стражи на втором `.` и она зафиксирована тестом a_block_range_operand_is_an_accepted_undercut; `{ t(); }.m();` — 4 вместо 3, но одинаково на edf1e86 и на db6e59a, значит существовало до работы: ветка `i == start` возвращает конец блока, не спрашивая знаков-продолжений. Ни один случай не съедает производственное, поэтому принцип модуля не нарушен; цена недореза — FileLines пересчитывает, а production_only может сработать на тестовом коде."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Потребитель у исправления один: поведение меняется одинаково у FileLines, у production_only шаблонных мер, у макроса check_crate!() и у шага rules калитки, и второй вход исправление не обходит."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("check.rs разбирает каждый файл ровно один раз (parse_file, разбор безусловен при любом наборе правил), и один Parsed несёт и analysis для FileLines (shape.rs:27), и пометку токенов is_test для ForbiddenPattern (pattern.rs:127, его пользуют forbidden.rs:61 и marker.rs:115) вместе с whole_file_test (judge.rs:46). Оба входа зовут один dacc_rules::check_member: макрос — из dacc-rules-macro/src/lib.rs:166, калитка — из dacc-cli/src/gate/rules.rs:318."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Новые тесты красны на родителе по сути дефекта, а не из-за сборки."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Свежий worktree на 9f90854 с scan_tests.rs из снимка 73c6d4e: крейт собрался, 148 тестов прошли, 6 упали — cfg_test_on_if_statement_covers_only_the_if, cfg_test_on_if_else_covers_branches_and_not_the_next_statement, cfg_test_on_match_statement_covers_only_the_match, cfg_test_on_unsafe_block_statement_covers_only_the_block, adversarial_review_cases (на else-if цепочке) и cfg_test_unit_continues_through_pattern_and_literal_blocks. Каждое падение — утверждение left: Ok(2) против right: Ok(3), то есть родитель вычитал из production лишний хвост. Шестой новый тест, cfg_test_on_bare_block_statement_covers_only_the_block, зелёный и на родителе: голая блочная форма шла по ветке `i == start` и до работы. Второй проход: на edf1e86 с тестами правки падают a_range_statement_after_a_test_block_stays_production и a_block_range_operand_is_an_accepted_undercut, оба left: Ok(3) против right: Ok(4), а a_postfix_after_a_test_block_still_belongs_to_it зелёный и там — это страховка от регрессии, а не доказательство, поэтому для --red-before его брать нельзя."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Дерево DACC на снимке держится: правила не нарушены, известный долг не появился."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("git diff 7fa248a db6e59a пуст, поэтому дерево HEAD и есть дерево снимка. cargo test -p dacc-rules: 157 lib-тестов и все интеграционные — ноль падений; cargo test --workspace — 190 зелёных результатов, провалов нет. scan.rs занял 470 строк при пределе 500, scan_tests.rs — 325 при test_limit 500, запас есть. cargo run -q -p dacc-cli -- status под DACC_EXECUTOR=a-claude-sonnet: rules: ok (14 members checked), known debt 0 of 3, stale: none, STATUS OK; снимок db6e59a71b6a значится ожидающим ревью."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Второй член класса в запрещённом направлении — пустой оператор `;` на отдельной строке после тестового блока — не чинится, а назван границей в комментарии к ветке разделителя в scan_unit."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Воспроизведение: `fn f() { #[cfg(test)] if a { t(); } ; p(); }` — production_lines даёт 3 вместо 4, строка с одиночной `;` уходит в вырезанный диапазон. Ветка `if self.punct(end, ',') || self.punct(end, ';') { return end + 1; }` принимает `;` за конец оператора, что верно для let-else, для `unsafe { f() }?;` и для `{ … };` и неверно для if, match, loop, while, for и голого блока, которым `;` не требуется. На edf1e86 результат тот же (3 вместо 4), значит это не регрессия работы. Узкой правки нет: отличить терминатор от пустого оператора можно только по голове единицы, а отслеживание головы перевело бы в недорез постфиксные цепочки на блочной голове, которые сейчас считаются верно. Форма вырожденная — одиночную `;` на своей строке не порождает ни rustfmt, ни живой код, поэтому граница названа, а не закрыта; запись limitation! не заводили, поскольку новая работа не стартует при verification_capacity = 1."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Последнее предложение нового комментария в scan_unit расходится с кодом: «Дыра в счёте строк, не в пометке токенов». Пометка есть — skip[i..item_end] в attribute_run включает токен `;`, поэтому на воспроизведении `fn f() { #[cfg(test)] if t() { } ; prod(); }` токен 18 (`;` на строке 4) даёт is_test=true, а у `prod` is_test=false. Верно другое: иных токенов у пустого оператора нет, поэтому production_only задет только для шаблона, совпадающего с самой `;`. Комментарий добавлен ровно затем, чтобы назвать границу, и в этой части он утверждает то, чего в коде нет, то есть разъезжается с ним. Формулировка пришла из брифа ревизора, исполнитель воспроизвёл её дословно, поэтому вина на брифе, а не на правке. Лечение только в тексте, поведение не меняется: заменить последнее предложение на «Теряется одна строка и помечается сам токен `;`; других токенов у пустого оператора нет, поэтому production_only задет только для шаблона, совпадающего с самой `;`». Это две строки сверх нынешних трёх: scan.rs станет 472 против предела 500. Правка дерева аннулирует привязку db6e59a, поэтому нужны новый снимок и перечитывание дельты — она ограничена комментарием, и ревизору достаточно сверить текст с is_test на том же воспроизведении."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Комментарий заменён в коммите 245539b по предписанию дословно: scan.rs:422–427 содержит «Теряется одна строка и помечается сам токен `;`; других токенов у пустого оператора нет, поэтому production_only задет только для шаблона, совпадающего с самой `;`». Сверка живая: временный зонд в scan_tests.rs вызвал parse_file на воспроизведении `fn f() { #[cfg(test)] if t() { } ; prod(); }`, нашёл первую `;` и следующий за ней `prod`, проверил is_test — `;` true, `prod` false. Тест прошёл; зонд убран, дерево чистое. Комментарий совпадает с поведением кода."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Дельта fc48c27..52b3d24c содержит четыре файла: три записи гранта a-qwen (admission!, slice!, work!) и воспроизведённую запись ревью прохода-3 (v-cfg-test-stmt.rs обновлён в рамках воспроизведения истории при ребейзе). Форма макросов корректна; права a-qwen: authorship и landing, loosen=false, irreversible=false; WorkOrigin::Toil с BlastRadius::Local; коммит 1a9c470 несёт трейлер Dacc-Loosen с обоснованием; вступление в силу — приземлением держателя права loosen."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("git diff --stat fc48c27..52b3d24c: четыре файла — doc/admission/a-qwen.rs (+15), doc/review/v-cfg-test-stmt.rs (+6/-4 из воспроизведённого коммита прохода-3), doc/slice/s-agent-executor.rs (+11), doc/work/w-qwen-admission.rs (+14). git diff fc48c27..52b3d24c -- crates/dacc-rules/src/scan.rs crates/dacc-rules/src/scan_tests.rs: пусто, байт-идентичность подтверждена. Три файла гранта прочитаны из снимка 52b3d24c: admission!(\"a-qwen\") — Identity::Agent { name: \"Qwen\", model: \"z-ai/glm-5.3\" }, Rights { authorship: true, landing: true, irreversible: false, loosen: false }; slice!(\"s-agent-executor\") — max_radius: BlastRadius::Local, thrust: t_agent_channel; work!(\"w-qwen-admission\") — origin: WorkOrigin::Toil с обоснованием по решению 61, radius: BlastRadius::Local. Коммит 1a9c470: трейлер Dacc-Loosen присутствует — «выдача права приземления новому профилю исполнителя a-qwen — расширение допуска по решению 61»."),
            },
        },
    ],
    authors: nonempty_str!["Claude Sonnet"],
    decided_at: dacc_core::date!(2026, 10, 28),
);
