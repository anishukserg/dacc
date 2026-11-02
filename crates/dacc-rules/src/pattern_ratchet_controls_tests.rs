//! Контроли перебора храповика шаблонов (работы w-pattern-alternation и w-pattern-string-literal):
//! пустое «ноль потерь» не обманывает, если прежние или нарочно неверные правила на тех же парах
//! теряют и сдвигают. Перебор, генератор и алфавиты — в `pattern_ratchet_property_tests.rs`. Здесь
//! контроли атомов (захват позиции по равенству, покрытие по «могут совпасть») и контроль перебора
//! с тестовым элементом посреди (прежнее правило из одного покрытия).

use crate::pattern::Pattern;
use crate::pattern_ratchet_property_tests::{
    coverage_only, explore, Alphabet, ALPHABETS, BOUNDARY,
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

/// Два элемента могут поймать один токен: слова и знаки равны, атомы — по «могут совпасть».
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
