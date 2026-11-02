//! Свойство храповика шаблонов, проверенное перебором (решение 70, работы w-pattern-alternation и
//! w-pattern-string-literal).
//!
//! Доказательство здесь не математический вывод, а перебор: детерминированный генератор строит
//! пары случайных шаблонов (прежний и новый, до трёх вариантов по 1–3 элемента: слов, а в двух
//! алфавитах ещё и атомов `"x"`, `"xy"`, `"x"*`, `i"X"`, `i"X"*`) и для каждой пары, у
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
//! обманывает. Для атомов то же: захват позиции по равенству элементов (как до атомов) и покрытие по
//! «могут совпасть» вместо «ловит не меньше» на атомных алфавитах теряют и сдвигают. Токены текста —
//! слова и литералы `"x"`, `"xy"`, `"X"`, `"y"`, по одному на строке. Контроли (`the_search_catches_…`)
//! вынесены в `pattern_ratchet_controls_tests.rs`.
//!
//! `production_only` больше не граница перебора. Тексты с тестовым элементом посреди (`#[cfg(test)]
//! use … ;`, токены которого мера не видит) и вхождения как при `production_only` проверены на
//! алфавитах `BOUNDARY`, где слова `;` и `#` стоят и в шаблонах, и в самом элементе: вариант ложится
//! через границу production-кода и тестового (`; #`, `; a`), не засчитывается, и побеждает более
//! короткий. Не от всякой порчи `Pattern::winner` перебор краснеет: пока храповик согласен с порченым
//! выбором, он молчит, поэтому выбор сверяется ещё и с эталоном по записи решения
//! (`the_choice_around_test_code_follows_the_stated_rule`). Следующая работа (разрыв `..N`)
//! расширяет `element`, `text_element` и `Alphabet` так же: новые виды элементов попадают в те же
//! пары, а свойство остаётся тем же.

use crate::loosen::pattern_knob;
use crate::pattern::Pattern;
use crate::scan::{parse_file, Parsed};

/// Детерминированный xorshift64: без зависимостей, на каждой машине тот же перебор.
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Из чего генератор строит варианты и тексты. Меньший алфавит даёт больше перекрытий, больший —
/// больше несовпадений; оба нужны. Слова идут и в шаблоны, и в тексты; атомы — только в шаблоны, а
/// литералы — только в тексты (работа w-pattern-string-literal): атом `"x"*` ловит литерал `"xy"`,
/// `i"X"` — литералы `"x"` и `"X"`, поэтому два разных атома могут поймать один литерал.
pub(crate) struct Alphabet {
    pub(crate) name: &'static str,
    words: &'static [&'static str],
    atoms: &'static [&'static str],
    literals: &'static [&'static str],
}

/// Атомы четырёх признаков и литералы, на которых они расходятся: общий корень `x`, больший `xy`,
/// другой регистр `X`, чужой `y`.
const ATOMS: &[&str] = &[r#""x""#, r#""xy""#, r#""x"*"#, r#"i"X""#, r#"i"X"*"#];
const LITERALS: &[&str] = &[r#""x""#, r#""xy""#, r#""X""#, r#""y""#];

pub(crate) const ALPHABETS: [Alphabet; 4] = [
    Alphabet {
        name: "a b c",
        words: &["a", "b", "c"],
        atoms: &[],
        literals: &[],
    },
    Alphabet {
        name: "a b",
        words: &["a", "b"],
        atoms: &[],
        literals: &[],
    },
    Alphabet {
        name: "a and atoms",
        words: &["a"],
        atoms: ATOMS,
        literals: LITERALS,
    },
    Alphabet {
        name: "atoms",
        words: &[],
        atoms: ATOMS,
        literals: LITERALS,
    },
];

/// Алфавиты для текстов с тестовым элементом посреди: слова `;` и `#` стоят и в шаблонах, и в
/// текстах, и в самом тестовом элементе (`#[cfg(test)] use … ;`), поэтому вариант может начаться в
/// production-коде и кончиться в тестовом (`; #`) или наоборот (`; a` с `;` самого элемента).
pub(crate) const BOUNDARY: [Alphabet; 2] = [
    Alphabet {
        name: "a ; #",
        words: &["a", ";", "#"],
        atoms: &[],
        literals: &[],
    },
    Alphabet {
        name: "a ; # and atoms",
        words: &["a", ";", "#"],
        atoms: ATOMS,
        literals: LITERALS,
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

/// Один элемент шаблона: слово или атом алфавита. Здесь и в `text_element` генератор знает, из чего
/// состоят варианты и тексты; разрыв `..N` добавится здесь и в `Alphabet`.
fn element(rng: &mut Rng, alphabet: &Alphabet) -> String {
    let at = rng.below(alphabet.words.len() + alphabet.atoms.len());
    match alphabet.words.get(at) {
        Some(word) => (*word).to_owned(),
        None => alphabet.atoms[at - alphabet.words.len()].to_owned(),
    }
}

/// Один токен текста: слово или литерал алфавита.
fn text_element(rng: &mut Rng, alphabet: &Alphabet) -> String {
    let at = rng.below(alphabet.words.len() + alphabet.literals.len());
    match alphabet.words.get(at) {
        Some(word) => (*word).to_owned(),
        None => alphabet.literals[at - alphabet.words.len()].to_owned(),
    }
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

pub(crate) fn pattern(rng: &mut Rng, alphabet: &Alphabet) -> String {
    variants(rng, alphabet).join(" | ")
}

/// Начало тестового элемента посреди текста: `production_only` токенов `# [ cfg ( test ) ] use … ;` не
/// видит. Каждый токен, как и все в тексте, стоит на своей строке.
const TEST_ITEM: [&str; 8] = ["#", "[", "cfg", "(", "test", ")", "]", "use"];

/// Текст: токены по одному на строке. С `with_test` посреди стоит тестовый элемент: его начало, слова
/// внутри и `;`, а по обе стороны от него — слова и литералы.
pub(crate) fn tokens(rng: &mut Rng, alphabet: &Alphabet, with_test: bool) -> Vec<String> {
    let run = |rng: &mut Rng, most: usize| -> Vec<String> {
        (0..1 + rng.below(most))
            .map(|_| text_element(rng, alphabet))
            .collect()
    };
    if !with_test {
        return run(rng, MAX_TOKENS);
    }
    let mut out = run(rng, 5);
    out.extend(TEST_ITEM.map(str::to_owned));
    out.extend(run(rng, 4));
    out.push(";".to_owned());
    out.extend(run(rng, 5));
    out
}

/// Вхождения шаблона в разобранный текст: номер первого токена и число токенов.
pub(crate) fn occurrences(
    pattern: &Pattern,
    text: &crate::scan::Parsed<'_>,
    production_only: bool,
) -> Vec<(usize, usize)> {
    pattern
        .spans(text, production_only)
        .into_iter()
        .map(|(first, last)| (first - 1, last - first + 1))
        .collect()
}

/// Итог перебора одной проверки.
#[derive(Default)]
pub(crate) struct Tally {
    /// Пар, которым проверка ручки не дала.
    pub(crate) free: usize,
    /// Пар, которым дала.
    pub(crate) flagged: usize,
    /// Текстов, где вхождений нового меньше, чем прежнего.
    pub(crate) lost: usize,
    /// Вхождений прежнего, внутри которых нет вхождения нового.
    pub(crate) moved: usize,
    /// Первый пример нарушения.
    pub(crate) sample: Option<String>,
}

/// Перебор: у каждой пары, которой `is_free` ручки не даёт, сверяются вхождения на случайных текстах.
/// С `production` тексты несут тестовый элемент посреди, а вхождения ищутся как при `production_only`;
/// таких пар и текстов вдвое меньше, чтобы тест шёл те же пару секунд.
pub(crate) fn explore(
    alphabet: &Alphabet,
    is_free: &dyn Fn(&str, &str) -> bool,
    production: bool,
) -> Tally {
    let (pairs, texts_per_pair) = match production {
        true => (PAIRS / 2, TEXTS_PER_PAIR / 2),
        false => (PAIRS, TEXTS_PER_PAIR),
    };
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut tally = Tally::default();
    for _ in 0..pairs {
        let (old_text, new_text) = (pattern(&mut rng, alphabet), pattern(&mut rng, alphabet));
        let texts: Vec<Vec<String>> = (0..texts_per_pair)
            .map(|_| tokens(&mut rng, alphabet, production))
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
            let (before, after) = (
                occurrences(&old, &parsed, production),
                occurrences(&new, &parsed, production),
            );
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
    assert!(tally.free > pairs / 20, "free pairs: {}", tally.free);
    assert!(
        tally.flagged > pairs / 20,
        "flagged pairs: {}",
        tally.flagged
    );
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
            overlapping > PAIRS / 50,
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

/// Выбор вхождения при тестовом коде равен эталону: любая порча `Pattern::winner`, что меняет выбор
/// рядом с тестовым элементом (фильтр снят у коротких или длинных вариантов, самый длинный выбран до
/// фильтра), краснит этот тест, даже когда храповик в ней сам себе согласен.
#[test]
fn the_choice_around_test_code_follows_the_stated_rule() {
    for alphabet in &BOUNDARY {
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);
        let (mut differs, mut straddles) = (0, 0);
        for _ in 0..PAIRS / 2 {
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
            straddles += usize::from(pattern.variants().iter().any(|variant| {
                (0..parsed.toks.len()).any(|at| {
                    variant.match_len(&parsed.toks, at).is_some_and(|len| {
                        let test = (at..at + len).filter(|&k| parsed.is_test(k)).count();
                        0 < test && test < len
                    })
                })
            }));
        }
        // Проверка не пуста: тестовый код меняет итог, и варианты ложатся через границу.
        assert!(differs > 1_000 && straddles > 200, "{differs} {straddles}");
    }
}
