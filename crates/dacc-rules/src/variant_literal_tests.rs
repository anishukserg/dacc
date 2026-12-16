//! Тесты варианта с атомами (решение 70, работа w-pattern-string-literal): «могут совпасть на одном
//! токене» вместо равенства в захвате позиции и круг «разбор показанного равен» на переборе
//! коротких вариантов из слов, знаков и атомов.

use crate::atom::Atom;
use crate::pattern::Pattern;
use crate::variant::{Sym, Variant};

fn variant(text: &str) -> Variant {
    let pattern = Pattern::parse(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
    assert_eq!(pattern.variants().len(), 1, "{text:?} is one variant");
    pattern.variants()[0].clone()
}

fn takes(added: &str, old: &str) -> bool {
    variant(added).can_take_position_of(&variant(old))
}

// --- захват позиции: два разных атома могут поймать один литерал ---

#[test]
fn a_longer_variant_containing_an_atom_that_can_meet_the_old_one_takes_its_position() {
    // Префикс и точное значение с этим началом: `"a"*` и `"ab"` ловят литерал `"ab"` оба.
    assert!(takes(r#""a"* x"#, r#""ab""#));
    assert!(takes(r#""ab" x"#, r#""a"*"#));
    // Свёртка: `i"A"` и `"a"` ловят `"a"` оба.
    assert!(takes(r#"i"A" x"#, r#""a""#));
    assert!(takes(r#""a" x"#, r#"i"A""#));
    assert!(takes(r#"x i"a"* y"#, r#""AB""#));
    // Равные атомы, как равные слова.
    assert!(takes(r#""a" x"#, r#""a""#));
}

#[test]
fn a_longer_variant_whose_atom_can_never_meet_the_old_one_takes_nothing() {
    assert!(!takes(r#""ab" x"#, r#""a""#));
    assert!(!takes(r#""a" x"#, r#""b""#));
    assert!(!takes(r#""a" x"#, r#""A""#));
    assert!(!takes(r#""b"* x"#, r#""ab""#));
    // Атом и слово — токены разных видов.
    assert!(!takes(r#""a" x"#, "a"));
    assert!(!takes(r"a x", r#""a""#));
}

#[test]
fn the_end_of_one_and_the_start_of_the_other_overlap_when_their_atoms_can_meet() {
    assert!(takes(r#"z "a"*"#, r#""ab" y"#));
    assert!(takes(r#""ab" y"#, r#"z "a"*"#));
    assert!(takes(r#"z i"A""#, r#""a" y"#));
    assert!(takes(r#"x "a" "b"*"#, r#""b" y"#));
    assert!(!takes(r#"z "c"*"#, r#""ab" y"#));
    assert!(!takes(r#"z "b"*"#, r#""ab" y"#));
    // Перекрытие короче обоих и с атомом: весь вариант в другом — не перекрытие.
    assert!(!takes(r#""a"*"#, r#""ab" y"#));
}

#[test]
fn a_containment_window_may_mix_words_signs_and_atoms() {
    assert!(takes(r#"( "ab"* , x"#, r#""abc" ,"#));
    // Точный `"a"` не начинается с `ab`, и пересечения нет: «могут совпасть» — пересечение множеств.
    assert!(!takes(r#"( "ab"* , x"#, r#""a" ,"#));
    assert!(takes(r#"f ( "ab" )"#, r#"( "ab"*"#));
    assert!(!takes(r#"f ( "ab" )"#, r#"( "c"*"#));
}

// --- круг «показ — разбор» на переборе ---

fn atom(value: &str, prefix: bool, fold: bool) -> Sym {
    Sym::Atom(Atom::new(value, prefix, fold))
}

/// Элементы перебора: слова, которые лексер читает особо (`r`, `b`, `i`), знаки, что склеиваются или
/// начинают литерал и комментарий, знак кода `|` и атомы всех четырёх признаков со значениями,
/// требующими экранировки.
fn alphabet() -> Vec<Sym> {
    let mut out = vec![
        Sym::Ident("a".into()),
        Sym::Ident("i".into()),
        Sym::Ident("r".into()),
        Sym::Ident("b".into()),
        Sym::Ident("br".into()),
        Sym::Ident("c".into()),
        Sym::Ident("r#x".into()),
        Sym::Punct('*'),
        Sym::Punct('#'),
        Sym::Punct('/'),
        Sym::Punct('\''),
        Sym::Punct('|'),
        Sym::Punct('('),
        Sym::Punct('.'),
        Sym::Punct('!'),
    ];
    for value in ["x", "a\"b", "a\\b", "a\nb", "a|b", "a//b", "é"] {
        for (prefix, fold) in [(false, false), (true, false), (false, true), (true, true)] {
            out.push(atom(value, prefix, fold));
        }
    }
    out.push(atom("", false, false));
    out
}

/// Запись последовательности, какой её мог бы набрать человек: все элементы через пробел либо
/// вплотную. Последовательность, которую не разбирает ни одна из двух записей (три `'` подряд
/// лексер читает как символ), не бывает результатом разбора, и круг для неё не требуется.
fn expressible(syms: &[Sym]) -> bool {
    let one = |sym: &Sym| match sym {
        Sym::Ident(name) => name.clone(),
        Sym::Punct('|') => "\\|".to_owned(),
        Sym::Punct(c) => c.to_string(),
        Sym::Atom(atom) => atom.display(),
        Sym::Gap(size) => format!("..{size}"),
    };
    let parts: Vec<String> = syms.iter().map(one).collect();
    [parts.join(" "), parts.concat()].iter().any(|text| {
        Pattern::parse(text).is_ok_and(|p| p.variants() == [Variant::new(syms.to_vec())])
    })
}

/// Показанный вариант разбирается в тот же вариант, а показ идемпотентен — на всех последовательностях
/// до трёх элементов алфавита, которые может дать разбор.
#[test]
fn the_shown_text_of_every_short_variant_parses_back_to_it() {
    let alphabet = alphabet();
    let (mut checked, mut skipped) = (0usize, 0usize);
    let mut failures: Vec<String> = Vec::new();
    let mut visit = |syms: Vec<Sym>| {
        if !expressible(&syms) {
            skipped += 1;
            return;
        }
        let variant = Variant::new(syms);
        let shown = variant.display();
        checked += 1;
        match Pattern::parse(&shown) {
            Ok(back) if back.variants() == [variant.clone()] => {
                if back.display() != shown {
                    failures.push(format!("not idempotent: {shown}"));
                }
            }
            Ok(back) => failures.push(format!("`{shown}` parsed as `{}`", back.display())),
            Err(e) => failures.push(format!("`{shown}` does not parse: {e}")),
        }
    };
    for first in &alphabet {
        visit(vec![first.clone()]);
        for second in &alphabet {
            visit(vec![first.clone(), second.clone()]);
            for third in &alphabet {
                visit(vec![first.clone(), second.clone(), third.clone()]);
            }
        }
    }
    assert!(checked > 10_000, "the search is not empty: {checked}");
    assert!(
        (skipped + 1) * 10 <= checked,
        "few sequences are skipped: {skipped}"
    );
    assert!(
        failures.is_empty(),
        "{} of {checked} do not round-trip, first: {:#?}",
        failures.len(),
        &failures[..failures.len().min(8)]
    );
}
