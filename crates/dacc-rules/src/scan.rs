//! Разбор токенов: production-строки, инлайновые тестовые модули, `pub mod` корня (§2).
//!
//! Принцип — консервативность: что не удалось понять, считается production. Исключение под
//! `#[cfg(test)]` никогда не выходит за ограждающую группу скобок, поэтому `cfg(test)` на поле
//! структуры не съедает остаток файла.

use crate::lexer::{lex, Comment, Tok, Token};

/// Итог разбора одного файла.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Analysis {
    /// Физические строки файла.
    pub total: usize,
    /// Строки вне элементов под `#[cfg(test)]`.
    pub production: usize,
    /// Файл начинается внутренним `#![cfg(test)]`.
    pub whole_file_test: bool,
    /// Инлайновые `#[cfg(test)] mod x { … }` вне других тестовых элементов.
    pub inline_test_mods: usize,
    /// Объявления `pub mod` на верхнем уровне файла (без тестовых).
    pub pub_mods: usize,
}

/// Production-строки текста: физические строки минус элементы под `#[cfg(test)]`.
///
/// `cfg(all(test, …))` — тестовый элемент, `cfg(any(test, …))` и `cfg(not(test))` — production.
/// Внутренний `#![cfg(test)]` на верхнем уровне делает тестовым весь файл (результат 0).
///
/// # Errors
///
/// Незакрытый литерал или комментарий и несбалансированные скобки.
pub fn production_lines(text: &str) -> Result<usize, String> {
    analyze(text).map(|a| a.production)
}

/// Тестовый ли файл: каталог `tests` в пути, имя `tests.rs` или `*_tests.rs`, либо файл с
/// внутренним `#![cfg(test)]`. Текст, который не разбирается, тестовым не считается.
#[must_use]
pub fn is_test_file(rel_path: &str, text: &str) -> bool {
    test_path(rel_path) || analyze(text).is_ok_and(|a| a.whole_file_test)
}

/// Тестовый ли файл по одному пути.
pub(crate) fn test_path(rel_path: &str) -> bool {
    let mut parts: Vec<&str> = rel_path.split(['/', '\\']).collect();
    let name = parts.pop().unwrap_or("");
    parts.contains(&"tests") || name == "tests.rs" || name.ends_with("_tests.rs")
}

/// Файл, разобранный целиком: итог разбора, токены, комментарии и пометка токенов тестового кода.
pub(crate) struct Parsed<'a> {
    pub analysis: Analysis,
    /// Токены файла без комментариев; литералы — токены без содержимого.
    pub toks: Vec<Token<'a>>,
    /// Комментарии файла в порядке следования; строка в комментарии — не токен.
    pub comments: Vec<Comment<'a>>,
    /// `skip[i]` — токен `i` внутри элемента под `#[cfg(test)]`; читать через `is_test`.
    pub skip: Vec<bool>,
}

impl Parsed<'_> {
    /// Токен `i` — тестовый код: внутри элемента под `#[cfg(test)]` или в файле с внутренним
    /// `#![cfg(test)]`. Определение то же, по которому считаются production-строки.
    pub(crate) fn is_test(&self, i: usize) -> bool {
        self.analysis.whole_file_test || self.skip.get(i).copied().unwrap_or(false)
    }
}

pub(crate) fn analyze(text: &str) -> Result<Analysis, String> {
    parse_file(text).map(|parsed| parsed.analysis)
}

/// Полный разбор файла: то же, что `analyze`, и токены с пометкой тестового кода.
pub(crate) fn parse_file(text: &str) -> Result<Parsed<'_>, String> {
    let (toks, comments) = lex(text)?;
    let close = match_delims(&toks)?;
    let total = text.lines().count();
    let mut st = Scan {
        t: &toks,
        close: &close,
        skip: vec![false; toks.len()],
        ranges: Vec::new(),
        out: Analysis {
            total,
            production: 0,
            whole_file_test: false,
            inline_test_mods: 0,
            pub_mods: 0,
        },
    };
    st.run();
    st.out.production = st.production_count();
    if st.out.whole_file_test {
        st.out.production = 0;
    }
    let (analysis, skip) = (st.out, st.skip);
    Ok(Parsed {
        analysis,
        toks,
        comments,
        skip,
    })
}

/// Для каждой открывающей скобки — индекс парной закрывающей. Рассогласование — ошибка.
fn match_delims(toks: &[Token<'_>]) -> Result<Vec<usize>, String> {
    let mut close = vec![usize::MAX; toks.len()];
    let mut stack: Vec<usize> = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        match t.tok {
            Tok::Punct('(' | '[' | '{') => stack.push(i),
            Tok::Punct(c @ (')' | ']' | '}')) => {
                let open = stack
                    .pop()
                    .ok_or_else(|| format!("line {}: unbalanced `{c}`", t.line))?;
                let want = match toks[open].tok {
                    Tok::Punct('(') => ')',
                    Tok::Punct('[') => ']',
                    Tok::Punct(_) | Tok::Ident(_) | Tok::Str(_) | Tok::Lit | Tok::Lifetime => '}',
                };
                if want != c {
                    return Err(format!("line {}: mismatched `{c}`", t.line));
                }
                close[open] = i;
            }
            Tok::Punct(_) | Tok::Ident(_) | Tok::Str(_) | Tok::Lit | Tok::Lifetime => {}
        }
    }
    match stack.pop() {
        Some(open) => Err(format!("line {}: unclosed delimiter", toks[open].line)),
        None => Ok(close),
    }
}

struct Scan<'t, 'a> {
    t: &'t [Token<'a>],
    close: &'t [usize],
    /// Токены, вырезанные как тестовые.
    skip: Vec<bool>,
    /// Строки (с 1, включительно) вырезанных элементов.
    ranges: Vec<(usize, usize)>,
    out: Analysis,
}

impl Scan<'_, '_> {
    fn ident(&self, i: usize, name: &str) -> bool {
        matches!(self.t.get(i), Some(Token { tok: Tok::Ident(s), .. }) if *s == name)
    }

    fn punct(&self, i: usize, c: char) -> bool {
        matches!(self.t.get(i), Some(Token { tok: Tok::Punct(p), .. }) if *p == c)
    }

    fn is_open(&self, i: usize) -> bool {
        self.close.get(i).is_some_and(|&c| c != usize::MAX)
    }

    /// Одиночное `:` (не `::`) — признак поля или параметра, а не ключевого слова элемента.
    fn single_colon(&self, i: usize) -> bool {
        self.punct(i, ':') && !self.punct(i + 1, ':')
    }

    /// Продолжается ли единица после внутреннего блока: `else`/`in`/`as` либо
    /// знаки, с которых следующий оператор начаться не может. Знаки-начала
    /// оператора (`*`, `-`, `&`, `|`, `<`, `(`, `[`, `!`) блок заканчивают:
    /// недорезать тестовое допустимо, съесть производственное — нет.
    /// `.` продолжает единицу только как постфикс: `..` и `..=` начинают
    /// оператор-диапазон, поэтому второй `.` её обрывает.
    fn continues_after_block(&self, at: usize) -> bool {
        if self.punct(at, '.') {
            return !self.punct(at + 1, '.');
        }
        self.ident(at, "else")
            || self.ident(at, "in")
            || self.ident(at, "as")
            || matches!(
                self.t.get(at),
                Some(Token {
                    tok: Tok::Punct('?' | '=' | '+' | '/' | '%' | '>' | '^'),
                    ..
                })
            )
    }

    fn run(&mut self) {
        let n = self.t.len();
        let (mut i, mut depth) = (0, 0usize);
        while i < n {
            if let Some(next) = self.attribute_run(i, depth) {
                i = next;
                continue;
            }
            if depth == 0 && self.ident(i, "pub") && self.ident(i + 1, "mod") {
                self.out.pub_mods += 1;
            }
            match self.t[i].tok {
                Tok::Punct('(' | '[' | '{') => depth += 1,
                Tok::Punct(')' | ']' | '}') => depth = depth.saturating_sub(1),
                Tok::Punct(_) | Tok::Ident(_) | Tok::Str(_) | Tok::Lit | Tok::Lifetime => {}
            }
            i += 1;
        }
    }

    /// Атрибут `#[…]` или `#![…]` (или серия внешних) с токена `i`: `None`, если атрибута нет, иначе
    /// индекс, с которого продолжать.
    fn attribute_run(&mut self, i: usize, depth: usize) -> Option<usize> {
        if !self.punct(i, '#') {
            return None;
        }
        let inner = self.punct(i + 1, '!');
        let open = i + 1 + usize::from(inner);
        if !(self.punct(open, '[') && self.is_open(open)) {
            return None;
        }
        let after = self.close[open] + 1;
        if inner {
            if depth == 0 && self.is_cfg_test(open) {
                self.out.whole_file_test = true;
            }
            return Some(after);
        }
        // Серия внешних атрибутов: тестовый среди них делает тестовым весь элемент.
        let (mut end, mut test) = (after, self.is_cfg_test(open));
        while self.punct(end, '#') && self.punct(end + 1, '[') && self.is_open(end + 1) {
            test |= self.is_cfg_test(end + 1);
            end = self.close[end + 1] + 1;
        }
        if !test {
            return Some(end);
        }
        let item_end = self.item_end(end, depth);
        if self.inline_mod_at(end) {
            self.out.inline_test_mods += 1;
        }
        for flag in &mut self.skip[i..item_end] {
            *flag = true;
        }
        self.ranges.push((self.t[i].line, self.t[item_end - 1].end));
        Some(item_end)
    }

    /// `[cfg(<предикат>)]` с открывающей `[` на `open`: предикат заведомо тестовый.
    fn is_cfg_test(&self, open: usize) -> bool {
        let close = self.close[open];
        if !(self.ident(open + 1, "cfg") && self.punct(open + 2, '(')) {
            return false;
        }
        if self.close[open + 2] + 1 != close {
            return false;
        }
        self.test_only(open + 3, close - 1)
    }

    /// Предикат из токенов `[from, to)` заведомо истинен лишь под тестом.
    fn test_only(&self, from: usize, to: usize) -> bool {
        if to == from + 1 && self.ident(from, "test") {
            return true;
        }
        let call = to > from + 2 && self.punct(from + 1, '(') && self.close[from + 1] + 1 == to;
        if !call {
            return false;
        }
        let args = self.split_args(from + 2, to - 1);
        if self.ident(from, "all") {
            args.iter().any(|&(a, b)| self.test_only(a, b))
        } else if self.ident(from, "any") {
            !args.is_empty() && args.iter().all(|&(a, b)| self.test_only(a, b))
        } else {
            false
        }
    }

    /// Непустые аргументы через запятую верхнего уровня в `[from, to)`.
    fn split_args(&self, from: usize, to: usize) -> Vec<(usize, usize)> {
        let (mut args, mut start, mut i) = (Vec::new(), from, from);
        while i < to {
            if self.is_open(i) {
                i = self.close[i];
            } else if self.punct(i, ',') {
                args.extend((i > start).then_some((start, i)));
                start = i + 1;
            }
            i += 1;
        }
        if to > start {
            args.push((start, to));
        }
        args
    }

    /// Токен после `pub` на `at`: за ним может стоять ограничение видимости `(crate)`, `(super)`.
    fn past_pub(&self, at: usize) -> usize {
        let next = at + 1;
        if self.punct(next, '(') && self.is_open(next) {
            self.close[next] + 1
        } else {
            next
        }
    }

    /// Токен после квалификаторов (`pub(..)`, `unsafe`, `async`, `extern "C"`, …).
    fn head(&self, mut j: usize) -> usize {
        loop {
            let named = matches!(
                self.t.get(j + 1),
                Some(Token {
                    tok: Tok::Ident(_),
                    ..
                })
            );
            if self.ident(j, "pub") {
                j = self.past_pub(j);
            } else if ((self.ident(j, "unsafe")
                || self.ident(j, "async")
                || self.ident(j, "default")
                || self.ident(j, "safe"))
                && named)
                || (self.ident(j, "const")
                    && ["fn", "unsafe", "async", "extern"]
                        .iter()
                        .any(|k| self.ident(j + 1, k)))
            {
                j += 1;
            } else if self.ident(j, "extern")
                && matches!(
                    self.t.get(j + 1),
                    Some(Token {
                        tok: Tok::Lit | Tok::Str(_),
                        ..
                    })
                )
                && !self.punct(j + 2, '{')
            {
                j += 2;
            } else {
                return j;
            }
        }
    }

    /// Элемент, начинающийся с `kw`, — инлайновый модуль `mod имя { … }`.
    fn inline_mod_at(&self, start: usize) -> bool {
        let j = self.head(start);
        self.ident(j, "mod")
            && matches!(
                self.t.get(j + 1),
                Some(Token {
                    tok: Tok::Ident(_),
                    ..
                })
            )
            && self.punct(j + 2, '{')
    }

    /// Конец (исключительный) того, к чему применён атрибут; `start` — первый токен элемента.
    fn item_end(&self, start: usize, depth: usize) -> usize {
        let n = self.t.len();
        if start >= n {
            return start;
        }
        let j = self.head(start);
        let kw = match self.t.get(j).map(|t| t.tok) {
            Some(Tok::Ident(s)) if !self.single_colon(j + 1) => s,
            _ => "",
        };
        match kw {
            "fn" | "struct" | "enum" | "union" | "trait" | "impl" | "mod" | "extern" | "macro" => {
                self.scan_item(j, true)
            }
            "const" | "static" | "type" | "use" => self.scan_item(j, false),
            _ if self.punct(j + 1, '!') && !kw.is_empty() => self.macro_end(j),
            // Не элемент (поле, вариант, аргумент, ветка, оператор): на верхнем уровне файла
            // это неизвестная форма — вырезаются лишь сами атрибуты.
            _ if depth == 0 => start,
            _ => self.scan_unit(start),
        }
    }

    /// Элемент до `{…}` (если `braces`) либо до `;`, не выходя за ограждающую группу.
    fn scan_item(&self, from: usize, braces: bool) -> usize {
        let mut i = from;
        while i < self.t.len() {
            if braces && self.punct(i, '{') {
                return self.close[i] + 1;
            }
            if self.punct(i, ';') {
                return i + 1;
            }
            if matches!(self.t[i].tok, Tok::Punct(')' | ']' | '}')) {
                return i;
            }
            i = if self.is_open(i) {
                self.close[i] + 1
            } else {
                i + 1
            };
        }
        self.t.len()
    }

    /// Вызов макроса `name! [ident] group [;]`.
    fn macro_end(&self, name: usize) -> usize {
        let mut j = name + 2;
        if matches!(
            self.t.get(j),
            Some(Token {
                tok: Tok::Ident(_),
                ..
            })
        ) {
            j += 1;
        }
        if !self.is_open(j) {
            return self.scan_item(name, false);
        }
        let end = self.close[j] + 1;
        if !self.punct(j, '{') && self.punct(end, ';') {
            end + 1
        } else {
            end
        }
    }

    /// Единица без ключевого слова: до `,` или `;` верхнего уровня, блока ветки `=> {…}`,
    /// блока выражения-оператора без `;` (if, match, unsafe-блок) либо ограждающей
    /// закрывающей скобки (не включая её).
    fn scan_unit(&self, start: usize) -> usize {
        let mut i = start;
        while i < self.t.len() {
            if self.punct(i, ',') || self.punct(i, ';') {
                return i + 1;
            }
            if matches!(self.t[i].tok, Tok::Punct(')' | ']' | '}')) {
                return i;
            }
            if self.punct(i, '{') {
                match self.block_end(i, start) {
                    Some(end) => return end,
                    None => i = self.close[i] + 1,
                }
            } else if self.is_open(i) {
                i = self.close[i] + 1;
            } else {
                i += 1;
            }
        }
        self.t.len()
    }

    /// Единица, начатая с `start`, со скобкой `{` на `i`: `Some(конец)` — единица кончилась на
    /// этом блоке, `None` — разбор продолжается за блоком.
    fn block_end(&self, i: usize, start: usize) -> Option<usize> {
        let end = self.close[i] + 1;
        let arm = i >= 2 && self.punct(i - 1, '>') && self.punct(i - 2, '=');
        if i == start || arm {
            return Some(if self.punct(end, ',') { end + 1 } else { end });
        }
        // За разделителем (`;` оператора, `,` варианта) единица кончается блоком.
        // Исключение: у if/match/loop/while/for и голого блока `;` не требуется,
        // поэтому одиночная `;` на своей строке — отдельный пустой оператор, и его
        // строка уходит в тестовые. Теряется одна строка и помечается сам токен `;`;
        // других токенов у пустого оператора нет, поэтому production_only задет
        // только для шаблона, совпадающего с самой `;`.
        if self.punct(end, ',') || self.punct(end, ';') {
            return Some(end + 1);
        }
        // Иначе блок либо часть выражения/паттерна (структурный литерал,
        // паттерн, постфикс, бинарный оператор, `else`/`in`/`as`) — разбор
        // продолжается, либо конец выражения-оператора без `;` (if, match,
        // unsafe-блок) — и следующий оператор остаётся производственным.
        (!self.continues_after_block(end)).then_some(end)
    }

    /// Строки файла, не принадлежащие целиком вырезанным элементам. Строка, на которой есть
    /// хоть один невырезанный токен, остаётся production.
    fn production_count(&self) -> usize {
        let last = self.t.iter().map(|t| t.end).max().unwrap_or(0);
        let size = self.out.total.max(last) + 2;
        let mut cut = vec![false; size];
        for &(a, b) in &self.ranges {
            for flag in &mut cut[a..=b] {
                *flag = true;
            }
        }
        for (tok, _) in self
            .t
            .iter()
            .zip(&self.skip)
            .filter(|&(_, &skipped)| !skipped)
        {
            for flag in &mut cut[tok.line..=tok.end] {
                *flag = false;
            }
        }
        (1..=self.out.total).filter(|&l| !cut[l]).count()
    }
}
