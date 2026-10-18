//! Шаблон лексем: параметр `pattern` мер, которые ищут конструкцию в коде (решение 68).
//!
//! Синтаксис шаблона минимален и закрыт: шаблон — текст, который тот же лексер, что и для
//! файлов, превращает в последовательность токенов, где каждый токен — идентификатор или знак.
//!
//! - `Rc`, `std::env::var`, `.unwrap()`, `unsafe fn` — допустимые шаблоны; знак — один
//!   символ, поэтому `::` это два токена `:`;
//! - пробелы, переводы строк и табуляции вне токенов не значат ничего: `std :: env::var` и
//!   `std::env::var` — один шаблон;
//! - вхождение — непрерывная подпоследовательность токенов файла, равных шаблону токен в токен;
//!   идентификатор `Rcx` не вхождение шаблона `Rc`, а `env::var` входит и в `std::env::var`;
//! - комментарии и литералы в файле токенов с содержимым не дают, поэтому в них вхождений нет;
//!   в самом шаблоне комментарии, литералы, числа и времена жизни недопустимы: их содержимого в
//!   потоке токенов нет, и сопоставить их нечем;
//! - подстановочных знаков нет: `_` — обычный идентификатор; сырой идентификатор `r#type` —
//!   отдельный токен, не равный `type`;
//! - вхождения считаются слева направо и не перекрываются.
//!
//! Граница честная: шаблон лексический. Он не знает типов и разрешения имён, поэтому
//! `use std::env::var as v; v("X")` его обходит, а локальная переменная `var` ловится шаблоном
//! `var`. Правило, которому это важно, пишет шаблон длинным путём и запрещает сам импорт.

use crate::lexer::{tokenize, Tok};
use crate::scan::Parsed;

/// Токен шаблона.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Sym {
    Ident(String),
    Punct(char),
}

/// Разобранный шаблон лексем.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pattern {
    syms: Vec<Sym>,
}

impl Pattern {
    /// Разбор шаблона; отказ называет причину.
    pub(crate) fn parse(text: &str) -> Result<Pattern, String> {
        if text.contains("//") || text.contains("/*") {
            return Err(
                "pattern holds a comment — a comment is not a token and cannot be matched"
                    .to_owned(),
            );
        }
        if text.chars().any(|c| c.is_control() && !c.is_whitespace()) {
            return Err("pattern holds a control character".to_owned());
        }
        let toks = tokenize(text).map_err(|e| format!("pattern does not lex: {e}"))?;
        let mut syms = Vec::with_capacity(toks.len());
        for token in toks {
            syms.push(match token.tok {
                Tok::Ident(name) => Sym::Ident(name.to_owned()),
                Tok::Punct(c) => Sym::Punct(c),
                Tok::Lit => {
                    return Err(
                        "pattern holds a literal — a literal has no content in the token stream and cannot be matched"
                            .to_owned(),
                    )
                }
                Tok::Lifetime => {
                    return Err(
                        "pattern holds a lifetime — a lifetime has no content in the token stream and cannot be matched"
                            .to_owned(),
                    )
                }
            });
        }
        if syms.is_empty() {
            return Err("pattern is empty — name at least one identifier or sign".to_owned());
        }
        Ok(Pattern { syms })
    }

    /// Шаблон в каноническом виде для сообщений: без пробелов, кроме разделения двух
    /// идентификаторов подряд.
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
                Sym::Punct(c) => {
                    out.push(*c);
                    after_ident = false;
                }
            }
        }
        out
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
        let n = self.syms.len();
        let mut lines = Vec::new();
        let mut i = 0;
        while i + n <= file.toks.len() {
            let found = self.syms.iter().enumerate().all(|(k, sym)| {
                let token = &file.toks[i + k];
                let same = match (sym, token.tok) {
                    (Sym::Ident(want), Tok::Ident(name)) => want == name,
                    (Sym::Punct(want), Tok::Punct(c)) => *want == c,
                    _ => false,
                };
                same && !(production_only && file.is_test(i + k))
            });
            if found {
                lines.push((file.toks[i].line, file.toks[i + n - 1].end));
                i += n;
            } else {
                i += 1;
            }
        }
        lines
    }

    /// Токены этого шаблона идут подряд среди токенов `other`: тогда каждое вхождение `other`
    /// содержит вхождение этого шаблона, и замена `other` на него ничего не ослабляет.
    pub(crate) fn is_part_of(&self, other: &Pattern) -> bool {
        other
            .syms
            .windows(self.syms.len())
            .any(|window| window == self.syms.as_slice())
    }
}
