//! Сопоставление ограниченного разрыва `..N` с токенами файла (решение 70, работа w-pattern-gap): от 0 до
//! N токенов любого вида между частями; разрыв не содержит `;` и сбалансирован по скобкам; в позиции
//! вхождение варианта с разрывами самое короткое, между вариантами побеждает самый длинный; вхождения
//! не перекрываются; для `production_only` тестовыми считаются и токены разрыва.

use crate::pattern::Pattern;
use crate::pattern_ratchet_search_tests::occurrences;
use crate::scan::parse_file;

fn pattern(text: &str) -> Pattern {
    Pattern::parse(text).unwrap_or_else(|e| panic!("{text:?}: {e}"))
}

/// Вхождения шаблона в токены, записанные через пробел и поставленные по одному на строку: номер
/// первого токена и число токенов вхождения вместе с разрывами.
fn on(pattern_text: &str, tokens: &str) -> Vec<(usize, usize)> {
    let source = tokens.split(' ').collect::<Vec<_>>().join("\n");
    let parsed = parse_file(&source).expect("the tokens lex");
    occurrences(&pattern(pattern_text), &parsed, false)
}

// --- размер разрыва ---

#[test]
fn a_gap_takes_zero_tokens() {
    assert_eq!(on("a ..3 b", "a b"), [(0, 2)]);
    assert_eq!(on("a ..64 b", "a b"), [(0, 2)]);
}

#[test]
fn a_gap_takes_exactly_n_tokens_and_not_n_plus_one() {
    assert_eq!(on("a ..1 b", "a x b"), [(0, 3)]);
    assert_eq!(on("a ..1 b", "a x y b"), []);
    assert_eq!(on("a ..2 b", "a x y b"), [(0, 4)]);
    assert_eq!(on("a ..2 b", "a x y z b"), []);
    assert_eq!(on("a ..3 b", "a x y z b"), [(0, 5)]);
}

#[test]
fn the_largest_gap_takes_sixty_four_tokens_and_not_sixty_five() {
    let filler = |n: usize| vec!["x"; n].join(" ");
    assert_eq!(on("a ..64 b", &format!("a {} b", filler(64))), [(0, 66)]);
    assert_eq!(on("a ..64 b", &format!("a {} b", filler(65))), []);
}

#[test]
fn every_gap_of_a_variant_counts_its_own_size() {
    assert_eq!(on("a ..1 b ..2 c", "a x b y z c"), [(0, 6)]);
    assert_eq!(on("a ..1 b ..2 c", "a x y b y z c"), []);
    assert_eq!(on("a ..1 b ..2 c", "a x b y z w c"), []);
    assert_eq!(on("a ..1 b ..1 c ..1 d ..1 e", "a b c d e"), [(0, 5)]);
    assert_eq!(
        on("a ..1 b ..1 c ..1 d ..1 e", "a x b x c x d x e"),
        [(0, 9)]
    );
}

// --- конец оператора ---

#[test]
fn a_semicolon_stops_the_gap_at_any_depth() {
    assert_eq!(on("a ..5 b", "a ; b"), []);
    assert_eq!(on("a ..5 b", "a x ; y b"), []);
    assert_eq!(on("a ..9 b", "a ( x ; y ) b"), []);
    assert_eq!(on("a ..9 b", "a { x ; } b"), []);
    assert_eq!(on("a ..9 b", "a ( ( ; ) ) b"), []);
}

#[test]
fn a_semicolon_outside_the_gap_does_not_matter() {
    assert_eq!(on("a ..5 b", "x ; a y b ;"), [(2, 3)]);
    assert_eq!(on("a ..5 b", "; a b ;"), [(1, 2)]);
}

/// Часть шаблона не проверяется на `;`: `;` в части — обычный знак.
#[test]
fn a_semicolon_may_be_a_part_of_the_pattern() {
    assert_eq!(on("a ..3 ;", "a x y ;"), [(0, 4)]);
    assert_eq!(on("a ..3 ; b", "a x ; b"), [(0, 4)]);
    assert_eq!(on("; ..2 ;", "; x ;"), [(0, 3)]);
    // Ближайший `;` и есть конец: дальше разрыв не идёт, но часть может быть самим `;`.
    assert_eq!(on("a ..3 ;", "a x ; y ;"), [(0, 3)]);
}

// --- скобки ---

#[test]
fn a_balanced_group_in_the_gap_counts_all_its_tokens() {
    assert_eq!(on("a ..3 b", "a ( x ) b"), [(0, 5)]);
    assert_eq!(on("a ..2 b", "a ( x ) b"), []);
    assert_eq!(on("a ..3 b", "a { x } b"), [(0, 5)]);
    assert_eq!(on("a ..3 b", "a [ x ] b"), [(0, 5)]);
    assert_eq!(on("a ..6 b", "a [ { ( ) } ] b"), [(0, 8)]);
    assert_eq!(on("a ..5 b", "a [ { ( ) } ] b"), []);
    assert_eq!(on("a ..6 b", "a ( x ) ( y ) b"), [(0, 8)]);
}

/// Разрыв не кончается глубже, чем начался: следующая часть стоит на той же глубине.
#[test]
fn a_gap_that_ends_deeper_than_it_began_does_not_match() {
    assert_eq!(on("a ..3 b", "a ( b )"), []);
    assert_eq!(on("a ..3 b", "a ( ( b ) )"), []);
    // Глубокий `b` пропущен, найден `b` на той же глубине, что и `a`.
    assert_eq!(on("a ..5 b", "a ( x b ) b"), [(0, 6)]);
}

/// Разрыв не закрывает группу, в которой начался.
#[test]
fn a_gap_that_closes_the_group_it_began_in_does_not_match() {
    assert_eq!(on("a ..3 b", "( a ) b"), []);
    assert_eq!(on("a ..3 b", "{ ( a ) } b"), []);
    assert_eq!(on("a ..3 b", "( x a ) b"), []);
}

/// Закрывающая скобка в части — часть шаблона, а не разрыва: часть может закрыть группу.
#[test]
fn a_part_may_close_the_group_the_gap_began_in() {
    assert_eq!(on("( a ..3 )", "( a x y )"), [(0, 5)]);
    assert_eq!(on("( a ..3 )", "( a ( x ) )"), [(0, 6)]);
    assert_eq!(on("( a ..3 )", "( a ( x y ) )"), []);
    assert_eq!(on("f ( a ..3 ) ;", "f ( a x ) ;"), [(0, 6)]);
}

#[test]
fn angle_brackets_are_not_brackets() {
    assert_eq!(on("a ..3 b", "a < x b"), [(0, 4)]);
    assert_eq!(on("a ..3 b", "a x > b"), [(0, 4)]);
    assert_eq!(on("a ..3 b", "a < x > b"), [(0, 5)]);
}

// --- виды токенов в разрыве ---

#[test]
fn strings_literals_and_lifetimes_are_tokens_of_the_gap() {
    assert_eq!(on("a ..1 b", "a \"s\" b"), [(0, 3)]);
    assert_eq!(on("a ..1 b", "a 5 b"), [(0, 3)]);
    assert_eq!(on("a ..1 b", "a 'x b"), [(0, 3)]);
    assert_eq!(on("a ..1 b", "a 'c' b"), [(0, 3)]);
    assert_eq!(on("a ..1 b", "a \"s\" 5 b"), []);
    assert_eq!(on("a ..3 b", "a \"s\" 5 'x b"), [(0, 5)]);
    assert_eq!(on("a ..2 b", "a \"s\" 5 'x b"), []);
}

/// Знаки внутри строки и символа токенов-знаков не дают: `;` и скобка в них разрыв не рвут.
#[test]
fn a_semicolon_or_a_bracket_inside_a_string_or_a_character_is_not_a_sign() {
    assert_eq!(on("a ..1 b", "a \";\" b"), [(0, 3)]);
    assert_eq!(on("a ..1 b", "a \"(\" b"), [(0, 3)]);
    assert_eq!(on("a ..1 b", "a \")\" b"), [(0, 3)]);
    assert_eq!(on("a ..1 b", "a ';' b"), [(0, 3)]);
    assert_eq!(on("a ..1 b", "a '(' b"), [(0, 3)]);
    assert_eq!(on("a ..1 b", "a r\"(\" b"), [(0, 3)]);
}

#[test]
fn a_comment_between_the_parts_is_not_a_token() {
    let parsed = parse_file("a // note ; ( \n b /* ; */ c\n").expect("lexes");
    assert_eq!(pattern("a ..1 b").occurrences(&parsed, false), [1]);
    assert_eq!(pattern("b ..1 c").spans(&parsed, false), [(2, 2)]);
    assert_eq!(pattern("a ..1 c").spans(&parsed, false), [(1, 2)]);
}

// --- вхождение самое короткое ---

#[test]
fn the_occurrence_of_a_gapped_variant_is_the_shortest_one() {
    assert_eq!(on("a ..5 b", "a b x b"), [(0, 2)]);
    assert_eq!(on("a ..5 b", "a x b y b"), [(0, 3)]);
    // Поиск идёт за самым коротким вхождением: второй `b` не вхождение, а за ним — новое.
    assert_eq!(on("a ..5 b", "a x b b a y b"), [(0, 3), (4, 3)]);
    assert_eq!(on("a ..4 b ..4 c", "a b x c b c"), [(0, 4)]);
}

/// Ближайшее продолжение не подошло, а дальнее подходит.
#[test]
fn the_variant_finds_the_farther_continuation_when_the_nearest_one_fails() {
    assert_eq!(on("a ..5 b c", "a b x b c"), [(0, 5)]);
    assert_eq!(on("a ..5 b c", "a b b x b c"), [(0, 6)]);
    assert_eq!(on("a ..3 b ..1 c", "a b x x b y c"), [(0, 7)]);
    assert_eq!(on("a ..5 b ..1 c", "a b x y b c"), [(0, 6)]);
    assert_eq!(on("a ..9 b ..1 c ..1 d", "a b x b x c y d"), [(0, 8)]);
}

#[test]
fn a_farther_continuation_beyond_the_gap_is_not_found() {
    assert_eq!(on("a ..2 b c", "a b x x b c"), []);
}

// --- победитель между вариантами ---

#[test]
fn between_variants_the_longest_occurrence_wins_at_a_position() {
    assert_eq!(on("a ..5 b | a x b y", "a x b y"), [(0, 4)]);
    assert_eq!(on("a ..5 b | a x b y", "a x b z"), [(0, 3)]);
    assert_eq!(on("a ..5 c | a b", "a b c"), [(0, 3)]);
    assert_eq!(on("a ..5 b | a ..5 c d", "a b c d"), [(0, 4)]);
}

#[test]
fn the_order_of_the_variants_does_not_change_the_result() {
    for (left, right) in [
        ("a ..5 b", "a x b y"),
        ("a ..5 c", "a b"),
        ("a ..5 b", "a ..5 c d"),
        ("a ..2 b", "x a"),
    ] {
        for tokens in ["a x b y", "a b c", "a b c d", "x a b", "a x x b"] {
            assert_eq!(
                on(&format!("{left} | {right}"), tokens),
                on(&format!("{right} | {left}"), tokens),
                "`{left}` and `{right}` on `{tokens}`"
            );
        }
    }
}

// --- вхождения не перекрываются ---

#[test]
fn an_occurrence_with_a_gap_covers_its_whole_length_and_occurrences_do_not_overlap() {
    assert_eq!(on("a ..3 b", "a a b b"), [(0, 3)]);
    assert_eq!(on("a ..3 b", "a b a b"), [(0, 2), (2, 2)]);
    assert_eq!(on("a ..3 a", "a a a a a"), [(0, 2), (2, 2)]);
    assert_eq!(on("a ..3 a", "a x a x a"), [(0, 3)]);
}

/// Вхождение занимает строки от первого до последнего токена, с разрывом между ними.
#[test]
fn the_span_of_a_gapped_occurrence_runs_over_all_its_lines() {
    let parsed = parse_file("a\nx\ny\nb\nz\n").expect("lexes");
    assert_eq!(pattern("a ..2 b").spans(&parsed, false), [(1, 4)]);
    assert_eq!(pattern("a ..2 b").occurrences(&parsed, false), [1]);
}

// --- production_only ---

const TEST_IN_THE_GAP: &str = "fn a() {}\n#[cfg(test)]\nfn t() {}\nfn b() {}\n";

/// `a` и `b` — production-код, а между ними тестовый элемент: токены разрыва тестовые, вхождение
/// не засчитывается.
#[test]
fn a_gap_across_test_code_is_not_counted_under_production_only() {
    let parsed = parse_file(TEST_IN_THE_GAP).expect("lexes");
    let gap = pattern("a ..20 b");
    assert_eq!(gap.occurrences(&parsed, false), [1]);
    assert_eq!(gap.occurrences(&parsed, true), []);
}

#[test]
fn a_gap_across_production_code_is_counted_under_production_only() {
    let parsed = parse_file("fn a() {}\nfn c() {}\nfn b() {}\n").expect("lexes");
    let gap = pattern("a ..20 b");
    assert_eq!(gap.occurrences(&parsed, false), [1]);
    assert_eq!(gap.occurrences(&parsed, true), [1]);
}

/// Самый длинный вариант задевает тестовый код, а более короткий нет: считается короткий.
#[test]
fn a_shorter_variant_wins_when_the_gapped_one_touches_test_code() {
    let parsed = parse_file(TEST_IN_THE_GAP).expect("lexes");
    let both = pattern("a ..20 b | a ( )");
    assert_eq!(both.spans(&parsed, false), [(1, 4)]);
    assert_eq!(both.spans(&parsed, true), [(1, 1)]);
}

// --- эталон ---

/// Эталон: все способы расставить части без памяти, самый короткий конец. Не пользуется слоями.
fn naive(
    parts: &[Vec<&str>],
    gaps: &[usize],
    words: &[&str],
    at: usize,
    part: usize,
) -> Option<usize> {
    let fits = (parts[part].iter().enumerate()).all(|(k, want)| words.get(at + k) == Some(want));
    if !fits {
        return None;
    }
    let end = at + parts[part].len();
    if part + 1 == parts.len() {
        return Some(end);
    }
    (0..=gaps[part])
        .filter(|&k| end + k <= words.len() && balanced(&words[end..end + k]))
        .filter_map(|k| naive(parts, gaps, words, end + k, part + 1))
        .min()
}

/// Токены без `;`, и каждая скобка закрыта внутри них, а не снаружи.
fn balanced(words: &[&str]) -> bool {
    let mut depth = 0usize;
    for word in words {
        match *word {
            ";" => return false,
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => match depth.checked_sub(1) {
                Some(rest) => depth = rest,
                None => return false,
            },
            _ => {}
        }
    }
    depth == 0
}

/// Текст со словами, `;` и уравновешенными скобками.
fn random_text(rng: &mut crate::pattern_ratchet_search_tests::Rng) -> Vec<&'static str> {
    let words = ["a", "b", "a", "b", "x", ";"];
    let (mut tokens, mut open) = (Vec::new(), 0usize);
    for _ in 0..4 + rng.below(12) {
        match rng.below(6) {
            0 => {
                tokens.push("(");
                open += 1;
            }
            1 if open > 0 => {
                tokens.push(")");
                open -= 1;
            }
            _ => tokens.push(words[rng.below(words.len())]),
        }
    }
    tokens.extend(std::iter::repeat_n(")", open));
    tokens
}

#[test]
fn the_occurrence_length_equals_the_naive_reference_on_random_variants_and_texts() {
    let mut rng = crate::pattern_ratchet_search_tests::Rng(0xA5A5_1234_9876_4321);
    let (mut matched, mut missed, mut gapped) = (0, 0, 0);
    for _ in 0..6_000 {
        // До четырёх частей по одному-два слова (в том числе `;`, `(`, `)`) и разрывы размером 1–3.
        let count = 1 + rng.below(4);
        let parts: Vec<Vec<&str>> = (0..count)
            .map(|_| {
                (0..=rng.below(2))
                    .map(|_| ["a", "b", "a", "b", "c", ";", "(", ")"][rng.below(8)])
                    .collect()
            })
            .collect();
        let gaps: Vec<usize> = (1..count).map(|_| 1 + rng.below(3)).collect();
        let mut text = parts[0].join(" ");
        for (part, gap) in parts[1..].iter().zip(&gaps) {
            text.push_str(" ..");
            text.push_str(&gap.to_string());
            text.push(' ');
            text.push_str(&part.join(" "));
        }
        let tokens = random_text(&mut rng);
        let compiled = pattern(&text);
        let source = tokens.join("\n");
        let parsed = parse_file(&source).expect("balanced text lexes");
        for at in 0..tokens.len() {
            let got = compiled.variants()[0].match_len(&parsed.toks, at);
            let want = naive(&parts, &gaps, &tokens, at, 0).map(|end| end - at);
            assert_eq!(got, want, "`{text}` at {at} of `{}`", tokens.join(" "));
            matched += usize::from(want.is_some());
            missed += usize::from(want.is_none());
            gapped += usize::from(want.is_some() && count > 1);
        }
    }
    // Эталон не пуст: есть и совпадения, и несовпадения, и совпадения через разрывы.
    assert!(
        matched > 500 && missed > 5_000 && gapped > 200,
        "{matched} {missed} {gapped}"
    );
}

// --- сложность ---

/// Перебор без памяти даёт 64^4 путей на старт; слои по частям — доли секунды.
#[test]
fn the_pathological_pattern_on_a_file_of_one_word_finishes_in_reasonable_time() {
    let started = std::time::Instant::now();
    let source = vec!["a"; 340].join("\n");
    let slow = pattern("a ..64 a ..64 a ..64 a ..64 b");
    assert_eq!(
        slow.occurrences(&parse_file(&source).expect("lexes"), false),
        []
    );
    // С `b` в конце файла: самое длинное вхождение — 4 буквы `a`, четыре разрыва по 64 и `b`, то есть
    // 261 токен; первый старт, что дотягивается до `b`, — токен 80 (строка 81), и он единственный,
    // потому что поиск идёт за вхождением, а `b` один (токен 340, строка 341).
    let with_end = format!("{source}\nb");
    let found = slow.spans(&parse_file(&with_end).expect("lexes"), false);
    assert_eq!(found, [(81, 341)]);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(20),
        "{:?}",
        started.elapsed()
    );
}

/// Те же числа руками на небольшом тексте.
#[test]
fn the_pathological_shape_counts_by_hand_on_small_texts() {
    let text = "a ..1 a ..1 a ..1 a ..1 b";
    assert_eq!(on(text, "a a a a b"), [(0, 5)]);
    assert_eq!(on(text, "a x a x a x a x b"), [(0, 9)]);
    // Шесть `a` и `b`: две `a` берутся с пропуском, `b` на индексе 6 — единственный конец.
    assert_eq!(on(text, "a a a a a a b"), [(0, 7)]);
    // Семь и восемь `a`: самый дальний `b` ещё достижим из нуля (4 + 4 + 1 токенов, 9 самое большее).
    assert_eq!(on(text, "a a a a a a a b"), [(0, 8)]);
    assert_eq!(on(text, "a a a a a a a a b"), [(0, 9)]);
    // Девять `a`: из нуля не достать (нужно 10 токенов), вхождение начинается с первого.
    assert_eq!(on(text, "a a a a a a a a a b"), [(1, 9)]);
}
