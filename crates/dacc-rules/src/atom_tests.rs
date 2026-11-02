//! Тесты атома шаблона (решение 70, работа w-pattern-string-literal): сопоставление со значением,
//! «ловит не меньше» для храповика (пункт о подчинении) и «могут совпасть на одном литерале» для
//! захвата позиции. Отношения проверены дважды: таблицей по решению и перебором по малому миру
//! строк, где отношение равно своему определению через множества литералов.

use crate::atom::Atom;

fn exact(value: &str) -> Atom {
    Atom::new(value, false, false)
}
fn prefix(value: &str) -> Atom {
    Atom::new(value, true, false)
}
fn fold(value: &str) -> Atom {
    Atom::new(value, false, true)
}
fn fold_prefix(value: &str) -> Atom {
    Atom::new(value, true, true)
}

#[test]
fn an_exact_atom_matches_the_whole_value_only() {
    let a = exact("ab");
    assert!(a.matches("ab"));
    for no in ["", "a", "abc", "AB", "xab", "ab "] {
        assert!(!a.matches(no), "{no:?}");
    }
    assert!(exact("").matches(""));
    assert!(!exact("").matches("a"));
}

#[test]
fn a_prefix_atom_matches_the_start_of_the_value() {
    let a = prefix("ab");
    for yes in ["ab", "abc", "ab ", "abab"] {
        assert!(a.matches(yes), "{yes:?}");
    }
    for no in ["", "a", "Ab", "xab", "ba"] {
        assert!(!a.matches(no), "{no:?}");
    }
}

#[test]
fn folding_changes_the_case_of_ascii_letters_only() {
    let a = fold("aB");
    for yes in ["ab", "AB", "aB", "Ab"] {
        assert!(a.matches(yes), "{yes:?}");
    }
    assert!(!a.matches("abc"));
    let p = fold_prefix("aB");
    for yes in ["ab", "AB", "abc", "ABC", "aBxyz"] {
        assert!(p.matches(yes), "{yes:?}");
    }
    assert!(!p.matches("a"));
    // Не-ASCII сравнивается точно: `é` и `É` — разные буквы.
    assert!(!fold("é").matches("É"));
    assert!(!fold("É").matches("é"));
    assert!(fold("é").matches("é"));
    assert!(fold("éa").matches("éA"));
    assert!(!fold("éa").matches("ÉA"));
    assert!(fold_prefix("é").matches("éX"));
    assert!(!fold_prefix("é").matches("ÉX"));
    // Немецкое «ß» не сворачивается в «SS», точка над турецким «İ» тоже не трогается.
    assert!(!fold("ß").matches("SS"));
    assert!(!fold("i").matches("İ"));
}

#[test]
fn a_prefix_never_cuts_a_multibyte_letter() {
    // «é» — два байта; значение строки «è» начинается с того же первого байта, но не с «é».
    assert!(!prefix("é").matches("è"));
    assert!(!fold_prefix("é").matches("è"));
    assert!(prefix("é").matches("éa"));
}

/// Таблица решения 11: новый атом N не мягче прежнего O, если каждый литерал, пойманный O, пойман N.
#[test]
fn the_ratchet_table_of_the_decision_holds_in_both_directions() {
    let cases: [(&str, Atom, Atom, bool); 36] = [
        // N точный, O точный: значения равны.
        ("E(a) from E(a)", exact("a"), exact("a"), true),
        ("E(a) from E(b)", exact("a"), exact("b"), false),
        // N префиксный, O точный или префиксный: значение N — начало значения O.
        ("P(a) from E(a)", prefix("a"), exact("a"), true),
        ("P(a) from E(ab)", prefix("a"), exact("ab"), true),
        ("P(ab) from E(a)", prefix("ab"), exact("a"), false),
        ("P(b) from E(ab)", prefix("b"), exact("ab"), false),
        ("P(a) from P(a)", prefix("a"), prefix("a"), true),
        ("P(a) from P(ab)", prefix("a"), prefix("ab"), true),
        ("P(ab) from P(a)", prefix("ab"), prefix("a"), false),
        // N точный при O префиксном — никогда.
        ("E(a) from P(a)", exact("a"), prefix("a"), false),
        ("E(ab) from P(a)", exact("ab"), prefix("a"), false),
        // O с i требует N с i.
        ("E(a) from F(a)", exact("a"), fold("a"), false),
        ("P(a) from F(a)", prefix("a"), fold("a"), false),
        ("E(a) from FP(a)", exact("a"), fold_prefix("a"), false),
        ("P(a) from FP(a)", prefix("a"), fold_prefix("a"), false),
        ("F(a) from F(A)", fold("a"), fold("A"), true),
        ("F(a) from FP(a)", fold("a"), fold_prefix("a"), false),
        ("FP(a) from F(AB)", fold_prefix("a"), fold("AB"), true),
        (
            "FP(a) from FP(AB)",
            fold_prefix("a"),
            fold_prefix("AB"),
            true,
        ),
        (
            "FP(AB) from FP(a)",
            fold_prefix("AB"),
            fold_prefix("a"),
            false,
        ),
        // N с i, O без: значения равны или начало под свёрткой.
        ("F(a) from E(A)", fold("a"), exact("A"), true),
        ("F(A) from E(a)", fold("A"), exact("a"), true),
        ("F(a) from E(b)", fold("a"), exact("b"), false),
        ("F(a) from P(a)", fold("a"), prefix("a"), false),
        ("FP(a) from E(Abc)", fold_prefix("a"), exact("Abc"), true),
        ("FP(A) from P(ab)", fold_prefix("A"), prefix("ab"), true),
        ("FP(b) from E(abc)", fold_prefix("b"), exact("abc"), false),
        // Не-ASCII под свёрткой не равен.
        ("E(é) from E(é)", exact("é"), exact("é"), true),
        ("F(É) from E(é)", fold("É"), exact("é"), false),
        ("F(é) from E(É)", fold("é"), exact("É"), false),
        ("FP(é) from E(éA)", fold_prefix("é"), exact("éA"), true),
        ("FP(É) from E(éa)", fold_prefix("É"), exact("éa"), false),
        ("P(é) from E(éa)", prefix("é"), exact("éa"), true),
        // Цепочки: каждое звено строже или равно.
        ("FP(a) from E(a)", fold_prefix("a"), exact("a"), true),
        ("F(a) from E(a)", fold("a"), exact("a"), true),
        ("FP(a) from P(a)", fold_prefix("a"), prefix("a"), true),
    ];
    for (name, new, old, want) in cases {
        assert_eq!(new.catches_at_least(&old), want, "{name}");
    }
}

#[test]
fn every_atom_catches_at_least_itself() {
    for atom in [
        exact("a"),
        prefix("a"),
        fold("a"),
        fold_prefix("a"),
        exact("é"),
        fold_prefix("Éa"),
    ] {
        assert!(atom.catches_at_least(&atom), "{atom:?}");
    }
}

/// Таблица «могут совпасть на одном литерале» (решение 12): оба точных — значения равны; хотя бы один
/// префиксный — одно значение начало другого; при i у любого из двух — под свёрткой ASCII.
#[test]
fn two_atoms_may_coincide_by_the_table() {
    let cases: [(&str, Atom, Atom, bool); 14] = [
        ("E(a) E(a)", exact("a"), exact("a"), true),
        ("E(a) E(ab)", exact("a"), exact("ab"), false),
        ("P(a) E(ab)", prefix("a"), exact("ab"), true),
        ("P(ab) E(a)", prefix("ab"), exact("a"), false),
        ("P(a) P(ab)", prefix("a"), prefix("ab"), true),
        ("P(a) P(b)", prefix("a"), prefix("b"), false),
        ("F(A) E(a)", fold("A"), exact("a"), true),
        ("F(A) E(ab)", fold("A"), exact("ab"), false),
        ("FP(A) E(ab)", fold_prefix("A"), exact("ab"), true),
        ("FP(A) P(ab)", fold_prefix("A"), prefix("ab"), true),
        ("P(A) E(ab)", prefix("A"), exact("ab"), false),
        ("F(é) E(É)", fold("é"), exact("É"), false),
        ("F(éA) E(éa)", fold("éA"), exact("éa"), true),
        ("F(a) F(A)", fold("a"), fold("A"), true),
    ];
    for (name, left, right, want) in cases {
        assert_eq!(left.may_coincide(&right), want, "{name}");
        assert_eq!(right.may_coincide(&left), want, "{name}, reversed");
    }
}

/// Малый мир: все строки до длины три над алфавитом из регистровых пар и не-ASCII букв.
fn world() -> Vec<String> {
    let letters = ['a', 'A', 'b', 'B', 'é', 'É'];
    let mut out = vec![String::new()];
    let mut layer = vec![String::new()];
    for _ in 0..3 {
        let mut next = Vec::new();
        for base in &layer {
            for letter in letters {
                next.push(format!("{base}{letter}"));
            }
        }
        out.extend(next.iter().cloned());
        layer = next;
    }
    out
}

/// Значения атомов — строки длины до двух: любое различие двух множеств литералов видно на строке
/// не длиннее трёх. Вместе с атомом — его признак `i`.
fn atoms() -> Vec<(Atom, bool)> {
    let letters = ['a', 'A', 'b', 'é', 'É'];
    let mut values = vec![];
    for first in letters {
        values.push(first.to_string());
        for second in letters {
            values.push(format!("{first}{second}"));
        }
    }
    let mut out = Vec::new();
    for value in &values {
        for (prefix, fold) in [(false, false), (true, false), (false, true), (true, true)] {
            out.push((Atom::new(value, prefix, fold), fold));
        }
    }
    out
}

/// «Ловит не меньше» — включение множеств литералов с одной оговоркой решения: при прежнем атоме с `i`
/// новый обязан быть с `i`, даже если множества позволили бы иное (значение без букв ASCII,
/// префикс короче), — лишняя ручка допустима, пропуск нет. «Могут совпасть» — непустое пересечение.
/// Проверено в малом мире на всех парах атомов: ни пропуска, ни лишнего сверх оговорки.
#[test]
fn the_relations_equal_their_definitions_through_sets_of_literals() {
    let world = world();
    let atoms = atoms();
    let mut pairs = 0usize;
    for (new, new_fold) in &atoms {
        let caught_new: Vec<bool> = world.iter().map(|v| new.matches(v)).collect();
        for (old, old_fold) in &atoms {
            let caught_old: Vec<bool> = world.iter().map(|v| old.matches(v)).collect();
            let included = caught_old.iter().zip(&caught_new).all(|(o, n)| !o || *n);
            let wanted = included && (!old_fold || *new_fold);
            assert_eq!(
                new.catches_at_least(old),
                wanted,
                "catches_at_least {new:?} from {old:?}"
            );
            let meet = caught_old.iter().zip(&caught_new).any(|(o, n)| *o && *n);
            assert_eq!(new.may_coincide(old), meet, "may_coincide {new:?} {old:?}");
            pairs += 1;
        }
    }
    assert!(pairs > 10_000, "the search is not empty: {pairs}");
}

#[test]
fn the_canonical_text_of_an_atom_escapes_what_a_pattern_cannot_hold_raw() {
    assert_eq!(exact("a").display(), "\"a\"");
    assert_eq!(prefix("a").display(), "\"a\"*");
    assert_eq!(fold("a").display(), "i\"a\"");
    assert_eq!(fold_prefix("a").display(), "i\"a\"*");
    assert_eq!(exact("a\"b").display(), "\"a\\\"b\"");
    assert_eq!(exact("a\\b").display(), "\"a\\\\b\"");
    assert_eq!(exact("a\tb\nc\rd\0e").display(), "\"a\\tb\\nc\\rd\\0e\"");
    assert_eq!(exact("a\u{1}\u{7f}").display(), "\"a\\u{1}\\u{7f}\"");
    // Остальное печатается как есть: `|`, `,`, `;`, `/`, не-ASCII.
    assert_eq!(exact("a|b,c;d//e é").display(), "\"a|b,c;d//e é\"");
}
