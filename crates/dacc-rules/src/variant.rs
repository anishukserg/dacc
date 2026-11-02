//! Вариант шаблона лексем: непрерывная последовательность элементов, которую шаблон ищет в токенах
//! файла (решение 70). Шаблон — один или несколько вариантов (`pattern.rs`).
//!
//! Сегодня элемент варианта — один токен: идентификатор или знак. Следующие формы языка шаблона
//! (строковый литерал, ограниченный разрыв `..N`) добавятся новыми элементами этого же вида, а не
//! новым видом шаблона: про свои элементы вариант наружу отвечает на три вопроса — какой длины
//! вхождение с этого токена ([`Variant::match_len`]), как он выглядит в каноническом тексте
//! ([`Variant::display`]) и чьей непрерывной частью он является ([`Variant::is_part_of`]). Шаблон
//! знает только эти три ответа, поэтому разбор, победитель в позиции и сравнение для храповика
//! новых элементов не заметят.

use crate::lexer::{Tok, Token};

/// Отказ формы: атрибут — не один целый внутренний атрибут.
pub(crate) const SHAPE: &str = "attribute must be one whole inner attribute written `#![…]`, for example `#![forbid(unsafe_code)]`";

/// Элемент варианта: токен шаблона.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Sym {
    Ident(String),
    Punct(char),
}

/// Вариант шаблона. Не пуст: пустой вариант разбор шаблона отказывает.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Variant {
    syms: Vec<Sym>,
}

impl Variant {
    /// Вариант из элементов; пустой список — ошибка вызывающего, разбор не отдаёт его.
    pub(crate) fn new(syms: Vec<Sym>) -> Variant {
        debug_assert!(!syms.is_empty(), "a variant holds at least one element");
        Variant { syms }
    }

    /// Длина вхождения в токенах, если вариант совпадает с токенами `toks` с индекса `at`, равными
    /// ему токен в токен; `None` — вхождения здесь нет. Вариант, что длиннее остатка, не совпадает.
    pub(crate) fn match_len(&self, toks: &[Token<'_>], at: usize) -> Option<usize> {
        let window = toks.get(at..at + self.syms.len())?;
        self.syms
            .iter()
            .zip(window)
            .all(|(sym, token)| match (sym, token.tok) {
                (Sym::Ident(want), Tok::Ident(name)) => want == name,
                (Sym::Punct(want), Tok::Punct(c)) => *want == c,
                _ => false,
            })
            .then_some(self.syms.len())
    }

    /// Вариант в каноническом виде для сообщений: без пробелов, кроме разделения двух
    /// идентификаторов подряд; знак кода `|` пишется `\|`, чтобы разбор показанного дал тот же вариант.
    pub(crate) fn display(&self) -> String {
        let mut out = String::new();
        let mut after_ident = false;
        for sym in &self.syms {
            match sym {
                Sym::Ident(name) => {
                    if after_ident {
                        out.push(' ');
                    }
                    out.push_str(name);
                    after_ident = true;
                }
                Sym::Punct('|') => {
                    out.push_str("\\|");
                    after_ident = false;
                }
                Sym::Punct(c) => {
                    out.push(*c);
                    after_ident = false;
                }
            }
        }
        out
    }

    /// Элементы этого варианта идут подряд среди элементов `other`: тогда каждое вхождение `other`
    /// содержит вхождение этого варианта, и замена `other` на него ничего не ослабляет.
    pub(crate) fn is_part_of(&self, other: &Variant) -> bool {
        other
            .syms
            .windows(self.syms.len())
            .any(|window| window == self.syms.as_slice())
    }

    /// Этот вариант (из нового шаблона) может забрать вхождение у варианта `old` (из прежнего):
    /// в позиции побеждает самый длинный вариант, вхождения не перекрываются, и если один вариант
    /// содержит другой либо конец одного равен началу другого, на подходящем тексте остаётся одно из
    /// двух. Токены двух вхождений в потоке пересекаются только так: одно лежит в другом (тогда
    /// этот вариант содержит `old` строго) или непустой конец одного равен началу другого и короче
    /// обоих. Сравнивает только пару; какие пары сравнивать, решает шаблон
    /// (`Pattern::position_takers`).
    pub(crate) fn can_take_position_of(&self, old: &Variant) -> bool {
        self.contains_strictly(old) || self.ends_where_begins(old) || old.ends_where_begins(self)
    }

    /// Этот вариант длиннее `other` и содержит его непрерывной частью.
    fn contains_strictly(&self, other: &Variant) -> bool {
        self.syms.len() > other.syms.len() && other.is_part_of(self)
    }

    /// Конец этого варианта длины `k` равен началу `other` при `k` меньше длин обоих (при равенстве
    /// длине одного это вхождение в другой, а не перекрытие).
    fn ends_where_begins(&self, other: &Variant) -> bool {
        let limit = self.syms.len().min(other.syms.len());
        (1..limit).any(|k| self.syms[self.syms.len() - k..] == other.syms[..k])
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
                ')' | ']' | '}' => {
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
                }
                _ => {}
            }
        }
        if open.is_empty() {
            Ok(())
        } else {
            Err("attribute has unbalanced brackets — the `[` after `#!` is never closed".to_owned())
        }
    }
}
