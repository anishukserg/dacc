//! Тесты варианта шаблона: когда вариант нового шаблона может забрать вхождение у варианта прежнего
//! (решение 70). Сравнение шаблонов целиком, с вариантами и сообщениями, — в
//! `loosen_alternation_tests.rs`; здесь таблица для пары вариантов, в том числе для равных.

use crate::pattern::Pattern;
use crate::variant::Variant;

fn variant(text: &str) -> Variant {
    let pattern = Pattern::parse(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
    assert_eq!(pattern.variants().len(), 1, "{text:?} is one variant");
    pattern.variants()[0].clone()
}

fn takes(added: &str, old: &str) -> bool {
    variant(added).can_take_position_of(&variant(old))
}

#[test]
fn a_longer_variant_that_contains_the_old_one_takes_its_position() {
    assert!(takes("a a", "a"));
    assert!(takes("; unsafe {", "unsafe {"));
    assert!(takes("x a y", "a"));
    // Содержит не как непрерывную часть — не забирает.
    assert!(!takes("a x b", "a b"));
}

/// Равный вариант не «содержит строго»: пару равных шаблон исключает сам (оба варианта есть в обоих
/// шаблонах), но сравнение пары не должно обманываться, если до него дошли равные.
#[test]
fn an_equal_variant_does_not_contain_itself_strictly() {
    assert!(!takes("a", "a"));
    assert!(!takes("a b", "a b"));
    assert!(!takes("std::env::var", "std::env::var"));
}

#[test]
fn the_end_of_one_equal_to_the_start_of_the_other_overlaps_in_both_directions() {
    assert!(takes("b c", "a b"));
    assert!(takes("z a", "a b"));
    assert!(takes("a a", "a a b"));
    assert!(takes("a b", "b c"));
    assert!(takes("a b a", "a b"));
}

/// Перекрытие короче обоих: конец, равный всему варианту, — вхождение в другой, не перекрытие.
#[test]
fn an_overlap_must_be_shorter_than_both_variants() {
    assert!(!takes("a", "a b"));
    assert!(!takes("b", "a b"));
    // Короткий — часть длинного прежнего и концами с ним не пересекается.
    assert!(!takes("a b", "a b c"));
    assert!(!takes(".expect(", ".unwrap("));
    assert!(!takes("angarabase::x::", "angarabase::y::"));
}
