//! Генератор и перебор храповика шаблонов (решение 70, работы w-pattern-alternation,
//! w-pattern-string-literal и w-pattern-gap): детерминированные пары случайных шаблонов (прежний и
//! новый, до трёх вариантов по 1–3 элемента: слова, атомы `"x"`, `"xy"`, `"x"*`, `i"X"`, `i"X"*` и
//! разрывы `..1`, `..2` между элементами) и случайные тексты. Свойства и контроли — в
//! `pattern_ratchet_property_tests.rs` и `pattern_ratchet_controls_tests.rs`.
//!
//! Для каждой пары, у которой проверка ручки не даёт, сверяются вхождения на текстах:
//!
//! - вхождений нового шаблона не меньше, чем прежнего;
//! - внутри каждого вхождения прежнего лежит вхождение нового (то есть место не сдвинулось).
//!
//! Первое бережёт счёт долга и закреплений, второе — окно пометки `MarkerNear`: вхождение, что
//! сдвинулось, уносит окно с собой. Строку вхождения берёт `Pattern::spans`, как это делают меры.
//! Каждый токен текста стоит на своей строке, поэтому строка равна номеру токена плюс один.
//!
//! Расширение — это `Alphabet`, `element`, `text_element` и `variant`: новые виды элементов попадают в
//! те же пары, а свойство остаётся тем же. Алфавиты с разрывами несут `;`, `(` и `)` рядом со
//! словами: в шаблонах они стоят где угодно, а в текстах скобки уравновешены (файл иначе не
//! разбирается) и `;` стоит где придётся, так что разрыв упирается в конец оператора и в границу
//! группы. Алфавиты без разрывов и их случайный поток не менялись.

use crate::pattern::Pattern;
use crate::scan::parse_file;

/// Детерминированный xorshift64: без зависимостей, на каждой машине тот же перебор.
pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    pub(crate) fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let n = u64::try_from(n).expect("предел помещается в u64");
        usize::try_from(self.0 % n).expect("остаток меньше предела и помещается в usize")
    }
}

/// Из чего генератор строит варианты и тексты. Меньший алфавит даёт больше перекрытий, больший —
/// больше несовпадений; оба нужны. Слова идут и в шаблоны, и в тексты; атомы — только в шаблоны, а
/// литералы — только в тексты (работа w-pattern-string-literal): атом `"x"*` ловит литерал `"xy"`,
/// `i"X"` — литералы `"x"` и `"X"`, поэтому два разных атома могут поймать один литерал. Разрывы
/// (работа w-pattern-gap) стоят только в шаблонах, между двумя элементами варианта. С `brackets`
/// слова `(` и `)` идут в шаблоны, а в тексты скобки ставит генератор парами.
pub(crate) struct Alphabet {
    pub(crate) name: &'static str,
    pub(crate) words: &'static [&'static str],
    pub(crate) atoms: &'static [&'static str],
    pub(crate) literals: &'static [&'static str],
    pub(crate) gaps: &'static [&'static str],
    pub(crate) brackets: bool,
}

/// Атомы четырёх признаков и литералы, на которых они расходятся: общий корень `x`, больший `xy`,
/// другой регистр `X`, чужой `y`.
const ATOMS: &[&str] = &[r#""x""#, r#""xy""#, r#""x"*"#, r#"i"X""#, r#"i"X"*"#];
const LITERALS: &[&str] = &[r#""x""#, r#""xy""#, r#""X""#, r#""y""#];
const GAPS: &[&str] = &["..1", "..2"];

/// Алфавит без разрывов; литералы текстов — те же, что у атомов, и ни одного без них.
const fn make(
    name: &'static str,
    words: &'static [&'static str],
    atoms: &'static [&'static str],
) -> Alphabet {
    let literals: &'static [&'static str] = if atoms.is_empty() { &[] } else { LITERALS };
    Alphabet {
        name,
        words,
        atoms,
        literals,
        gaps: &[],
        brackets: false,
    }
}

pub(crate) const ALPHABETS: [Alphabet; 4] = [
    make("a b c", &["a", "b", "c"], &[]),
    make("a b", &["a", "b"], &[]),
    make("a and atoms", &["a"], ATOMS),
    make("atoms", &[], ATOMS),
];

/// Алфавиты для текстов с тестовым элементом посреди: слова `;` и `#` стоят и в шаблонах, и в
/// текстах, и в самом тестовом элементе (`#[cfg(test)] use … ;`), поэтому вариант может начаться в
/// production-коде и кончиться в тестовом (`; #`) или наоборот (`; a` с `;` самого элемента).
pub(crate) const BOUNDARY: [Alphabet; 2] = [
    make("a ; #", &["a", ";", "#"], &[]),
    make("a ; # and atoms", &["a", ";", "#"], ATOMS),
];

/// Алфавиты с разрывами (работа w-pattern-gap): слова, слова со `;` и скобками, слово и атомы.
pub(crate) const GAPPED: [Alphabet; 3] = [
    Alphabet {
        gaps: GAPS,
        ..make("a b and gaps", &["a", "b"], &[])
    },
    Alphabet {
        gaps: GAPS,
        brackets: true,
        ..make("a b ; ( ) and gaps", &["a", "b", ";", "(", ")"], &[])
    },
    Alphabet {
        gaps: GAPS,
        ..make("a, atoms and gaps", &["a"], ATOMS)
    },
];

/// Разрывы вместе с тестовым элементом посреди текста: разрыв может лечь через границу тестового кода.
pub(crate) const BOUNDARY_GAPPED: [Alphabet; 1] = [Alphabet {
    gaps: GAPS,
    ..make("a ; # and gaps", &["a", ";", "#"], &[])
}];

/// Форма пар: сколько вариантов в шаблоне и сколько элементов в варианте самое большее, сколько
/// токенов в тексте и сколько текстов на пару.
const MAX_VARIANTS: usize = 3;
const MAX_ELEMENTS: usize = 3;
const MAX_TOKENS: usize = 9;
pub(crate) const TEXTS_PER_PAIR: usize = 8;

/// Пар на алфавит. Столько, чтобы тест шёл около секунды в отладочной сборке и ловил порчи правила.
pub(crate) const PAIRS: usize = 25_000;

/// Половина `PAIRS` и половина `TEXTS_PER_PAIR`: с `production` тексты несут тестовый элемент, и
/// таких пар и текстов вдвое меньше. Записаны числами: деление целых в тестах запрещено.
pub(crate) const PRODUCTION_PAIRS: usize = 12_500;
const PRODUCTION_TEXTS_PER_PAIR: usize = 4;
const _: () =
    assert!(PRODUCTION_PAIRS * 2 == PAIRS && PRODUCTION_TEXTS_PER_PAIR * 2 == TEXTS_PER_PAIR);

/// Один элемент шаблона: слово или атом алфавита.
fn element(rng: &mut Rng, alphabet: &Alphabet) -> String {
    let at = rng.below(alphabet.words.len() + alphabet.atoms.len());
    match alphabet.words.get(at) {
        Some(word) => (*word).to_owned(),
        None => alphabet.atoms[at - alphabet.words.len()].to_owned(),
    }
}

/// Один токен текста: слово или литерал алфавита. Скобки в текст ставит `run`, парами.
fn text_element(rng: &mut Rng, alphabet: &Alphabet) -> String {
    loop {
        let at = rng.below(alphabet.words.len() + alphabet.literals.len());
        let text = match alphabet.words.get(at) {
            Some(word) => *word,
            None => alphabet.literals[at - alphabet.words.len()],
        };
        if !(alphabet.brackets && matches!(text, "(" | ")")) {
            return text.to_owned();
        }
    }
}

/// Вариант: от одного до `MAX_ELEMENTS` элементов, между соседними с шансом треть — разрыв алфавита.
fn variant(rng: &mut Rng, alphabet: &Alphabet) -> String {
    let count = 1 + rng.below(MAX_ELEMENTS);
    let mut parts: Vec<String> = Vec::new();
    for at in 0..count {
        if at > 0 && !alphabet.gaps.is_empty() && rng.below(3) == 0 {
            parts.push(alphabet.gaps[rng.below(alphabet.gaps.len())].to_owned());
        }
        parts.push(element(rng, alphabet));
    }
    parts.join(" ")
}

/// Различные варианты шаблона (повтор разбор отказал бы).
pub(crate) fn variants(rng: &mut Rng, alphabet: &Alphabet) -> Vec<String> {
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

/// Вариант без разрывов в начале и в конце и без двух подряд; `None`, если не осталось элементов.
fn trimmed(variant: &[&str]) -> Option<String> {
    let is_gap = |part: &&str| part.starts_with("..");
    let mut parts: Vec<&str> = Vec::new();
    for part in variant {
        if !(is_gap(part) && parts.last().is_none_or(is_gap)) {
            parts.push(part);
        }
    }
    while parts.last().is_some_and(is_gap) {
        parts.pop();
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// Новый шаблон, выведенный из прежнего одной правкой: добавленный вариант, снятый, перестановка,
/// другой размер разрыва, снятый разрыв, укороченный вариант. Независимая пара шаблонов редко несёт
/// один и тот же вариант с разрывом, а правка даёт как раз такие пары: прежние варианты остаются, и
/// проверка ручки решает, что с ними стало. Только для алфавитов с разрывами (поток остальных
/// не менялся); `None` — правка дала не шаблон.
fn edited(rng: &mut Rng, alphabet: &Alphabet, old: &str) -> Option<String> {
    let mut kept: Vec<String> = old.split(" | ").map(str::to_owned).collect();
    match rng.below(6) {
        0 => kept.push(variant(rng, alphabet)),
        1 if kept.len() > 1 => {
            kept.remove(rng.below(kept.len()));
        }
        2 => {
            for at in (1..kept.len()).rev() {
                kept.swap(at, rng.below(at + 1));
            }
        }
        kind => {
            let at = rng.below(kept.len());
            let text = kept[at].clone();
            let mut words: Vec<&str> = text.split(' ').collect();
            let gaps: Vec<usize> = (0..words.len())
                .filter(|&k| words[k].starts_with(".."))
                .collect();
            match (kind, gaps.first()) {
                (3, Some(&k)) => words[k] = alphabet.gaps[rng.below(alphabet.gaps.len())],
                (4, Some(&k)) => {
                    words.remove(k);
                }
                _ if rng.below(2) == 0 => {
                    words.remove(0);
                }
                _ => {
                    words.pop();
                }
            }
            kept[at] = trimmed(&words).unwrap_or(text);
        }
    }
    let mut out: Vec<String> = Vec::new();
    for text in kept {
        if !out.contains(&text) {
            out.push(text);
        }
    }
    let shaped = out.join(" | ");
    Pattern::parse(&shaped).is_ok().then_some(shaped)
}

/// Начало тестового элемента посреди текста: `production_only` токенов `# [ cfg ( test ) ] use … ;` не
/// видит. Каждый токен, как и все в тексте, стоит на своей строке.
const TEST_ITEM: [&str; 8] = ["#", "[", "cfg", "(", "test", ")", "]", "use"];

/// До `most` токенов подряд; с `brackets` скобки в них парные: открытая закрыта до конца серии.
fn run(rng: &mut Rng, alphabet: &Alphabet, most: usize) -> Vec<String> {
    let (mut out, mut open) = (Vec::new(), 0usize);
    for _ in 0..=rng.below(most) {
        match if alphabet.brackets { rng.below(5) } else { 4 } {
            0 => {
                out.push("(".to_owned());
                open += 1;
            }
            1 if open > 0 => {
                out.push(")".to_owned());
                open -= 1;
            }
            _ => out.push(text_element(rng, alphabet)),
        }
    }
    out.extend(std::iter::repeat_n(")".to_owned(), open));
    out
}

/// Текст: токены по одному на строке. С `with_test` посреди стоит тестовый элемент: его начало, слова
/// внутри и `;`, а по обе стороны от него — слова и литералы.
pub(crate) fn tokens(rng: &mut Rng, alphabet: &Alphabet, with_test: bool) -> Vec<String> {
    if !with_test {
        return run(rng, alphabet, MAX_TOKENS);
    }
    let mut out = run(rng, alphabet, 5);
    out.extend(TEST_ITEM.map(str::to_owned));
    out.extend(run(rng, alphabet, 4));
    out.push(";".to_owned());
    out.extend(run(rng, alphabet, 5));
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
    /// Из них пар, где в прежнем или новом шаблоне есть разрыв.
    pub(crate) free_gapped: usize,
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
    let (pairs, texts_per_pair) = if production {
        (PRODUCTION_PAIRS, PRODUCTION_TEXTS_PER_PAIR)
    } else {
        (PAIRS, TEXTS_PER_PAIR)
    };
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut tally = Tally::default();
    for _ in 0..pairs {
        let (old_text, mut new_text) = (pattern(&mut rng, alphabet), pattern(&mut rng, alphabet));
        // Половина пар с разрывами — правка прежнего шаблона, а не независимый шаблон.
        if !alphabet.gaps.is_empty() && rng.below(2) == 0 {
            new_text = edited(&mut rng, alphabet, &old_text).unwrap_or(new_text);
        }
        let texts: Vec<Vec<String>> = (0..texts_per_pair)
            .map(|_| tokens(&mut rng, alphabet, production))
            .collect();
        if !is_free(&old_text, &new_text) {
            tally.flagged += 1;
            continue;
        }
        tally.free += 1;
        tally.free_gapped += usize::from(old_text.contains("..") || new_text.contains(".."));
        compare(&mut tally, (&old_text, &new_text), &texts, production);
    }
    tally
}

/// Сверка пары шаблонов `(прежний, новый)` на текстах: потерянные и сдвинутые вхождения, первый пример.
fn compare(
    tally: &mut Tally,
    (old_text, new_text): (&str, &str),
    texts: &[Vec<String>],
    production: bool,
) {
    let (old, new) = (
        Pattern::parse(old_text).expect("old pattern"),
        Pattern::parse(new_text).expect("new pattern"),
    );
    for words in texts {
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
