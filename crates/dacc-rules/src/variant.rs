//! Вариант шаблона лексем: последовательность элементов, которую шаблон ищет в токенах файла
//! (решение 70). Шаблон — один или несколько вариантов (`pattern.rs`).
//!
//! Элемент варианта — один токен: идентификатор, знак или атом (значение строкового литерала,
//! `atom.rs`) — либо ограниченный разрыв `..N` (`gap.rs`) между двумя такими пробегами. Про свои
//! элементы вариант наружу отвечает на четыре вопроса — какой длины вхождение с этого токена
//! ([`Variant::match_len`]), как он выглядит в каноническом тексте ([`Variant::display`]), чьей
//! непрерывной частью он является ([`Variant::is_part_of`]) и может ли он забрать позицию у другого
//! ([`Variant::can_take_position_of`]). Шаблон знает только эти ответы, поэтому разбор, победитель
//! в позиции и сравнение для храповика новых элементов не заметят.
//!
//! Сравнение элементов — не равенство. Слова и знаки равны или нет, но два разных атома могут поймать
//! один литерал (`"a"*` и `"ab"`, `i"A"` и `"a"`), а один атом может ловить не меньше другого. Поэтому
//! покрытие (`is_part_of`) требует от каждого элемента нового «ловит не меньше» элемента прежнего, а
//! захват позиции — «могут совпасть на одном токене». Разрыв покрывает только разрыв с тем же N:
//! более длинный ловит не меньше, но забирает позицию (`a ..1 b` и `a ..2 b` на `a x a b`), а
//! захват позиции для вариантов с разрывом читается шире (`can_take_position_of`).

use crate::atom::Atom;
use crate::gap;
use crate::lexer::{Tok, Token};

/// Отказ формы: атрибут — не один целый внутренний атрибут.
pub(crate) const SHAPE: &str = "attribute must be one whole inner attribute written `#![…]`, for example `#![forbid(unsafe_code)]`";

/// Элемент варианта: токен шаблона.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Sym {
    Ident(String),
    Punct(char),
    /// Атом: значение строкового литерала (решение 70).
    Atom(Atom),
    /// Ограниченный разрыв `..N`: от 0 до N токенов между двумя частями варианта (решение 70).
    Gap(usize),
}

impl Sym {
    /// Элемент совпадает с токеном: слово и знак — равенством, атом — значением строки (строка без
    /// значения не совпадает ни с чем). Разрыв с токеном не сопоставляется: он не токен.
    pub(crate) fn matches(&self, token: &Token<'_>) -> bool {
        match (self, token.tok) {
            (Sym::Ident(want), Tok::Ident(name)) => want == name,
            (Sym::Punct(want), Tok::Punct(c)) => *want == c,
            (Sym::Atom(atom), Tok::Str(s)) => s.value().is_some_and(|v| atom.matches(&v)),
            _ => false,
        }
    }
}

/// Новый элемент ловит не меньше прежнего: слова и знаки — равны, атомы — по решению 70, разрыв —
/// только такой же (более длинный ловит не меньше, но забирает позицию).
fn catches_at_least(new: &Sym, old: &Sym) -> bool {
    match (new, old) {
        (Sym::Atom(new), Sym::Atom(old)) => new.catches_at_least(old),
        (new, old) => new == old,
    }
}

/// Два элемента могут поймать один и тот же токен: слова и знаки — равны, атомы — если найдётся
/// литерал, который ловят оба.
fn may_coincide(left: &Sym, right: &Sym) -> bool {
    match (left, right) {
        (Sym::Atom(left), Sym::Atom(right)) => left.may_coincide(right),
        (left, right) => left == right,
    }
}

/// С элемента `at` идут одна решётка или больше и затем атом: `x#"a"` читается как сырая строка с
/// префиксом, которого у неё не бывает.
fn hashes_then_atom(syms: &[Sym], at: usize) -> bool {
    let run = syms[at..]
        .iter()
        .take_while(|sym| matches!(sym, Sym::Punct('#')))
        .count();
    run > 0 && matches!(syms.get(at + run), Some(Sym::Atom(_)))
}

/// Между соседними элементами нужен пробел, иначе показанное разберётся в другое:
///
/// - идентификатор рядом с идентификатором или атомом — слитное слово либо префикс `i`/`r`, а атом
///   рядом с атомом или словом — просто читается хуже;
/// - атом и знак кода `*` — суффикс «по началу»;
/// - `r`, `b`, `br`, `c`, `cr` перед `#` или `'` — сырая строка и байтовый символ; любое слово перед
///   решётками и атомом — сырая строка с префиксом, которого у неё не бывает;
/// - `//` и `/*` — комментарий; `'` рядом с чем-либо, кроме другого `'`, — символ или время жизни;
/// - `#!` в начале не при `[` — строка-шебанг, которую лексер пропускает;
/// - разрыв `..N` — с обеих сторон: рядом с точкой он стал бы тремя точками, и число рядом со словом
///   читалось бы хуже.
fn needs_space(syms: &[Sym], at: usize) -> bool {
    let (prev, next) = (&syms[at - 1], &syms[at]);
    match (prev, next) {
        (Sym::Punct('\''), Sym::Punct('\'')) => false,
        (Sym::Gap(_) | Sym::Punct('\''), _)
        | (_, Sym::Gap(_))
        | (Sym::Ident(_), Sym::Ident(_) | Sym::Atom(_))
        | (Sym::Atom(_), Sym::Ident(_) | Sym::Atom(_) | Sym::Punct('*'))
        | (Sym::Punct('/'), Sym::Punct('/' | '*')) => true,
        (Sym::Ident(name), Sym::Punct('#' | '\'')) => {
            matches!(name.as_str(), "r" | "b" | "br" | "c" | "cr") || hashes_then_atom(syms, at)
        }
        (Sym::Punct('#'), Sym::Punct('!')) => {
            at == 1 && !matches!(syms.get(2), Some(Sym::Punct('[')))
        }
        _ => false,
    }
}

/// Вариант шаблона. Не пуст: пустой вариант разбор шаблона отказывает.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Variant {
    syms: Vec<Sym>,
    /// Среди элементов есть разрыв.
    gapped: bool,
}

impl Variant {
    /// Вариант из элементов; пустой список — ошибка вызывающего, разбор не отдаёт его.
    pub(crate) fn new(syms: Vec<Sym>) -> Variant {
        debug_assert!(!syms.is_empty(), "a variant holds at least one element");
        let gapped = syms.iter().any(|sym| matches!(sym, Sym::Gap(_)));
        Variant { syms, gapped }
    }

    /// Места разрывов допустимы (`gap::check_places`); `which` — номер варианта и их число, если
    /// вариантов несколько. Вариант без разрывов допустим всегда.
    pub(crate) fn check_gaps(
        &self,
        what: &str,
        which: Option<(usize, usize)>,
    ) -> Result<(), String> {
        gap::check_places(&self.syms, what, which)
    }

    /// Элементы варианта; нужны тестам, которые сравнивают элементы прежним способом.
    #[cfg(test)]
    pub(crate) fn syms(&self) -> &[Sym] {
        &self.syms
    }

    /// Длина вхождения в токенах, если вариант совпадает с токенами `toks` с индекса `at` токен в токен
    /// (слово и знак — равенством, атом — значением строки: строка без значения не совпадает ни с
    /// чем); `None` — вхождения здесь нет. Вариант, что длиннее остатка, не совпадает. У варианта с
    /// разрывами вхождение самое короткое из возможных (`gap::match_len`) и включает разрывы.
    pub(crate) fn match_len(&self, toks: &[Token<'_>], at: usize) -> Option<usize> {
        if self.gapped {
            return gap::match_len(&self.syms, toks, at);
        }
        let window = toks.get(at..at + self.syms.len())?;
        (self
            .syms
            .iter()
            .zip(window)
            .all(|(sym, token)| sym.matches(token)))
        .then_some(self.syms.len())
    }

    /// Вариант в каноническом виде для сообщений: без пробелов, кроме тех, без которых показанное
    /// разберётся в другое (`needs_space`: два идентификатора подряд, идентификатор и атом, атом и
    /// знак `*`) и тех, что стоят вокруг разрыва; знак кода `|` пишется `\|`, атом — как
    /// `Atom::display`, разрыв — `..N`. Разбор показанного даёт тот же вариант.
    pub(crate) fn display(&self) -> String {
        let mut out = String::new();
        for (at, sym) in self.syms.iter().enumerate() {
            if at > 0 && needs_space(&self.syms, at) {
                out.push(' ');
            }
            match sym {
                Sym::Ident(name) => out.push_str(name),
                Sym::Punct('|') => out.push_str("\\|"),
                Sym::Punct(c) => out.push(*c),
                Sym::Atom(atom) => out.push_str(&atom.display()),
                Sym::Gap(size) => {
                    out.push_str("..");
                    out.push_str(&size.to_string());
                }
            }
        }
        out
    }

    /// Элементы этого варианта идут подряд среди элементов `other`, и каждый ловит не меньше
    /// соответствующего элемента `other`: тогда каждое вхождение `other` содержит вхождение этого
    /// варианта, и замена `other` на него ничего не ослабляет. Слова и знаки ловят не меньше, только
    /// если равны; атом — по `Atom::catches_at_least`.
    pub(crate) fn is_part_of(&self, other: &Variant) -> bool {
        other.syms.windows(self.syms.len()).any(|window| {
            self.syms
                .iter()
                .zip(window)
                .all(|(new, old)| catches_at_least(new, old))
        })
    }

    /// Этот вариант (из нового шаблона) может забрать вхождение у варианта `old` (из прежнего):
    /// в позиции побеждает самый длинный вариант, вхождения не перекрываются, и если один вариант
    /// содержит другой либо конец одного совпадает с началом другого, на подходящем тексте остаётся одно
    /// из двух. Токены двух вхождений в потоке пересекаются только так: одно лежит в другом (тогда
    /// этот вариант содержит `old` строго) или непустой конец одного совпадает с началом другого и
    /// короче обоих. «Совпадает» — не равенство, а «могут поймать один токен» (`may_coincide`): атомы
    /// `"a"*` и `"ab"` не равны, но ловят один литерал. Сравнивает только пару; какие пары
    /// сравнивать, решает шаблон (`Pattern::position_takers`).
    ///
    /// Разрыв делает вхождение переменной длины, и «токены двух вхождений пересекаются только так»
    /// для него не верно: вариант с разрывом может проглотить вхождение другого целиком, даже без
    /// общих токенов (`a` -> `a | x ..5 y` на `x a y`), а более длинный разрыв забирает позицию у
    /// более короткого. Поэтому у нового варианта с разрывом ответ всегда «может»; если разрыв только у
    /// прежнего, ответ «может», когда какой-то элемент нового может совпасть с каким-то элементом
    /// прежнего: без общего элемента вхождение нового лежит либо целиком в разрыве вхождения прежнего,
    /// где оно ничего не отнимает, либо вне него. Условие широкое и намеренно: лишняя ручка допустима,
    /// пропуск нет.
    pub(crate) fn can_take_position_of(&self, old: &Variant) -> bool {
        if self.gapped {
            return true;
        }
        if old.gapped {
            return self
                .syms
                .iter()
                .any(|mine| old.syms.iter().any(|theirs| may_coincide(mine, theirs)));
        }
        self.contains_strictly(old) || self.ends_where_begins(old) || old.ends_where_begins(self)
    }

    /// Этот вариант длиннее `other` и содержит непрерывную часть, элементы которой могут совпасть с
    /// элементами `other`.
    fn contains_strictly(&self, other: &Variant) -> bool {
        self.syms.len() > other.syms.len()
            && self.syms.windows(other.syms.len()).any(|window| {
                window
                    .iter()
                    .zip(&other.syms)
                    .all(|(mine, theirs)| may_coincide(mine, theirs))
            })
    }

    /// Конец этого варианта длины `k` может совпасть с началом `other` при `k` меньше длин обоих (при
    /// равенстве длине одного это вхождение в другой, а не перекрытие).
    fn ends_where_begins(&self, other: &Variant) -> bool {
        let limit = self.syms.len().min(other.syms.len());
        (1..limit).any(|k| {
            self.syms[self.syms.len() - k..]
                .iter()
                .zip(&other.syms[..k])
                .all(|(end, start)| may_coincide(end, start))
        })
    }

    /// Вариант — один целый внутренний атрибут `#![…]`: начинается с `#`, `!`, `[`, скобки
    /// сбалансированы, `[` закрывается на последнем токене и между скобками есть что-то. Отказ
    /// называет причину.
    pub(crate) fn check_inner_attribute(&self) -> Result<(), String> {
        let sign = |at: usize, c: char| matches!(self.syms.get(at), Some(Sym::Punct(p)) if *p == c);
        if !(sign(0, '#') && sign(1, '!') && sign(2, '[')) {
            return Err(SHAPE.to_owned());
        }
        let mut open: Vec<char> = Vec::new();
        for (at, sym) in self.syms.iter().enumerate() {
            let Sym::Punct(c) = sym else { continue };
            match c {
                '(' | '[' | '{' => open.push(*c),
                ')' | ']' | '}' => self.close_bracket(&mut open, *c, at)?,
                _ => {}
            }
        }
        if open.is_empty() {
            Ok(())
        } else {
            Err("attribute has unbalanced brackets — the `[` after `#!` is never closed".to_owned())
        }
    }

    /// Закрывающая скобка `c` на месте `at` внутреннего атрибута: она парна последней открытой, а
    /// если закрыла внешнюю, то стоит на последнем токене и не прямо за `#![`.
    fn close_bracket(&self, open: &mut Vec<char>, c: char, at: usize) -> Result<(), String> {
        let want = match c {
            ')' => '(',
            ']' => '[',
            _ => '{',
        };
        if open.pop() != Some(want) {
            return Err(format!(
                "attribute has unbalanced or mismatched brackets at `{c}` — close every `(`, `[` and `{{`"
            ));
        }
        if open.is_empty() && at + 1 != self.syms.len() {
            return Err("attribute must be exactly one attribute — tokens follow its closing `]`; write one rule per attribute".to_owned());
        }
        if open.is_empty() && at == 3 {
            return Err("attribute names nothing between `[` and `]` — write the lint or the attribute, for example `#![forbid(unsafe_code)]`".to_owned());
        }
        Ok(())
    }
}
