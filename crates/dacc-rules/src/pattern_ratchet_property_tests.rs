//! Свойство храповика шаблонов, проверенное перебором (решение 70, работы w-pattern-alternation,
//! w-pattern-string-literal и w-pattern-gap).
//!
//! Доказательство здесь не математический вывод, а перебор: детерминированный генератор
//! (`pattern_ratchet_search_tests.rs`) строит пары случайных шаблонов (прежний и новый, до трёх
//! вариантов по 1–3 элемента: слов, атомов и разрывов `..1`, `..2`) и для каждой пары, у которой
//! настоящий `pattern_knob` ручки не даёт, сверяет вхождения на случайных текстах. Свойство:
//!
//! - вхождений нового шаблона не меньше, чем прежнего;
//! - внутри каждого вхождения прежнего лежит вхождение нового (то есть место не сдвинулось).
//!
//! Первое бережёт счёт долга и закреплений, второе — окно пометки `MarkerNear`: вхождение, что
//! сдвинулось, уносит окно с собой.
//!
//! Тест держит обе стороны. Пары без ручки не теряют и не сдвигают ничего (`…_loses_nothing…`), а
//! прежние правила храповика — только покрытие и «только добавленные варианты» — на тех же парах
//! теряют и сдвигают (`the_search_catches_…`): перебор способен покраснеть, и пустое «ноль потерь» не
//! обманывает. Для атомов то же: захват позиции по равенству элементов (как до атомов) и покрытие по
//! «могут совпасть» вместо «ловит не меньше» на атомных алфавитах теряют и сдвигают. Токены текста —
//! слова и литералы `"x"`, `"xy"`, `"X"`, `"y"`, по одному на строке. Контроли (`the_search_catches_…`)
//! вынесены в `pattern_ratchet_controls_tests.rs`.
//!
//! `production_only` в перебор входит. Тексты с тестовым элементом посреди (`#[cfg(test)] use … ;`,
//! токены которого мера не видит) и вхождения как при `production_only` проверены на алфавитах
//! `BOUNDARY`, где слова `;` и `#` стоят и в шаблонах, и в самом элементе: вариант ложится через
//! границу production-кода и тестового (`; #`, `; a`), не засчитывается, и побеждает более короткий.
//! Не от всякой порчи `Pattern::winner` перебор краснеет: пока храповик согласен с порченым выбором,
//! он молчит, поэтому выбор сверяется ещё и с эталоном по записи решения
//! (`the_choice_around_test_code_follows_the_stated_rule`).
//!
//! Разрыв `..N` (работа w-pattern-gap) в перебор входит так же: алфавиты `GAPPED` и
//! `BOUNDARY_GAPPED` несут разрывы `..1` и `..2`, слова `;`, `(` и `)` и атомы. Свойство то же, и
//! `production_only` в нём тоже; контроль — прежний текст решения «разрыв не короче прежнего ловит не
//! меньше и ручки не требует» (`pattern_ratchet_controls_tests.rs`): на этих парах он теряет и сдвигает.

use crate::loosen::pattern_knob;
use crate::pattern::Pattern;
use crate::pattern_ratchet_search_tests::{
    explore, occurrences, pattern, tokens, variants, Alphabet, Rng, ALPHABETS, BOUNDARY,
    BOUNDARY_GAPPED, GAPPED, PAIRS, PRODUCTION_PAIRS,
};
use crate::scan::{parse_file, Parsed};

/// Настоящая проверка: пара свободна, если `pattern_knob` ручки не даёт.
fn real(old: &str, new: &str) -> bool {
    pattern_knob(old, new).is_none()
}

/// Прежнее правило, первое: только покрытие (каждый прежний вариант содержит новый).
pub(crate) fn coverage_only(old: &str, new: &str) -> bool {
    match (Pattern::parse(old), Pattern::parse(new)) {
        (Ok(old), Ok(new)) => new.is_part_of(&old),
        _ => false,
    }
}

/// Прежнее правило, второе (снимок 91f452a): покрытие и «добавленный вариант не забирает позицию»,
/// без проверки вариантов, что остались; шаблон из одного варианта с обеих сторон — одно покрытие.
fn added_only_with_single_exemption(old: &str, new: &str) -> bool {
    let (Ok(old), Ok(new)) = (Pattern::parse(old), Pattern::parse(new)) else {
        return false;
    };
    if !new.is_part_of(&old) {
        return false;
    }
    if !old.has_alternatives() && !new.has_alternatives() {
        return true;
    }
    let (old_variants, new_variants) = (old.variants(), new.variants());
    !new_variants
        .iter()
        .filter(|added| !old_variants.contains(added))
        .any(|added| {
            old_variants
                .iter()
                .any(|kept| added.can_take_position_of(kept))
        })
}

fn assert_clean(alphabet: &Alphabet, production: bool) {
    let tally = explore(alphabet, &real, production);
    assert_eq!(
        tally.lost + tally.moved,
        0,
        "alphabet `{}` (production_only {production}): {} free pairs lost {} and moved {}; first: {}",
        alphabet.name,
        tally.free,
        tally.lost,
        tally.moved,
        tally.sample.as_deref().unwrap_or("-")
    );
    // Перебор не пуст: заметная доля пар свободна и заметная — нет.
    let pairs = tally.free + tally.flagged;
    assert!(tally.free * 20 > pairs, "free pairs: {}", tally.free);
    assert!(
        tally.flagged * 20 > pairs,
        "flagged pairs: {}",
        tally.flagged
    );
    // С разрывами перебор их не обходит: заметная доля свободных пар несёт разрыв.
    if !alphabet.gaps.is_empty() {
        assert!(
            tally.free_gapped * 50 > pairs,
            "free pairs with a gap: {}",
            tally.free_gapped
        );
    }
}

fn assert_caught(alphabet: &Alphabet, rule: &dyn Fn(&str, &str) -> bool, name: &str) {
    let tally = explore(alphabet, rule, false);
    assert!(
        tally.lost + tally.moved > 0,
        "the search must catch {name} on alphabet `{}` ({} free pairs)",
        alphabet.name,
        tally.free
    );
}

#[test]
fn a_pair_without_a_knob_loses_and_moves_nothing_on_three_words() {
    assert_clean(&ALPHABETS[0], false);
}

#[test]
fn a_pair_without_a_knob_loses_and_moves_nothing_on_two_words() {
    assert_clean(&ALPHABETS[1], false);
}

/// Перестановка вариантов ничего не стоит (решение 70, храповик): варианты, что есть в обоих
/// шаблонах, друг с другом не сравниваются, как бы они ни перекрывались. Условие «оба есть в обоих»
/// слабее «нет забирающей пары» и само по себе свойства «не теряет и не сдвигает» не проверяет:
/// порча, что его снимает, лишь удорожает храповик, а перебор выше видит только недорогую сторону.
/// Эта проверка видит дорогую.
#[test]
fn a_pair_without_a_knob_loses_and_moves_nothing_on_a_word_and_atoms() {
    assert_clean(&ALPHABETS[2], false);
}

#[test]
fn a_pair_without_a_knob_loses_and_moves_nothing_on_atoms_alone() {
    assert_clean(&ALPHABETS[3], false);
}

#[test]
fn a_permutation_of_the_alternatives_costs_nothing() {
    for alphabet in &ALPHABETS {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);
        let mut overlapping = 0;
        for _ in 0..PAIRS {
            let mut shuffled = variants(&mut rng, alphabet);
            let old = shuffled.join(" | ");
            for at in (1..shuffled.len()).rev() {
                shuffled.swap(at, rng.below(at + 1));
            }
            let new = shuffled.join(" | ");
            assert!(
                real(&old, &new),
                "alphabet `{}`: `{old}` -> `{new}` costs a knob",
                alphabet.name
            );
            let parsed = Pattern::parse(&old).expect("pattern");
            let inside = parsed.variants();
            overlapping += usize::from(
                inside
                    .iter()
                    .any(|a| inside.iter().any(|b| a != b && a.can_take_position_of(b))),
            );
        }
        // Проверка не пуста: у заметной доли перестановок варианты внутри шаблона конфликтуют.
        assert!(
            overlapping * 50 > PAIRS,
            "conflicting orders: {overlapping}"
        );
    }
}

#[test]
fn the_search_catches_a_ratchet_that_only_checks_coverage() {
    for alphabet in &ALPHABETS[..2] {
        assert_caught(alphabet, &coverage_only, "the coverage-only ratchet");
    }
}

#[test]
fn the_search_catches_a_ratchet_that_checks_only_the_added_alternatives() {
    for alphabet in &ALPHABETS[..2] {
        assert_caught(
            alphabet,
            &added_only_with_single_exemption,
            "the added-only ratchet with the single-variant exemption",
        );
    }
}

/// `production_only` (работа w-pattern-string-literal): тексты с тестовым элементом посреди, вхождения
/// как при `production_only`. Вариант может начаться в production-коде и кончиться в тестовом: такой
/// не в счёте, и побеждает более короткий, что целиком вне тестового кода. Добавленный или снятый
/// вариант может сдвинуть вхождение через границу; пара без ручки не теряет и не сдвигает ничего.
#[test]
fn a_pair_without_a_knob_loses_and_moves_nothing_around_test_code() {
    for alphabet in &BOUNDARY {
        assert_clean(alphabet, true);
    }
}

/// Разрыв (работа w-pattern-gap): `..1` и `..2` между элементами, слова `;`, `(` и `)`, атомы. Новый
/// вариант с разрывом всегда стоит ручки, разрыв у прежнего — когда элементы могут встретиться; пара
/// без ручки не теряет и не сдвигает вхождение, и разрыв, упёршийся в `;` или в границу группы, не
/// меняет этого. Половина пар — правка прежнего шаблона (`edited`): иначе пар, что сохраняют вариант
/// с разрывом, почти нет.
#[test]
fn a_pair_without_a_knob_loses_and_moves_nothing_with_gaps_over_words() {
    assert_clean(&GAPPED[0], false);
}

#[test]
fn a_pair_without_a_knob_loses_and_moves_nothing_with_gaps_next_to_semicolons_and_brackets() {
    assert_clean(&GAPPED[1], false);
}

#[test]
fn a_pair_without_a_knob_loses_and_moves_nothing_with_gaps_next_to_atoms() {
    assert_clean(&GAPPED[2], false);
}

/// То же при `production_only`: разрыв ложится через границу тестового кода, токены разрыва тестовые.
#[test]
fn a_pair_without_a_knob_loses_and_moves_nothing_around_test_code_with_gaps() {
    for alphabet in &BOUNDARY_GAPPED {
        assert_clean(alphabet, true);
    }
}

/// Эталон выбора в позиции (решение 70) без `Pattern::winner`: самый длинный из совпавших вариантов,
/// что целиком лежат вне тестового кода, занимает свою длину, поиск идёт за ним.
fn reference(pattern: &Pattern, file: &Parsed<'_>) -> Vec<(usize, usize)> {
    let (mut found, mut at) = (Vec::new(), 0);
    while at < file.toks.len() {
        let longest = (pattern.variants().iter())
            .filter_map(|variant| variant.match_len(&file.toks, at))
            .filter(|&len| (at..at + len).all(|k| !file.is_test(k)))
            .max();
        match longest {
            Some(len) => {
                found.push((at, len));
                at += len;
            }
            None => at += 1,
        }
    }
    found
}

/// Часть токенов `len` с токена `at` — тестовый код, но не все.
fn partly_test(file: &Parsed<'_>, at: usize, len: usize) -> bool {
    let in_tests = (at..at + len).filter(|&k| file.is_test(k)).count();
    0 < in_tests && in_tests < len
}

/// Какой-то вариант шаблона совпал и задевает тестовый код частично.
fn straddles_tests(pattern: &Pattern, file: &Parsed<'_>) -> bool {
    pattern.variants().iter().any(|variant| {
        (0..file.toks.len()).any(|at| {
            variant
                .match_len(&file.toks, at)
                .is_some_and(|len| partly_test(file, at, len))
        })
    })
}

/// Выбор вхождения при тестовом коде равен эталону: любая порча `Pattern::winner`, что меняет выбор
/// рядом с тестовым элементом (фильтр снят у коротких или длинных вариантов, самый длинный выбран до
/// фильтра), краснит этот тест, даже когда храповик в ней сам себе согласен.
#[test]
fn the_choice_around_test_code_follows_the_stated_rule() {
    for alphabet in BOUNDARY.iter().chain(&BOUNDARY_GAPPED) {
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);
        let (mut differs, mut straddles) = (0, 0);
        for _ in 0..PRODUCTION_PAIRS {
            let text = pattern(&mut rng, alphabet);
            let pattern = Pattern::parse(&text).expect("pattern");
            let source = tokens(&mut rng, alphabet, true).join("\n");
            let parsed = parse_file(&source).expect("the text lexes");
            let found = occurrences(&pattern, &parsed, true);
            assert_eq!(
                found,
                reference(&pattern, &parsed),
                "`{text}` on `{}`",
                source.replace('\n', " ")
            );
            differs += usize::from(found != occurrences(&pattern, &parsed, false));
            // Вариант совпал, но задевает тестовый код: он не в счёте.
            straddles += usize::from(straddles_tests(&pattern, &parsed));
        }
        // Проверка не пуста: тестовый код меняет итог, и варианты ложатся через границу.
        assert!(differs > 1_000 && straddles > 200, "{differs} {straddles}");
    }
}
