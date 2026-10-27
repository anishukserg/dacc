use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-cfg-test-stmt",
    title: NonEmptyStr::new("Ревью границы #[cfg(test)] на выражении-операторе"),
    angle: NonEmptyStr::new(
        "Держит ли scan_unit границу тестового элемента на всех формах оператора, может ли эвристика знаков-продолжений съесть производственный код, чем оправдан каждый знак набора, один ли потребитель меняется у макроса и у калитки, и красны ли новые тесты на родителе по сути дефекта."
    ),
    work: crate::work::w_cfg_test_stmt,
    reviewer: Reviewer::Profile(crate::admission::a_claude_sonnet),
    reviewed: Reviewed::Commit(CommitSha::new("73c6d4e2389509bbee3fec8a21d354d1d192ccbd")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Обещанный исход достигнут: #[cfg(test)] на выражении-операторе без `;` (if, if/else, else-if цепочка, match, unsafe-блок, let-else, async-блок, const-блок, блок с меткой, замыкание, return, вызов макроса) покрывает ровно этот оператор, а следующий оператор остаётся производственным — и в счёте строк, и в пометке токенов."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("154 lib-теста dacc-rules на снимке зелёные; пробы рецензента в worktree /tmp/rev-snapshot на 12 формах из задания дают ожидаемый счёт, в том числе с комментарием и raw-строкой между блоком и следующим токеном и с вложенным #[cfg(test)]. Случай 10 теста adversarial_review_cases подтверждает пометку токенов: t внутри if тестовый, p следующего оператора — нет."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Знаки, с которых оператор может начинаться (`*`, `-`, `&`, `|`, `<`, `(`, `[`, `!`), блок заканчивают: следующий оператор остаётся производственным."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Проба на семи формах (`*p = 1;`, `-x;`, `&x;`, `!f;`, `(x, y);`, `[1, 2];`, `|z| z;`) после `#[cfg(test)] if a { t(); }`: в каждом случае 4 производственные строки из 6, следующий оператор не вырезан."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Набор знаков-продолжений оправдан целиком: каждый знак нужен реальной конструкции, и ни один из них, кроме `.`, не может начинать оператор."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Пробы подтверждают: `>` — const-генерик `let x: Foo<{ 1 }> = y();`, `in` — `for S { a } in v { … }`, `+ / % ^` — бинарный оператор после блочного выражения, `=` — `let S { a } = t();` и `=>` ветки match, `.` — `.to_string()` на match, `?` — `unsafe { f() }?;`, `else` и `as` — цепочка if/else и `{ 1 } as u8`. Без них хвост выражения выпадал бы из производственного счёта — это и был дефект первого правила f13c91e."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Остаточная дыра в запрещённом направлении: оператор, начинающийся с `.`, — range-выражение `..x;`, `..;` или `..=x;` — съедается как тестовый, потому что `.` входит в знаки-продолжения и отличить его от `..` набор не пытается. Воспроизведение: `fn f(x: i32, a: bool) { #[cfg(test)] if a { t(); } ..x; p(); }` — production_lines даёт 3 вместо 4, строка `..x;` уходит в тестовый элемент; rustc такой оператор принимает (проба /tmp/probe_range_stmt.rs, edition 2021). На родителе 9f90854 результат тот же, значит это не регрессия работы, а суженный остаток исходного дефекта: родитель ел весь хвост до `;`, снимок — только range-оператор. Когда атрибут применён к самому блоку, единица кончается на блоке по ветке `i == start` и дыры нет. Вердикт по ключевому вопросу: чинить в этой работе. Направление ошибки — запрещённое принципом модуля («недорезать тестовое допустимо, съесть производственное — нет»), а новый комментарий в scan.rs утверждает этот принцип без исключения, то есть разъезжается с кодом; правка локальна — не продолжать единицу, если за `.` идёт второй `.`, — плюс тест на `..x;`. Любая правка дерева аннулирует привязку снимка 73c6d4e, поэтому нужны новый снимок и повторное чтение дельты."
            ),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new(
                "Недорезы перечислены и направлены в допустимую сторону: guard-ветка `S { a } if p => { … }` и or-pattern `S { a } | S { b } => { … }` (единица кончается на блоке паттерна, потому что `if` и `|` — знаки начала следующего оператора), а также бинарный `-`, вызов `(` и индекс `[` сразу после блочного выражения — `let x = if a { 1 } else { 2 } - 1;`, `let g = |x| { x }(1);`, `let x = { v }[0];`."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Измерено пробами на снимке: guard-ветка и or-pattern дают 8 производственных строк из 9 при идеальных 5, три формы с `-`, `(` и `[` — 4 вместо 3. Во всех пяти случаях тестовое считается производственным; ни один не съедает производственное, поэтому принцип модуля не нарушен."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Потребитель у исправления один: поведение меняется одинаково у FileLines, у production_only шаблонных мер, у макроса check_crate!() и у шага rules калитки, и второй вход исправление не обходит."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("check.rs разбирает каждый файл ровно один раз (parse_file, разбор безусловен при любом наборе правил), и один Parsed несёт и analysis для FileLines (shape::violation), и пометку токенов is_test для ForbiddenPattern (pattern.rs) вместе с whole_file_test (judge.rs). Оба входа зовут один dacc_rules::check_member: макрос — из dacc-rules-macro/src/lib.rs:166, калитка — из dacc-cli/src/gate/rules.rs:318."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Новые тесты красны на родителе по сути дефекта, а не из-за сборки."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Свежий worktree /tmp/rev-parent2 на 9f90854 с scan_tests.rs из снимка: крейт собрался, 148 тестов прошли, 6 упали — cfg_test_on_if_statement_covers_only_the_if, cfg_test_on_if_else_covers_branches_and_not_the_next_statement, cfg_test_on_match_statement_covers_only_the_match, cfg_test_on_unsafe_block_statement_covers_only_the_block, adversarial_review_cases (на else-if цепочке) и cfg_test_unit_continues_through_pattern_and_literal_blocks. Каждое падение — утверждение `left: Ok(2)` против `right: Ok(3)`, то есть родитель вычитал из production лишний хвост. Шестой новый тест, cfg_test_on_bare_block_statement_covers_only_the_block, зелёный и на родителе: голая блочная форма шла по ветке `i == start` и до работы."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Дерево DACC на снимке держится: правила не нарушены, известный долг не появился."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("git diff 2459b76 73c6d4e пуст, поэтому дерево HEAD и есть дерево снимка. cargo test -p dacc-rules: 154 lib-теста и все интеграционные — 0 падений. cargo run -q -p dacc-cli -- status под DACC_EXECUTOR=a-claude-sonnet: rules: ok (14 members checked), known debt 0 of 3, stale: none, STATUS OK (3 items); снимок 73c6d4e23895 значится ожидающим ревью."),
            },
        },
    ],
    authors: nonempty_str!["Claude Sonnet"],
    decided_at: dacc_core::date!(2026, 10, 27),
);
