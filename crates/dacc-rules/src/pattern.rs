//! Шаблон лексем: параметр `pattern` мер, которые ищут конструкцию в коде (решения 68 и 70).
//!
//! Синтаксис шаблона минимален и закрыт: шаблон — текст, который тот же лексер, что и для
//! файлов, превращает в последовательность токенов, где каждый токен — идентификатор, знак или
//! строка в кавычках (атом). Шаблон — один или несколько вариантов через `|`; вариант — части из
//! непрерывных последовательностей токенов, между которыми может стоять ограниченный разрыв
//! (`variant.rs`, `gap.rs`).
//!
//! - `Rc`, `std::env::var`, `.unwrap()`, `unsafe fn` — допустимые шаблоны; знак — один
//!   символ, поэтому `::` это два токена `:`;
//! - пробелы, переводы строк и табуляции вне токенов не значат ничего: `std :: env::var` и
//!   `std::env::var` — один шаблон;
//! - вхождение варианта — непрерывная подпоследовательность токенов файла, равных варианту токен в
//!   токен; идентификатор `Rcx` не вхождение шаблона `Rc`, а `env::var` входит и в `std::env::var`;
//! - **атом** — строка в кавычках, которая сопоставляется со значением строкового литерала файла
//!   (обычного и сырого), а не с идентификатором (`atom.rs`). `"text"` — значение равно тексту;
//!   `r"text"` и `r#"text"#` — тот же атом с тем же значением; `"text"*` — значение начинается с
//!   текста, звёздочка **сразу** за закрывающей кавычкой; `i"text"` — буквы ASCII без учёта регистра,
//!   буква `i` **сразу** перед открывающей кавычкой; `i"text"*` — оба. С пробелом это другое: `"a" *`
//!   — атом и знак кода `*`, `i "a"` — идентификатор `i` и атом. Значение атома — раскрытое, как его
//!   видит компилятор (`\n \r \t \\ \0 \" \' \xNN \u{…}`, продолжение строки), и сравнивается с раскрытым
//!   значением строки файла: `"a\tb"` равен строке с настоящей табуляцией, `r"a\tb"` ей не равен.
//!   `|` внутри атома — часть значения, а не разделитель вариантов: `"a|b"` — один атом.
//!   Отказ с названной причиной: другой идентификатор вплотную перед кавычкой (`x"a"`, `ir"a"`:
//!   префикс сырого атома не бывает, у него только суффикс `*`); байтовая и C-строка, символ, число
//!   (у них в файле нет значения); неверная экранировка; `""*`, `i""` и `i""*` (первый ловит любую
//!   строку, два других не отличаются от `""`); `"a" | r"a"` (значение одно — вариант повторён).
//!   Литерал в файле, который не атом, не сопоставляется ни с чем: шаблон `foo ( )` не ловит
//!   `foo("x")`. Строка файла с неверной экранировкой не сопоставляется ни с чем и не останавливает
//!   разбор файла. Значение строки в атрибуте (`#[doc = "a"]`) — такой же литерал кода;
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
//!   замена — не бесплатна, кроме случая, когда оба варианта есть и в прежнем, и в новом шаблоне.
//!   С атомами «содержит» и «перекрывается» читаются как «могут поймать один литерал»: `"a"*` и
//!   `"ab"` — не равны, но ловят оба `"ab"`;
//! - **ограниченный разрыв** `..N` — между двумя частями варианта допускается от 0 до N токенов
//!   любого вида (идентификатор, знак, строка, литерал, время жизни): `load ( ) ..12 . ok ( )` ищет
//!   вызов и `.ok()` в одном операторе, `assert ! ( ..32 . is_ok ( ) ) ;` — слабую проверку. Запись —
//!   две точки и сразу десятичное число, N от 1 до 64, без ведущего нуля, суффикса, `_` и точки;
//!   `..0`, `..65`, `..08`, `..0x8`, `..8u8`, `..8.5`, `..1_0` и `...8` — отказ с названной причиной;
//!   без смежности (`. . 8`, `.. 8`) `..` по-прежнему знаки кода, а число отказ как литерал, и
//!   `a .. b` без числа — знаки кода. Разрыв стоит только между двумя частями: в начале и в конце
//!   варианта, два разрыва подряд и больше четырёх в одном варианте — отказ. Токены разрыва не
//!   содержат `;` ни на какой глубине и сбалансированы по `( )`, `[ ]`, `{ }`: разрыв не закрывает
//!   группу, в которой начался, и следующая часть начинается на той же глубине (угловые скобки не
//!   скобки; часть шаблона, напротив, закрывающую скобку может нести). Вхождение варианта с
//!   разрывами в позиции — самое короткое из возможных: ближайшее продолжение, что не подошло, не
//!   мешает найти дальнее (`a ..5 b c` на `a b x b c`); между вариантами по-прежнему побеждает
//!   самый длинный. Вхождение занимает всю длину с разрывами, поэтому вхождения не перекрываются, а
//!   для `production_only` тестовыми считаются и токены разрыва. Показан разрыв через пробелы
//!   (`a ..3 b`). Следствие для храповика: любое изменение разрыва — ручка `pattern changed`, ведь
//!   более длинный разрыв ловит не меньше, но забирает у прежнего позицию (`a ..1 b` и `a ..2 b` на
//!   `a x a b`); новый вариант с разрывом может проглотить вхождение прежнего целиком;
//! - комментарии в файле токенов не дают, поэтому в них вхождений нет; в самом шаблоне комментарий
//!   недопустим, и его ищет лексер, а не подстрока: `"http://x"` — атом, `a // b` — отказ. Числа,
//!   символы, байтовые и C-строки и времена жизни в шаблоне недопустимы: сопоставить нечем;
//! - подстановочных знаков нет: `_` — обычный идентификатор; сырой идентификатор `r#type` —
//!   отдельный токен, не равный `type`;
//! - вхождения считаются слева направо и не перекрываются;
//! - атрибут меры `RequiredAttr` — единственный вариант без атомов и разрывов: неэкранированный `|`,
//!   строка и число в нём отказ.
//!
//! Граница честная: шаблон лексический. Он не знает типов и разрешения имён, поэтому
//! `use std::env::var as v; v("X")` его обходит, а локальная переменная `var` ловится шаблоном
//! `var`. Правило, которому это важно, пишет шаблон длинным путём и запрещает сам импорт. Атом видит
//! значение литерала целиком, а не его часть: строки `"SELECT … pg_catalog.x"` по началу
//! `"pg_catalog."*` не поймать, а `format!("PILOT_A_{}", k)` — это литерал `"PILOT_A_{}"`, а не
//! имя ключа.

use crate::atom::Atom;
use crate::gap;
use crate::lexer::{lex, Tok, Token};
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

    /// Разбор текста, который сопоставляется токен в токен, как один вариант без атомов:
    /// неэкранированный `|` и строка в кавычках отказ. `what` называет текст в отказе: «attribute»
    /// (мера `RequiredAttr`, `attr.rs`).
    pub(crate) fn parse_single(text: &str, what: &str) -> Result<Pattern, String> {
        Pattern::parse_with(text, what, false)
    }

    /// `full` — полный язык шаблона: варианты и атомы; иначе один вариант из слов и знаков.
    fn parse_with(text: &str, what: &str, full: bool) -> Result<Pattern, String> {
        let alternatives = full;
        let pieces = Pattern::pieces(text, what, full)?;
        if pieces.is_empty() {
            return Err(format!(
                "{what} is empty — name at least one identifier, sign{}",
                if full { " or string" } else { "" }
            ));
        }
        if !alternatives && pieces.iter().any(|piece| matches!(piece, Piece::Bar)) {
            return Err(format!(
                "{what} holds `|` — an {what} takes no alternatives; write `\\|` if the code sign `|` is meant"
            ));
        }
        let mut split: Vec<Vec<Sym>> = Vec::new();
        let mut current: Vec<Sym> = Vec::new();
        for piece in pieces {
            match piece {
                Piece::Sym(sym) => current.push(sym),
                Piece::Bar => split.push(std::mem::take(&mut current)),
            }
        }
        split.push(current);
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
            variant.check_gaps(what, (total > 1).then_some((at + 1, total)))?;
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
    /// `|` — разделитель, `\` с другим продолжением или в конце — отказ. При `atoms` строка в
    /// кавычках — атом (`i` вплотную перед кавычкой и `*` вплотную за ней — его признаки), иначе
    /// любая строка — литерал, который сопоставить нечем.
    fn pieces(text: &str, what: &str, atoms: bool) -> Result<Vec<Piece>, String> {
        if text.chars().any(|c| c.is_control() && !c.is_whitespace()) {
            return Err(format!("{what} holds a control character"));
        }
        // Комментарий ищет лексер, а не подстрока: `//` и `/*` бывают внутри атома (`"http://x"`).
        let (toks, comments) = lex(text).map_err(|e| format!("{what} does not lex: {e}"))?;
        if !comments.is_empty() {
            return Err(format!(
                "{what} holds a comment — a comment is not a token and cannot be matched"
            ));
        }
        let mut out = Vec::with_capacity(toks.len());
        let mut at = 0;
        while at < toks.len() {
            let token = toks[at];
            at += 1;
            out.push(match token.tok {
                Tok::Ident(name) => Pattern::ident_piece(text, &toks, &mut at, name, atoms, what)?,
                Tok::Str(_) if atoms => {
                    at -= 1;
                    Pattern::atom(text, &toks, &mut at, false, what)?
                }
                Tok::Punct('.') if atoms => match gap::read(text, &toks, at - 1, what)? {
                    Some(size) => {
                        // Две точки и число: ещё два токена принадлежат разрыву.
                        at += 2;
                        Piece::Sym(Sym::Gap(size))
                    }
                    None => Piece::Sym(Sym::Punct('.')),
                },
                Tok::Punct('|') => Piece::Bar,
                Tok::Punct('\\') => Pattern::escape_piece(&toks, &mut at, what)?,
                Tok::Punct(c) => Piece::Sym(Sym::Punct(c)),
                Tok::Lit if atoms => {
                    return Err(format!(
                        "{what} holds a literal that is not a string — a number, a character, a byte string b\"…\" or a C string c\"…\" has no value to match; a plain or raw string in quotes (\"text\", r\"text\") is an atom that matches the value of a string literal{}",
                        gap::spelling_hint(&toks, at - 1)
                    ))
                }
                Tok::Str(_) | Tok::Lit => return Err(Pattern::literal_refusal(what)),
                Tok::Lifetime => {
                    return Err(format!(
                        "{what} holds a lifetime — a lifetime has no content in the token stream and cannot be matched"
                    ))
                }
            });
        }
        Ok(out)
    }

    /// Идентификатор `name` с токеном перед `at`: сам элемент или, если вплотную за ним кавычка,
    /// атом с признаком `i`; любой другой префикс перед кавычкой — отказ.
    fn ident_piece(
        text: &str,
        toks: &[Token<'_>],
        at: &mut usize,
        name: &str,
        atoms: bool,
        what: &str,
    ) -> Result<Piece, String> {
        let stop = toks[*at - 1].stop;
        let direct = atoms
            && toks
                .get(*at)
                .is_some_and(|next| matches!(next.tok, Tok::Str(_)) && next.start == stop);
        if direct && name == "i" {
            Pattern::atom(text, toks, at, true, what)
        } else if direct || (atoms && Pattern::hashed_quote_follows(toks, *at, stop)) {
            Err(format!(
                "{what} holds the identifier `{name}` directly before a quote — only `i` (case folding) may stand there, written `i\"…\"` with no space; a raw atom r\"…\" or r#\"…\"# takes no prefix, write its text with escapes instead, and `{name}` and a string that are two elements are separated by a space"
            ))
        } else {
            Ok(Piece::Sym(Sym::Ident(name.to_owned())))
        }
    }

    /// `\` перед `at`: единственное экранирование — `\|`, знак кода `|`; всё остальное — отказ.
    fn escape_piece(toks: &[Token<'_>], at: &mut usize, what: &str) -> Result<Piece, String> {
        match toks.get(*at).map(|next| next.tok) {
            Some(Tok::Punct('|')) => {
                *at += 1;
                Ok(Piece::Sym(Sym::Punct('|')))
            }
            Some(_) => Err(format!(
                "{what} holds a `\\` that is not followed by `|` — the only escape is `\\|`, the code sign `|`"
            )),
            None => Err(format!(
                "{what} ends with a `\\` — the only escape is `\\|`, the code sign `|`"
            )),
        }
    }

    /// С токена `at`, вплотную к концу предыдущего (`stop`), идут одна решётка или больше и затем
    /// строка: `ir#"…"#` — так записывают сырую строку, у которой префикса быть не может.
    fn hashed_quote_follows(toks: &[Token<'_>], at: usize, mut stop: usize) -> bool {
        let mut next = at;
        while let Some(hash) = toks
            .get(next)
            .filter(|t| matches!(t.tok, Tok::Punct('#')) && t.start == stop)
        {
            stop = hash.stop;
            next += 1;
        }
        next > at
            && toks
                .get(next)
                .is_some_and(|t| matches!(t.tok, Tok::Str(_)) && t.start == stop)
    }

    /// Отказ атрибута и мер, где атомов нет: литерал без содержимого сопоставить нечем.
    fn literal_refusal(what: &str) -> String {
        format!("{what} holds a literal — a literal has no content in the token stream and cannot be matched")
    }

    /// Атом из строки `toks[*at]`; `*at` после вызова стоит за атомом (и за его суффиксом `*`).
    /// `fold` — перед кавычкой стояла буква `i`. Значение читается так же, как значение строки файла
    /// (`literal.rs`); отказ называет причину.
    fn atom(
        text: &str,
        toks: &[Token<'_>],
        at: &mut usize,
        fold: bool,
        what: &str,
    ) -> Result<Piece, String> {
        let token = toks[*at];
        *at += 1;
        let Tok::Str(string) = token.tok else {
            return Err(format!("{what} holds a quote that is not a string"));
        };
        let shown = text.get(token.start..token.stop).ok_or_else(|| {
            format!("{what} holds a token whose offsets are not on character boundaries")
        })?;
        let value = string.value().ok_or_else(|| {
            format!(
                "{what} holds the string {shown} with an invalid escape — a plain string takes `\\n \\r \\t \\\\ \\0 \\\" \\'`, `\\xNN` up to 7F and `\\u{{…}}` with one to six digits of a Unicode scalar; a raw string r\"…\" takes none and keeps a backslash as it is"
            )
        })?;
        let prefix = toks
            .get(*at)
            .is_some_and(|next| matches!(next.tok, Tok::Punct('*')) && next.start == token.stop);
        if prefix {
            *at += 1;
        }
        if value.is_empty() && prefix {
            return Err(format!(
                "{what} holds the empty prefix `{}` — it catches every string literal; name the start of the value, or write `\"\"` for the empty string only",
                if fold { "i\"\"*" } else { "\"\"*" }
            ));
        }
        if value.is_empty() && fold {
            return Err(format!(
                "{what} holds `i\"\"` — an empty string has no letters to fold and is no different from `\"\"`; write `\"\"`"
            ));
        }
        Ok(Piece::Sym(Sym::Atom(Atom::new(&value, prefix, fold))))
    }

    /// Шаблон в каноническом виде для сообщений: варианты через ` | `, внутри варианта нет
    /// пробелов, кроме тех, без которых показанное разберётся в другое (два идентификатора подряд,
    /// идентификатор и атом, атом и знак `*`; `Variant::display`), знак кода `|` — `\|`, атом — со
    /// своими кавычками и экранировками. Разбор показанного даёт равный шаблон.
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
        newer
            .variants
            .iter()
            .flat_map(|taker| {
                self.variants
                    .iter()
                    .filter(|old| self.takes_over(newer, taker, old))
                    .map(move |old| (taker, old))
            })
            .collect()
    }

    /// Пара «вариант нового шаблона, вариант прежнего» — сдвиг: первый может забрать вхождение у
    /// второго, и они не были соседями в обоих шаблонах.
    fn takes_over(&self, newer: &Pattern, taker: &Variant, old: &Variant) -> bool {
        let both_kept = self.variants.contains(taker) && newer.variants.contains(old);
        !both_kept && taker.can_take_position_of(old)
    }

    /// Этот шаблон ловит всё, что ловит `other`: для каждого варианта `other` есть вариант этого
    /// шаблона — его непрерывная часть. Для шаблонов из одного варианта — токены этого идут подряд
    /// среди токенов `other`.
    pub(crate) fn is_part_of(&self, other: &Pattern) -> bool {
        other.uncovered_by(self).is_empty()
    }
}
