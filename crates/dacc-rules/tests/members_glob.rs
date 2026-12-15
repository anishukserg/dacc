//! Члены охвата по шаблону имени (работа w-members-glob, ADR-2026-070): `*` — любая подстрока, в том
//! числе пустая, `?` — ровно один знак, `!` первым знаком исключает. Правило судит член, если имя
//! подходит под какой-либо включающий шаблон и ни под один исключающий; шаблон сопоставляется с
//! именем целиком. Тесты идут через открытый вход `check_member` на настоящем крейте: правило
//! применяется — крейт даёт нарушение, не применяется — молчит. Ручки храповика — в
//! `members_glob_ratchet.rs`, отказы синтаксиса и проекция — в `members_glob_syntax.rs`, учёт
//! живости элементов по снимку — в тестах скана.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_rules::Rule;

#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/member_probe.rs"]
mod member_probe;
use member_probe::{lines, Probe};

/// Строка таблицы: шаблоны и пары «имя члена, действует ли правило».
type Row<'a> = (&'a [&'a str], &'a [(&'a str, bool)]);

fn assert_table(table: &[Row<'_>]) {
    let probe = Probe::new();
    for (members, names) in table {
        for (name, expected) in *names {
            assert_eq!(
                probe.applies(members, name),
                *expected,
                "members {members:?}, member `{name}`"
            );
        }
    }
}

// --- `*` ---

/// `*` в конце: любое продолжение, в том числе пустое; имя сопоставляется целиком, а не подстрокой.
#[test]
fn a_star_at_the_end_takes_any_continuation_including_none() {
    assert_table(&[(
        &["engine-*"],
        &[
            ("engine-core", true),
            ("engine-", true),
            ("engine-a-b", true),
            ("engine", false),
            ("x-engine-a", false),
            ("xengine-a", false),
            ("Engine-core", false),
        ],
    )]);
}

#[test]
fn a_star_at_the_start_takes_any_beginning_including_none() {
    assert_table(&[(
        &["*-core"],
        &[
            ("engine-core", true),
            ("-core", true),
            ("a-b-core", true),
            ("core", false),
            ("engine-core-x", false),
            ("engine_core", false),
        ],
    )]);
}

/// `*` в середине: пустая подстрока годится, и обе стороны шаблона остаются на месте.
#[test]
fn a_star_in_the_middle_takes_any_substring_including_none() {
    assert_table(&[(
        &["engine-*-wal"],
        &[
            ("engine-a-wal", true),
            ("engine--wal", true),
            ("engine-a-b-wal", true),
            ("engine-wal", false),
            ("engine-a-wals", false),
            ("xengine-a-wal", false),
        ],
    )]);
}

#[test]
fn a_lone_star_selects_every_name_and_a_star_inside_a_word_does_not_stop_at_a_dash() {
    assert_table(&[
        (
            &["*"],
            &[("a", true), ("engine-core", true), ("x_y-z9", true)],
        ),
        (
            &["engine*"],
            &[
                ("engine", true),
                ("engines", true),
                ("engine-core", true),
                ("xengine", false),
            ],
        ),
    ]);
}

/// Откат к последней `*`: шаблоны с несколькими звёздочками и повторяющимися знаками.
#[test]
fn several_stars_match_with_backtracking() {
    assert_table(&[
        (
            &["*a*b"],
            &[
                ("aab", true),
                ("ab", true),
                ("bab", true),
                ("ba", false),
                ("abx", false),
            ],
        ),
        (
            &["a*a"],
            &[("aa", true), ("aba", true), ("a", false), ("abab", false)],
        ),
        (
            &["e*e-?a*"],
            &[
                ("engine-wal", true),
                ("ee-xa", true),
                ("ee-a", false),
                ("engine-wl", false),
            ],
        ),
    ]);
}

// --- `?` ---

/// `?` — ровно один знак, не ноль и не два: в начале, в середине и в конце имени.
#[test]
fn a_question_mark_is_exactly_one_character_at_the_start_in_the_middle_and_at_the_end() {
    assert_table(&[
        (
            &["?ore"],
            &[
                ("core", true),
                ("more", true),
                ("ore", false),
                ("xxore", false),
            ],
        ),
        (
            &["engin?-core"],
            &[
                ("engine-core", true),
                ("enginx-core", true),
                ("engin-core", false),
                ("enginee-core", false),
            ],
        ),
        (
            &["engine-cor?"],
            &[
                ("engine-core", true),
                ("engine-corx", true),
                ("engine-cor", false),
                ("engine-cores", false),
            ],
        ),
    ]);
}

/// `?` и `*` вместе: `?*` требует хотя бы один знак, `*?` тоже; `?` не заменяет `-` как разделитель.
#[test]
fn a_question_mark_next_to_a_star_asks_for_at_least_one_character() {
    assert_table(&[
        (
            &["engine-?*"],
            &[
                ("engine-c", true),
                ("engine-core", true),
                ("engine-", false),
            ],
        ),
        (
            &["engine-*?"],
            &[
                ("engine-c", true),
                ("engine-core", true),
                ("engine-", false),
            ],
        ),
        (
            &["a?b"],
            &[("a-b", true), ("a_b", true), ("axb", true), ("ab", false)],
        ),
    ]);
}

// --- `-` и `_` ---

/// `-` и `_` — обычные знаки: не подстановка, не разделитель и не взаимозаменяемы.
#[test]
fn a_dash_and_an_underscore_are_plain_characters() {
    assert_table(&[
        (
            &["engine_core"],
            &[("engine_core", true), ("engine-core", false)],
        ),
        (
            &["engine-core"],
            &[("engine-core", true), ("engine_core", false)],
        ),
        (
            &["*_*"],
            &[("a_b", true), ("_", true), ("a-b", false), ("ab", false)],
        ),
        (&["*-*"], &[("a-b", true), ("a_b", false)]),
        (
            &["a-b_c"],
            &[("a-b_c", true), ("a_b-c", false), ("a-b-c", false)],
        ),
    ]);
}

#[test]
fn a_name_without_signs_means_the_same_as_before_the_whole_name_and_case_sensitive() {
    assert_table(&[
        (
            &["core"],
            &[
                ("core", true),
                ("core-x", false),
                ("x-core", false),
                ("cor", false),
                ("Core", false),
            ],
        ),
        (
            &["core", "query"],
            &[("core", true), ("query", true), ("io", false)],
        ),
        (&["a1"], &[("a1", true), ("a", false), ("a11", false)]),
    ]);
}

// --- исключения ---

#[test]
fn an_exclusion_removes_what_the_includes_select() {
    assert_table(&[
        (
            &["*", "!engine-*"],
            &[
                ("engine-core", false),
                ("engine-", false),
                ("app", true),
                ("engine", true),
                ("x-engine-a", true),
            ],
        ),
        (
            &["engine-*", "!engine-wal"],
            &[
                ("engine-core", true),
                ("engine-wal", false),
                ("engine-wal2", true),
            ],
        ),
        (
            &["*", "!*-test", "!?"],
            &[
                ("a-test", false),
                ("b", false),
                ("ab", true),
                ("tests", true),
            ],
        ),
    ]);
}

/// Исключение не добавляет членов: само по себе оно выбирает ничего из того, что не выбрали
/// включающие.
#[test]
fn an_exclusion_does_not_select_names_the_includes_do_not() {
    assert_table(&[(
        &["engine-*", "!app-x"],
        &[("engine-core", true), ("app-y", false), ("app-x", false)],
    )]);
}

/// Исключение главнее включения, в каком бы порядке они ни стояли.
#[test]
fn an_exclusion_wins_over_an_include_whatever_the_order() {
    assert_table(&[
        (
            &["!engine-wal", "engine-*"],
            &[("engine-wal", false), ("engine-core", true)],
        ),
        (
            &["engine-*", "!engine-wal", "engine-wal"],
            &[("engine-wal", false)],
        ),
        (
            &["engine-wal", "!engine-wal", "engine-*"],
            &[("engine-wal", false)],
        ),
    ]);
}

/// Результат не зависит от порядка элементов: все 120 перестановок пяти элементов дают то же
/// множество выбранных членов и принимаются.
#[test]
fn the_result_does_not_depend_on_the_order_of_the_elements() {
    let items = ["engine-*", "tool-*", "!engine-wal", "!tool-?", "!*-old"];
    let names = [
        "engine-core",
        "engine-wal",
        "engine-old",
        "tool-ab",
        "tool-a",
        "app",
        "tool-old",
    ];
    let probe = Probe::new();
    let expected: Vec<bool> = names.iter().map(|n| probe.applies(&items, n)).collect();
    assert_eq!(
        expected,
        [true, false, false, true, false, false, false],
        "прямой порядок"
    );
    let mut order: Vec<usize> = (0..items.len()).collect();
    let mut seen = 0;
    permute(&mut order, 0, &mut |order| {
        let shuffled: Vec<&str> = order.iter().map(|&i| items[i]).collect();
        let got: Vec<bool> = names.iter().map(|n| probe.applies(&shuffled, n)).collect();
        assert_eq!(got, expected, "порядок {shuffled:?}");
        let rule = Rule::new("r-size", lines(3)).with_members(&shuffled);
        assert!(rule.validate().is_ok(), "{shuffled:?}");
        seen += 1;
    });
    assert_eq!(seen, 120);
}

fn permute(items: &mut Vec<usize>, from: usize, visit: &mut dyn FnMut(&[usize])) {
    if from == items.len() {
        visit(items);
        return;
    }
    for i in from..items.len() {
        items.swap(from, i);
        permute(items, from + 1, visit);
        items.swap(from, i);
    }
}
