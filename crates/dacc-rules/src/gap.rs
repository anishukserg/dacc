//! Ограниченный разрыв `..N` шаблона лексем (решение 70, работа w-pattern-gap): запись, место в
//! варианте и сопоставление с токенами файла.
//!
//! **Запись.** Две точки и сразу десятичное число, `..N`: только цифры, без ведущего нуля, N от 1 до
//! 64. `..0`, `..65`, `..08`, `..0x8`, `..8u8`, `..8.5`, `..1_0` и `...8` — отказ с названной причиной.
//! Без смежности (`. . 8`, `.. 8`) `..` по-прежнему знаки кода, а число — отказ как литерал; `a .. b`
//! без числа — знаки кода. Лексер отдаёт `8u8` и `8.5` одним токеном-литералом, поэтому число читается
//! по тексту токена, а не по значению.
//!
//! **Место.** Разрыв стоит только между двумя частями варианта (часть — непрерывный пробег прочих
//! элементов): в начале и в конце варианта, два разрыва подряд и больше четырёх разрывов в одном
//! варианте — отказ.
//!
//! **Смысл.** Между соседними частями от 0 до N токенов любого вида (идентификатор, знак, строка,
//! литерал, время жизни). Токены разрыва не содержат `;` ни на какой глубине и сбалансированы по
//! `( )`, `[ ]`, `{ }`: разрыв не закрывает группу, в которой начался, и следующая часть начинается
//! на той же глубине. Угловые скобки не скобки. У варианта с разрывами вхождение в позиции — самое
//! короткое из возможных: ближайшее продолжение, что не подошло, не мешает найти дальнее.
//!
//! **Сложность.** Для каждой части считается множество концов, достижимых из начала вхождения, а не
//! перебираются пути: шаблон `a ..64 a ..64 a ..64 a ..64 b` на файле из одних `a` стоил бы 64⁴ путей
//! на каждый старт, а со слоями — несколько тысяч шагов на старт.

use crate::lexer::{Tok, Token};
use crate::variant::Sym;

/// Наибольший размер разрыва.
pub(crate) const MAX_SIZE: usize = 64;

/// Наибольшее число разрывов в одном варианте.
pub(crate) const MAX_GAPS: usize = 4;

/// Разрыв, что начинается с точки `toks[at]`: `Ok(Some(N))`, если это две точки и число вплотную, и
/// после него надо пропустить ещё два токена; `Ok(None)` — это знак кода; отказ называет причину.
/// `text` — текст шаблона, по которому лексер дал смещения токенов.
pub(crate) fn read(
    text: &str,
    toks: &[Token<'_>],
    at: usize,
    what: &str,
) -> Result<Option<usize>, String> {
    let touches = |from: usize, tok: &Token<'_>| tok.start == toks[from].stop;
    let mut dots = 1;
    while toks
        .get(at + dots)
        .is_some_and(|t| matches!(t.tok, Tok::Punct('.')) && touches(at + dots - 1, t))
    {
        dots += 1;
    }
    let spelled = toks
        .get(at + dots)
        .filter(|t| matches!(t.tok, Tok::Lit) && touches(at + dots - 1, t))
        .map(|t| {
            text.get(t.start..t.stop).ok_or_else(|| {
                format!("{what} holds a token whose offsets are not on character boundaries")
            })
        })
        .transpose()?;
    let number = spelled.filter(|digits| digits.starts_with(|c: char| c.is_ascii_digit()));
    match (dots, number) {
        (_, None) | (1, _) => Ok(None),
        (2, Some(digits)) => size(digits, what).map(Some),
        (_, Some(_)) => Err(format!(
            "{what} holds {dots} dots right before a number — a gap is exactly two dots and the number, `..N`, for example `..8`; for the code signs `...` and a number write them apart"
        )),
    }
}

/// Размер разрыва из текста числа: только цифры, без ведущего нуля, от 1 до [`MAX_SIZE`].
fn size(digits: &str, what: &str) -> Result<usize, String> {
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!(
            "{what} holds the gap size `{digits}` that is not a plain decimal number — write `..N` with N from 1 to {MAX_SIZE} as digits only, with no suffix, underscore, point or radix prefix, for example `..8`"
        ));
    }
    if digits.len() > 1 && digits.starts_with('0') {
        return Err(format!(
            "{what} holds the gap size `{digits}` with a leading zero — write `..N` with N from 1 to {MAX_SIZE} as plain digits, for example `..8`"
        ));
    }
    match digits.parse::<usize>() {
        Ok(n) if (1..=MAX_SIZE).contains(&n) => Ok(n),
        _ => Err(format!(
            "{what} holds the gap size `{digits}` out of range — N is from 1 to {MAX_SIZE}, for example `..8`; for no tokens between two parts write the parts side by side, for more than {MAX_SIZE} the pattern needs another shape"
        )),
    }
}

/// Подсказка к отказу «литерал в шаблоне»: число стоит после двух точек, но не вплотную к ним.
pub(crate) fn spelling_hint(toks: &[Token<'_>], number: usize) -> &'static str {
    let dots = number >= 2
        && matches!(toks[number - 1].tok, Tok::Punct('.'))
        && matches!(toks[number - 2].tok, Tok::Punct('.'));
    if dots {
        " — a gap is written `..N` with the number right after the two dots and no space, for example `..8`"
    } else {
        ""
    }
}

/// Места разрывов в варианте допустимы. `which` — «номер варианта из скольких», если их несколько.
pub(crate) fn check_places(
    syms: &[Sym],
    what: &str,
    which: Option<(usize, usize)>,
) -> Result<(), String> {
    let at = which.map_or(String::new(), |(number, total)| {
        format!(" (alternative number {number} of {total})")
    });
    let shown = |sym: &Sym| match sym {
        Sym::Gap(size) => Some(format!("..{size}")),
        Sym::Ident(_) | Sym::Punct(_) | Sym::Atom(_) => None,
    };
    if let Some(gap) = syms.first().and_then(shown) {
        return Err(format!(
            "{what} holds a gap `{gap}` at the start of an alternative{at} — a gap stands between two parts of an alternative, and there is nothing to skip before the first part"
        ));
    }
    if let Some(gap) = syms.last().and_then(shown) {
        return Err(format!(
            "{what} holds a gap `{gap}` at the end of an alternative{at} — a gap stands between two parts of an alternative, and there is nothing to skip after the last part"
        ));
    }
    if let Some(pair) = syms
        .windows(2)
        .find_map(|w| Some((shown(&w[0])?, shown(&w[1])?)))
    {
        return Err(format!(
            "{what} holds two gaps in a row, `{}` and `{}`{at} — write one gap with the size you mean",
            pair.0, pair.1
        ));
    }
    let count = syms.iter().filter(|sym| matches!(sym, Sym::Gap(_))).count();
    if count > MAX_GAPS {
        return Err(format!(
            "{what} holds {count} gaps in one alternative{at} — at most {MAX_GAPS}; split the pattern into alternatives or ask for fewer skips"
        ));
    }
    Ok(())
}

/// Часть `part` (элементы без разрывов) совпадает с токенами с индекса `at`.
fn part_at(part: &[Sym], toks: &[Token<'_>], at: usize) -> bool {
    toks.get(at..at + part.len()).is_some_and(|window| {
        part.iter()
            .zip(window)
            .all(|(sym, token)| sym.matches(token))
    })
}

/// Длина самого короткого вхождения варианта `syms` (с разрывами) с токена `at`, если оно есть.
pub(crate) fn match_len(syms: &[Sym], toks: &[Token<'_>], at: usize) -> Option<usize> {
    let mut parts = syms.split(|sym| matches!(sym, Sym::Gap(_)));
    let mut sizes = syms.iter().filter_map(|sym| match sym {
        Sym::Gap(size) => Some(*size),
        Sym::Ident(_) | Sym::Punct(_) | Sym::Atom(_) => None,
    });
    let first = parts.next()?;
    if !part_at(first, toks, at) {
        return None;
    }
    let mut ends = vec![at + first.len()];
    for part in parts {
        ends = reach(&ends, sizes.next()?, part, toks);
        if ends.is_empty() {
            return None;
        }
    }
    ends.first().map(|end| end - at)
}

/// Концы части `part` для всех способов поставить её после разрыва не больше `size` токенов от любого
/// из концов `ends` (по возрастанию, без повторов); результат тоже по возрастанию и без повторов.
fn reach(ends: &[usize], size: usize, part: &[Sym], toks: &[Token<'_>]) -> Vec<usize> {
    let base = ends[0];
    let mut seen = vec![false; ends[ends.len() - 1] + size - base + 1];
    for &end in ends {
        let mut depth = 0usize;
        for start in end..=end + size {
            if depth == 0 && !seen[start - base] && part_at(part, toks, start) {
                seen[start - base] = true;
            }
            // Токен `start` войдёт в разрыв, если часть начнётся позже него.
            match toks.get(start).map(|token| token.tok) {
                None | Some(Tok::Punct(';')) => break,
                Some(Tok::Punct('(' | '[' | '{')) => depth += 1,
                Some(Tok::Punct(')' | ']' | '}')) => match depth.checked_sub(1) {
                    Some(rest) => depth = rest,
                    None => break,
                },
                _ => {}
            }
        }
    }
    (0..seen.len())
        .filter(|&k| seen[k])
        .map(|k| base + k + part.len())
        .collect()
}
