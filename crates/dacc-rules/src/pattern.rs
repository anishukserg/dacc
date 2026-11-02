//! Шаблон лексем: параметр `pattern` мер, которые ищут конструкцию в коде (решения 68 и 70).
//!
//! Синтаксис шаблона минимален и закрыт: шаблон — текст, который тот же лексер, что и для
//! файлов, превращает в последовательность токенов, где каждый токен — идентификатор или знак.
//! Шаблон — один или несколько вариантов через `|`; вариант — непрерывная последовательность
//! токенов (`variant.rs`).
//!
//! - `Rc`, `std::env::var`, `.unwrap()`, `unsafe fn` — допустимые шаблоны; знак — один
//!   символ, поэтому `::` это два токена `:`;
//! - пробелы, переводы строк и табуляции вне токенов не значат ничего: `std :: env::var` и
//!   `std::env::var` — один шаблон;
//! - вхождение варианта — непрерывная подпоследовательность токенов файла, равных варианту токен в
//!   токен; идентификатор `Rcx` не вхождение шаблона `Rc`, а `env::var` входит и в `std::env::var`;
//! - **варианты**: знак `|` без `\` всегда разделяет варианты, в том числе внутри скобок: групп
//!   нет, поэтому `.unwrap( | .expect(` — два варианта, у каждого своя незакрытая скобка. Знак
//!   `|` как токен кода пишется `\|`: `a \|\| b` ищет `a || b`, а `\|x\|` — параметры замыкания.
//!   `\` с любым другим продолжением или в конце — отказ. Пустой вариант (`a || b`, `|x|`, `a |`)
//!   — отказ, подсказывающий `\|`; одинаковые варианты (`a | a`) — отказ, а не молчаливое
//!   схлопывание: повтор почти наверняка опечатка;
//! - **в позиции побеждает самый длинный вариант**, который совпал и (при `production_only`) целиком
//!   лежит в непроверяемой тестом части файла; если самый длинный задевает тестовый код, а более
//!   короткий нет, засчитывается короткий. Вхождение занимает длину победителя, поиск
//!   продолжается за ним, поэтому вхождения не перекрываются, а результат не зависит от порядка
//!   вариантов: `a b | b c` на `a b c` даёт одно вхождение, `a b`;
//!   Следствие для храповика (`loosen.rs`): вариант нового шаблона, который содержит вариант
//!   прежнего или перекрывается с ним концом и началом, забирает у него вхождение, поэтому такая
//!   замена — не бесплатна, кроме случая, когда оба варианта есть и в прежнем, и в новом шаблоне;
//! - комментарии и литералы в файле токенов с содержимым не дают, поэтому в них вхождений нет;
//!   в самом шаблоне комментарии, литералы, числа и времена жизни недопустимы: их содержимого в
//!   потоке токенов нет, и сопоставить их нечем;
//! - подстановочных знаков нет: `_` — обычный идентификатор; сырой идентификатор `r#type` —
//!   отдельный токен, не равный `type`;
//! - вхождения считаются слева направо и не перекрываются;
//! - атрибут меры `RequiredAttr` — единственный вариант: неэкранированный `|` в нём отказ.
//!
//! Граница честная: шаблон лексический. Он не знает типов и разрешения имён, поэтому
//! `use std::env::var as v; v("X")` его обходит, а локальная переменная `var` ловится шаблоном
//! `var`. Правило, которому это важно, пишет шаблон длинным путём и запрещает сам импорт.

use crate::lexer::{tokenize, Tok, Token};
use crate::scan::Parsed;
use crate::variant::{Sym, Variant};

/// Часть разобранного текста: элемент варианта или разделитель вариантов.
enum Piece {
    Sym(Sym),
    Bar,
}

/// Разобранный шаблон лексем: не пустой список различных вариантов в порядке записи.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pattern {
    variants: Vec<Variant>,
}

impl Pattern {
    /// Разбор шаблона с вариантами; отказ называет причину.
    pub(crate) fn parse(text: &str) -> Result<Pattern, String> {
        Pattern::parse_with(text, "pattern", true)
    }

    /// Разбор текста, который сопоставляется токен в токен, как один вариант: неэкранированный `|`
    /// отказ. `what` называет текст в отказе: «attribute» (мера `RequiredAttr`, `attr.rs`).
    pub(crate) fn parse_single(text: &str, what: &str) -> Result<Pattern, String> {
        Pattern::parse_with(text, what, false)
    }

    fn parse_with(text: &str, what: &str, alternatives: bool) -> Result<Pattern, String> {
        let pieces = Pattern::pieces(text, what)?;
        if pieces.is_empty() {
            return Err(format!(
                "{what} is empty — name at least one identifier or sign"
            ));
        }
        if !alternatives && pieces.iter().any(|piece| matches!(piece, Piece::Bar)) {
            return Err(format!(
                "{what} holds `|` — an {what} takes no alternatives; write `\\|` if the code sign `|` is meant"
            ));
        }
        let mut split: Vec<Vec<Sym>> = vec![Vec::new()];
        for piece in pieces {
            match piece {
                Piece::Sym(sym) => split.last_mut().expect("a first variant").push(sym),
                Piece::Bar => split.push(Vec::new()),
            }
        }
        let total = split.len();
        let mut variants: Vec<Variant> = Vec::with_capacity(total);
        for (at, syms) in split.into_iter().enumerate() {
            if syms.is_empty() {
                return Err(format!(
                    "{what} holds an empty alternative (number {} of {total}) — a `|` without `\\` separates alternatives; write `\\|` for the code sign `|`, for example `a \\|\\| b` for `a || b`",
                    at + 1
                ));
            }
            let variant = Variant::new(syms);
            if variants.contains(&variant) {
                return Err(format!(
                    "{what} lists the alternative `{}` twice — keep one, a repeated alternative is most likely a typo",
                    variant.display()
                ));
            }
            variants.push(variant);
        }
        Ok(Pattern { variants })
    }

    /// Токены текста шаблона: элементы вариантов и разделители. `\|` — элемент (знак кода), голый
    /// `|` — разделитель, `\` с другим продолжением или в конце — отказ.
    fn pieces(text: &str, what: &str) -> Result<Vec<Piece>, String> {
        if text.contains("//") || text.contains("/*") {
            return Err(format!(
                "{what} holds a comment — a comment is not a token and cannot be matched"
            ));
        }
        if text.chars().any(|c| c.is_control() && !c.is_whitespace()) {
            return Err(format!("{what} holds a control character"));
        }
        let toks = tokenize(text).map_err(|e| format!("{what} does not lex: {e}"))?;
        let mut out = Vec::with_capacity(toks.len());
        let mut rest = toks.into_iter();
        while let Some(token) = rest.next() {
            out.push(match token.tok {
                Tok::Ident(name) => Piece::Sym(Sym::Ident(name.to_owned())),
                Tok::Punct('|') => Piece::Bar,
                Tok::Punct('\\') => match rest.next().map(|next| next.tok) {
                    Some(Tok::Punct('|')) => Piece::Sym(Sym::Punct('|')),
                    Some(_) => {
                        return Err(format!(
                            "{what} holds a `\\` that is not followed by `|` — the only escape is `\\|`, the code sign `|`"
                        ))
                    }
                    None => {
                        return Err(format!(
                            "{what} ends with a `\\` — the only escape is `\\|`, the code sign `|`"
                        ))
                    }
                },
                Tok::Punct(c) => Piece::Sym(Sym::Punct(c)),
                Tok::Lit => {
                    return Err(format!(
                        "{what} holds a literal — a literal has no content in the token stream and cannot be matched"
                    ))
                }
                Tok::Lifetime => {
                    return Err(format!(
                        "{what} holds a lifetime — a lifetime has no content in the token stream and cannot be matched"
                    ))
                }
            });
        }
        Ok(out)
    }

    /// Шаблон в каноническом виде для сообщений: варианты через ` | `, внутри варианта нет
    /// пробелов, кроме разделения двух идентификаторов подряд, знак кода `|` — `\|`. Разбор
    /// показанного даёт равный шаблон.
    pub(crate) fn display(&self) -> String {
        let shown: Vec<String> = self.variants.iter().map(Variant::display).collect();
        shown.join(" | ")
    }

    /// Варианты шаблона в порядке записи; нужны тестам, которые сравнивают варианты напрямую.
    #[cfg(test)]
    pub(crate) fn variants(&self) -> &[Variant] {
        &self.variants
    }

    /// У шаблона больше одного варианта.
    pub(crate) fn has_alternatives(&self) -> bool {
        self.variants.len() > 1
    }

    /// Строки (с 1) начал вхождений в токенах файла. `production_only` не ищет в тестовом коде
    /// (по определению лексера); вхождение целиком лежит в искомой части файла и не мостит
    /// вырезанный элемент.
    pub(crate) fn occurrences(&self, file: &Parsed<'_>, production_only: bool) -> Vec<usize> {
        self.spans(file, production_only)
            .into_iter()
            .map(|(first, _)| first)
            .collect()
    }

    /// Строки (с 1) первого и последнего токена каждого вхождения: те же вхождения, что у
    /// [`Pattern::occurrences`], вместе с концом. Вхождение, разбросанное по строкам, занимает
    /// все строки между этими двумя.
    pub(crate) fn spans(&self, file: &Parsed<'_>, production_only: bool) -> Vec<(usize, usize)> {
        let mut lines = Vec::new();
        let mut i = 0;
        while i < file.toks.len() {
            match self.winner(file, i, production_only) {
                Some(len) => {
                    lines.push((file.toks[i].line, file.toks[i + len - 1].end));
                    i += len;
                }
                None => i += 1,
            }
        }
        lines
    }

    /// Длина вхождения с токена `at`: самый длинный из вариантов, что совпали и (при
    /// `production_only`) целиком лежат вне тестового кода. Вариант, задевающий тестовый код, в
    /// счёт не идёт, поэтому более короткий, что не задевает, побеждает.
    fn winner(&self, file: &Parsed<'_>, at: usize, production_only: bool) -> Option<usize> {
        self.variants
            .iter()
            .filter_map(|variant| variant.match_len(&file.toks, at))
            .filter(|&len| !(production_only && (at..at + len).any(|k| file.is_test(k))))
            .max()
    }

    /// Токены `toks` с индекса `at` совпали с каким-либо вариантом. Атрибут меры `RequiredAttr` —
    /// один вариант, и в его проверке это сравнение токен в токен.
    pub(crate) fn matches_at(&self, toks: &[Token<'_>], at: usize) -> bool {
        self.variants
            .iter()
            .any(|variant| variant.match_len(toks, at).is_some())
    }

    /// Шаблон — один целый внутренний атрибут `#![…]` (см. [`Variant::check_inner_attribute`]);
    /// у атрибута вариант один.
    pub(crate) fn check_inner_attribute(&self) -> Result<(), String> {
        match self.variants.as_slice() {
            [only] => only.check_inner_attribute(),
            _ => Err("attribute takes no alternatives — name one whole inner attribute".to_owned()),
        }
    }

    /// Варианты этого (прежнего) шаблона, которых не ловит ни один вариант `newer`: для каждого
    /// из них у `newer` нет варианта, являющегося его непрерывной частью. Пусто — `newer` ловит всё,
    /// что ловил этот шаблон (добавленный вариант и перестановка пустого списка не меняют).
    pub(crate) fn uncovered_by(&self, newer: &Pattern) -> Vec<&Variant> {
        self.variants
            .iter()
            .filter(|old| !newer.variants.iter().any(|new| new.is_part_of(old)))
            .collect()
    }

    /// Пары «вариант нового шаблона, вариант прежнего»: первый может забрать вхождение у второго,
    /// потому что содержит его или перекрывается с ним концом и началом
    /// (`Variant::can_take_position_of`). Пара не берётся, если оба варианта есть и в прежнем, и в
    /// новом шаблоне (равные варианты — частный случай): тогда они уже соседствовали, и их
    /// взаимное положение не изменилось. Остальные пары — сдвиг: добавленный вариант, снятый или
    /// укороченный на месте прежнего, вариант, что остался, но потерял соседа. Шаблон из одного
    /// варианта исключения не имеет: сужение `a a b` до `a a` тоже пара.
    pub(crate) fn position_takers<'n, 'o>(
        &'o self,
        newer: &'n Pattern,
    ) -> Vec<(&'n Variant, &'o Variant)> {
        let mut pairs = Vec::new();
        for taker in &newer.variants {
            for old in &self.variants {
                let both_kept = self.variants.contains(taker) && newer.variants.contains(old);
                if !both_kept && taker.can_take_position_of(old) {
                    pairs.push((taker, old));
                }
            }
        }
        pairs
    }

    /// Этот шаблон ловит всё, что ловит `other`: для каждого варианта `other` есть вариант этого
    /// шаблона — его непрерывная часть. Для шаблонов из одного варианта — токены этого идут подряд
    /// среди токенов `other`.
    pub(crate) fn is_part_of(&self, other: &Pattern) -> bool {
        other.uncovered_by(self).is_empty()
    }
}
