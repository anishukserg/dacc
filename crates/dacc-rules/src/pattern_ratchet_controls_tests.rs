//! Контроли перебора храповика шаблонов (работы w-pattern-alternation, w-pattern-string-literal и
//! w-pattern-gap): пустое «ноль потерь» не обманывает, если прежние или нарочно неверные правила на
//! тех же парах теряют и сдвигают. Перебор, генератор и алфавиты — в `pattern_ratchet_search_tests.rs`,
//! свойства — в `pattern_ratchet_property_tests.rs`. Здесь контроли атомов (захват позиции по
//! равенству, покрытие по «могут совпасть»), контроль перебора с тестовым элементом посреди (прежнее
//! правило из одного покрытия) и контроли разрыва: прежний текст решения «разрыв не короче прежнего
//! ловит не меньше и ручки не требует» и захват, что не знает про разрыв.

use crate::pattern::Pattern;
use crate::pattern_ratchet_property_tests::coverage_only;
use crate::pattern_ratchet_search_tests::{
    explore, Alphabet, ALPHABETS, BOUNDARY, BOUNDARY_GAPPED, GAPPED,
};
use crate::variant::{Sym, Variant};

fn assert_caught(
    alphabet: &Alphabet,
    rule: &dyn Fn(&str, &str) -> bool,
    production: bool,
    name: &str,
) {
    let tally = explore(alphabet, rule, production);
    assert!(
        tally.lost + tally.moved > 0,
        "the search must catch {name} on alphabet `{}` ({} free pairs)",
        alphabet.name,
        tally.free
    );
}

/// Прежнее правило захвата до атомов: «могут совпасть на одном токене» — равенство элементов.
/// Покрытие настоящее. Добавленный вариант `"a"* x` рядом с прежним `"ab"` равенством не виден.
fn takers_by_equality(old: &str, new: &str) -> bool {
    let (Ok(old), Ok(new)) = (Pattern::parse(old), Pattern::parse(new)) else {
        return false;
    };
    if !new.is_part_of(&old) {
        return false;
    }
    let contains = |a: &[Sym], b: &[Sym]| a.len() > b.len() && a.windows(b.len()).any(|w| w == b);
    let overlaps =
        |a: &[Sym], b: &[Sym]| (1..a.len().min(b.len())).any(|k| a[a.len() - k..] == b[..k]);
    let takes = |taker: &Variant, kept: &Variant| {
        let (t, o) = (taker.syms(), kept.syms());
        contains(t, o) || overlaps(t, o) || overlaps(o, t)
    };
    !new.variants().iter().any(|taker| {
        old.variants().iter().any(|kept| {
            let both_kept = old.variants().contains(taker) && new.variants().contains(kept);
            !both_kept && takes(taker, kept)
        })
    })
}

/// Два элемента могут поймать один токен: слова и знаки равны, атомы — по «могут совпасть»; разрыв
/// равен только такому же.
fn coincide(a: &Sym, b: &Sym) -> bool {
    match (a, b) {
        (Sym::Atom(a), Sym::Atom(b)) => a.may_coincide(b),
        _ => a == b,
    }
}

/// Неверное покрытие: окно прежнего варианта «покрыто», если элементы нового могут поймать те же
/// токены, что и прежние, а не обязаны ловить не меньше. `"a"` считается покрытием `"a"*`, и
/// вхождения теряются. Захват настоящий.
fn coverage_by_coincidence(old: &str, new: &str) -> bool {
    let (Ok(old), Ok(new)) = (Pattern::parse(old), Pattern::parse(new)) else {
        return false;
    };
    let covered = old.variants().iter().all(|o| {
        new.variants().iter().any(|n| {
            let (n, o) = (n.syms(), o.syms());
            n.len() <= o.len()
                && o.windows(n.len())
                    .any(|w| n.iter().zip(w).all(|(a, b)| coincide(a, b)))
        })
    });
    covered && old.position_takers(&new).is_empty()
}

/// Атомы: захват без «могут совпасть» (равенство, как до атомов) пропускает добавленный вариант,
/// который забирает вхождение у прежнего через разные атомы, ловящие один литерал.
#[test]
fn the_search_catches_a_ratchet_that_compares_atoms_by_equality_in_the_position_check() {
    for alphabet in &ALPHABETS[2..] {
        assert_caught(
            alphabet,
            &takers_by_equality,
            false,
            "the equality-only position check",
        );
    }
}

/// Атомы: покрытие по «могут совпасть» вместо «ловит не меньше» принимает замену, которая ловит
/// меньше прежнего (`"a"*` -> `"a"`, `"X"` без свёртки вместо `i"X"`).
#[test]
fn the_search_catches_a_ratchet_that_covers_by_coincidence_instead_of_by_catching_more() {
    for alphabet in &ALPHABETS[2..] {
        assert_caught(
            alphabet,
            &coverage_by_coincidence,
            false,
            "the coverage by coincidence",
        );
    }
}

/// Перебор с тестовым кодом способен покраснеть: прежнее правило из одного покрытия тут тоже теряет.
#[test]
fn the_search_around_test_code_catches_a_ratchet_that_only_checks_coverage() {
    for alphabet in &BOUNDARY {
        assert_caught(alphabet, &coverage_only, true, "the coverage-only ratchet");
    }
}

/// Покрытие по прежнему тексту решения: элемент-разрыв не короче прежнего ловит не меньше. Остальные
/// элементы и захват позиции — как до разрыва, то есть разрыв в паре «забирает позицию» ни на что
/// не влияет. Такое правило пропускает `a ..1 b` -> `a ..2 b`: на `a x a b` вхождение начинается раньше.
fn gap_not_shorter_is_free(old: &str, new: &str) -> bool {
    let (Ok(old), Ok(new)) = (Pattern::parse(old), Pattern::parse(new)) else {
        return false;
    };
    let catches = |n: &Sym, o: &Sym| match (n, o) {
        (Sym::Gap(n), Sym::Gap(o)) => n >= o,
        (Sym::Atom(n), Sym::Atom(o)) => n.catches_at_least(o),
        (n, o) => n == o,
    };
    let covered = old.variants().iter().all(|o| {
        new.variants().iter().any(|n| {
            let (n, o) = (n.syms(), o.syms());
            n.len() <= o.len()
                && o.windows(n.len())
                    .any(|w| n.iter().zip(w).all(|(a, b)| catches(a, b)))
        })
    });
    covered && !takes_ignoring_gaps(&old, &new)
}

/// Захват позиции, как он был до разрыва: слова и знаки равны, атомы могут совпасть, а разрыв — просто
/// ещё один элемент, равный себе же. Пары, где оба варианта есть в обоих шаблонах, не судятся.
fn takes_ignoring_gaps(old: &Pattern, new: &Pattern) -> bool {
    let contains = |a: &[Sym], b: &[Sym]| {
        a.len() > b.len()
            && a.windows(b.len())
                .any(|w| w.iter().zip(b).all(|(x, y)| coincide(x, y)))
    };
    let overlaps = |a: &[Sym], b: &[Sym]| {
        (1..a.len().min(b.len())).any(|k| {
            a[a.len() - k..]
                .iter()
                .zip(&b[..k])
                .all(|(x, y)| coincide(x, y))
        })
    };
    new.variants().iter().any(|taker| {
        old.variants().iter().any(|kept| {
            let both_kept = old.variants().contains(taker) && new.variants().contains(kept);
            let (t, o) = (taker.syms(), kept.syms());
            !both_kept && (contains(t, o) || overlaps(t, o) || overlaps(o, t))
        })
    })
}

/// Прежний текст решения: более длинный разрыв ловит не меньше и ручки не требует. На разрывах это
/// неверно: вхождение начинается раньше, и пара теряет или сдвигает.
#[test]
fn the_search_catches_the_rule_that_a_gap_not_shorter_than_the_old_one_is_free() {
    assert_caught(
        &GAPPED[0],
        &gap_not_shorter_is_free,
        false,
        "the rule that a gap not shorter than the old one is free",
    );
}

/// То же при `production_only`: разрыв лежит через границу тестового кода.
#[test]
fn the_search_around_test_code_catches_the_rule_that_a_gap_not_shorter_is_free() {
    assert_caught(
        &BOUNDARY_GAPPED[0],
        &gap_not_shorter_is_free,
        true,
        "the rule that a gap not shorter than the old one is free, around test code",
    );
}

/// Захват позиции, что не знает про разрыв, пропускает `a` -> `a | x ..5 y`-подобные добавления:
/// разрыв проглатывает вхождение прежнего целиком, хоть общих токенов нет.
#[test]
fn the_search_catches_a_position_check_that_does_not_know_the_gap() {
    let ignoring = |old: &str, new: &str| {
        let (Ok(o), Ok(n)) = (Pattern::parse(old), Pattern::parse(new)) else {
            return false;
        };
        n.is_part_of(&o) && !takes_ignoring_gaps(&o, &n)
    };
    assert_caught(
        &GAPPED[0],
        &ignoring,
        false,
        "the position check that ignores a gap",
    );
}
