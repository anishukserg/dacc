//! Свойство храповика шаблонов, проверенное перебором (решение 70, работа w-pattern-alternation).
//!
//! Доказательство здесь не математический вывод, а перебор: детерминированный генератор строит
//! пары случайных шаблонов (прежний и новый, до трёх вариантов по 1–3 слова) и для каждой пары, у
//! которой настоящий `pattern_knob` ручки не даёт, сверяет вхождения на случайных текстах. Свойство:
//!
//! - вхождений нового шаблона не меньше, чем прежнего;
//! - внутри каждого вхождения прежнего лежит вхождение нового (то есть место не сдвинулось).
//!
//! Первое бережёт счёт долга и закреплений, второе — окно пометки `MarkerNear`: вхождение, что
//! сдвинулось, уносит окно с собой. Строку вхождения берёт `Pattern::spans`, как это делают меры.
//! Каждый токен текста стоит на своей строке, поэтому строка равна номеру токена плюс один.
//!
//! Тест держит обе стороны. Пары без ручки не теряют и не сдвигают ничего (`…_loses_nothing…`), а
//! прежние правила храповика — только покрытие и «только добавленные варианты» — на тех же парах
//! теряют и сдвигают (`the_search_catches_…`): перебор способен покраснеть, и пустое «ноль потерь» не
//! обманывает. Следующие работы (строковые литералы, разрыв `..N`) расширяют `element` и `Alphabet`:
//! новые виды элементов шаблона и текста попадают в те же пары, а свойство остаётся тем же.

use crate::loosen::pattern_knob;
use crate::pattern::Pattern;
use crate::scan::parse_file;

/// Детерминированный xorshift64: без зависимостей, на каждой машине тот же перебор.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Из чего генератор строит варианты и тексты. Меньший алфавит даёт больше перекрытий, больший —
/// больше несовпадений; оба нужны.
struct Alphabet {
    name: &'static str,
    words: &'static [&'static str],
}

const ALPHABETS: [Alphabet; 2] = [
    Alphabet {
        name: "a b c",
        words: &["a", "b", "c"],
    },
    Alphabet {
        name: "a b",
        words: &["a", "b"],
    },
];

/// Форма пар: сколько вариантов в шаблоне и сколько элементов в варианте самое большее, сколько
/// токенов в тексте и сколько текстов на пару.
const MAX_VARIANTS: usize = 3;
const MAX_ELEMENTS: usize = 3;
const MAX_TOKENS: usize = 9;
const TEXTS_PER_PAIR: usize = 8;

/// Пар на алфавит. Столько, чтобы тест шёл около секунды в отладочной сборке и ловил порчи правила.
const PAIRS: usize = 25_000;

/// Один элемент: слово алфавита. Единственное место, где генератор знает, из чего состоят
/// варианты и тексты; строковый литерал и разрыв `..N` добавляются здесь и в `Alphabet`.
fn element(rng: &mut Rng, alphabet: &Alphabet) -> String {
    alphabet.words[rng.below(alphabet.words.len())].to_owned()
}

fn variant(rng: &mut Rng, alphabet: &Alphabet) -> String {
    let count = 1 + rng.below(MAX_ELEMENTS);
    let parts: Vec<String> = (0..count).map(|_| element(rng, alphabet)).collect();
    parts.join(" ")
}

/// Различные варианты шаблона (повтор разбор отказал бы).
fn variants(rng: &mut Rng, alphabet: &Alphabet) -> Vec<String> {
    let wanted = 1 + rng.below(MAX_VARIANTS);
    let mut out: Vec<String> = Vec::new();
    for _ in 0..wanted {
        let next = variant(rng, alphabet);
        if !out.contains(&next) {
            out.push(next);
        }
    }
    out
}

fn pattern(rng: &mut Rng, alphabet: &Alphabet) -> String {
    variants(rng, alphabet).join(" | ")
}

/// Текст: токены по одному на строке.
fn tokens(rng: &mut Rng, alphabet: &Alphabet) -> Vec<String> {
    let count = 1 + rng.below(MAX_TOKENS);
    (0..count).map(|_| element(rng, alphabet)).collect()
}

/// Вхождения шаблона в разобранный текст: номер первого токена и число токенов.
fn occurrences(pattern: &Pattern, text: &crate::scan::Parsed<'_>) -> Vec<(usize, usize)> {
    pattern
        .spans(text, false)
        .into_iter()
        .map(|(first, last)| (first - 1, last - first + 1))
        .collect()
}

/// Итог перебора одной проверки.
#[derive(Default)]
struct Tally {
    /// Пар, которым проверка ручки не дала.
    free: usize,
    /// Пар, которым дала.
    flagged: usize,
    /// Текстов, где вхождений нового меньше, чем прежнего.
    lost: usize,
    /// Вхождений прежнего, внутри которых нет вхождения нового.
    moved: usize,
    /// Первый пример нарушения.
    sample: Option<String>,
}

/// Перебор: у каждой пары, которой `is_free` ручки не даёт, сверяются вхождения на случайных текстах.
fn explore(alphabet: &Alphabet, is_free: &dyn Fn(&str, &str) -> bool) -> Tally {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut tally = Tally::default();
    for _ in 0..PAIRS {
        let (old_text, new_text) = (pattern(&mut rng, alphabet), pattern(&mut rng, alphabet));
        let texts: Vec<Vec<String>> = (0..TEXTS_PER_PAIR)
            .map(|_| tokens(&mut rng, alphabet))
            .collect();
        if !is_free(&old_text, &new_text) {
            tally.flagged += 1;
            continue;
        }
        tally.free += 1;
        let (old, new) = (
            Pattern::parse(&old_text).expect("old pattern"),
            Pattern::parse(&new_text).expect("new pattern"),
        );
        for words in &texts {
            let source = words.join("\n");
            let parsed = parse_file(&source).expect("the text lexes");
            let (before, after) = (occurrences(&old, &parsed), occurrences(&new, &parsed));
            let mut note = |kind: &str| {
                tally.sample.get_or_insert_with(|| {
                    format!(
                        "{kind} `{old_text}` -> `{new_text}` on `{}`: {before:?} -> {after:?}",
                        words.join(" ")
                    )
                });
            };
            if after.len() < before.len() {
                tally.lost += 1;
                note("LOST");
            }
            for &(start, len) in &before {
                let inside = after
                    .iter()
                    .any(|&(s, l)| s >= start && s + l <= start + len);
                if !inside {
                    tally.moved += 1;
                    note("MOVED");
                }
            }
        }
    }
    tally
}

/// Настоящая проверка: пара свободна, если `pattern_knob` ручки не даёт.
fn real(old: &str, new: &str) -> bool {
    pattern_knob(old, new).is_none()
}

/// Прежнее правило, первое: только покрытие (каждый прежний вариант содержит новый).
fn coverage_only(old: &str, new: &str) -> bool {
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

fn assert_clean(alphabet: &Alphabet) {
    let tally = explore(alphabet, &real);
    assert_eq!(
        tally.lost + tally.moved,
        0,
        "alphabet `{}`: {} free pairs lost {} and moved {}; first: {}",
        alphabet.name,
        tally.free,
        tally.lost,
        tally.moved,
        tally.sample.as_deref().unwrap_or("-")
    );
    // Перебор не пуст: заметная доля пар свободна и заметная — нет.
    assert!(tally.free > PAIRS / 20, "free pairs: {}", tally.free);
    assert!(
        tally.flagged > PAIRS / 20,
        "flagged pairs: {}",
        tally.flagged
    );
}

fn assert_caught(alphabet: &Alphabet, rule: &dyn Fn(&str, &str) -> bool, name: &str) {
    let tally = explore(alphabet, rule);
    assert!(
        tally.lost + tally.moved > 0,
        "the search must catch {name} on alphabet `{}` ({} free pairs)",
        alphabet.name,
        tally.free
    );
}

#[test]
fn a_pair_without_a_knob_loses_and_moves_nothing_on_three_words() {
    assert_clean(&ALPHABETS[0]);
}

#[test]
fn a_pair_without_a_knob_loses_and_moves_nothing_on_two_words() {
    assert_clean(&ALPHABETS[1]);
}

/// Перестановка вариантов ничего не стоит (решение 70, храповик): варианты, что есть в обоих
/// шаблонах, друг с другом не сравниваются, как бы они ни перекрывались. Условие «оба есть в обоих»
/// слабее «нет забирающей пары» и само по себе свойства «не теряет и не сдвигает» не проверяет:
/// порча, что его снимает, лишь удорожает храповик, а перебор выше видит только недорогую сторону.
/// Эта проверка видит дорогую.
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
            overlapping > PAIRS / 50,
            "conflicting orders: {overlapping}"
        );
    }
}

#[test]
fn the_search_catches_a_ratchet_that_only_checks_coverage() {
    for alphabet in &ALPHABETS {
        assert_caught(alphabet, &coverage_only, "the coverage-only ratchet");
    }
}

#[test]
fn the_search_catches_a_ratchet_that_checks_only_the_added_alternatives() {
    for alphabet in &ALPHABETS {
        assert_caught(
            alphabet,
            &added_only_with_single_exemption,
            "the added-only ratchet with the single-variant exemption",
        );
    }
}
