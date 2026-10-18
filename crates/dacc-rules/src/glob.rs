//! Область правила: шаблоны путей от корня члена (решение 68, параметр `scope`).
//!
//! Один и тот же разбор и сравнение у всех мер с областью (`ForbiddenPattern` и мер, которые
//! придут за ней). Язык шаблонов намеренно мал и закрыт:
//!
//! - путь — сегменты через `/`, от каталога крейта, без `.` и `..`, как в `dacc.allow`; область
//!   выбирает среди файлов, которые обходит `check_crate` (каталог корневого файла и `tests/`);
//! - `*` — любая последовательность символов внутри одного сегмента, `?` — ровно один символ;
//! - сегмент `**` — ноль или больше сегментов целиком (`src/**` — всё под `src/`);
//! - регистр значим; пробельные символы в шаблоне недопустимы;
//! - `\ [ ] { } !` зарезервированы и отвергаются: классы и перечисления появятся позже, и
//!   прежние записи не изменят смысл молча;
//! - элемент области с первым `!` — исключение: путь в области, если он подходит под какой-либо
//!   включающий шаблон и ни под один исключающий. Включающий шаблон нужен хотя бы один.

/// Сегмент шаблона.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Seg {
    /// `**`: ноль или больше сегментов пути.
    Deep,
    /// Имя с `*` и `?`.
    Name(Vec<char>),
}

/// Один разобранный шаблон пути.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Glob {
    segs: Vec<Seg>,
}

const RESERVED: &[char] = &['\\', '[', ']', '{', '}', '!'];

impl Glob {
    /// Разбор шаблона; отказ называет шаблон и причину.
    pub(crate) fn parse(text: &str) -> Result<Glob, String> {
        let fail = |what: &str| Err(format!("glob `{text}`: {what}"));
        if text.is_empty() {
            return fail("glob is empty");
        }
        if text.chars().any(char::is_whitespace) {
            return fail("contains whitespace");
        }
        if let Some(c) = text.chars().find(|c| RESERVED.contains(c)) {
            return fail(&format!("reserved character `{c}`"));
        }
        let mut segs = Vec::new();
        for part in text.split('/') {
            segs.push(match part {
                "" => return fail("empty segment"),
                "." | ".." => return fail(&format!("segment `{part}` is not allowed")),
                "**" => Seg::Deep,
                _ if part.contains("**") => return fail("`**` must be a whole segment"),
                _ => Seg::Name(part.chars().collect()),
            });
        }
        Ok(Glob { segs })
    }

    /// Подходит ли путь с `/` от корня члена. Динамическое программирование по сегментам:
    /// `row[i]` — первые `i` сегментов шаблона разобрали первые `j` сегментов пути.
    pub(crate) fn matches(&self, path: &str) -> bool {
        let n = self.segs.len();
        let mut row = vec![false; n + 1];
        row[0] = true;
        for i in 1..=n {
            row[i] = row[i - 1] && self.segs[i - 1] == Seg::Deep;
        }
        for part in path.split('/') {
            let part: Vec<char> = part.chars().collect();
            let mut next = vec![false; n + 1];
            for i in 1..=n {
                next[i] = match &self.segs[i - 1] {
                    // Ноль сегментов (`next[i - 1]`) или ещё один, поглощённый `**` (`row[i]`).
                    Seg::Deep => next[i - 1] || row[i],
                    Seg::Name(name) => row[i - 1] && name_matches(name, &part),
                };
            }
            row = next;
        }
        row[n]
    }
}

/// Имя сегмента с `*` и `?` против сегмента пути: жадный разбор с откатом к последней `*`.
fn name_matches(pattern: &[char], text: &[char]) -> bool {
    let (mut p, mut t) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while t < text.len() {
        match pattern.get(p) {
            Some('*') => {
                star = Some((p, t));
                p += 1;
            }
            Some(&c) if c == '?' || c == text[t] => {
                p += 1;
                t += 1;
            }
            _ => match star {
                Some((star_p, star_t)) => {
                    p = star_p + 1;
                    t = star_t + 1;
                    star = Some((star_p, star_t + 1));
                }
                None => return false,
            },
        }
    }
    while pattern.get(p) == Some(&'*') {
        p += 1;
    }
    p == pattern.len()
}

/// Область правила: включающие шаблоны за вычетом исключающих.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Scope {
    include: Vec<Glob>,
    exclude: Vec<Glob>,
}

impl Scope {
    /// Разбор элементов области: `!` в начале — исключение. Область без включающего шаблона
    /// пуста, и правило ничего бы не проверяло, поэтому это отказ.
    pub(crate) fn parse(globs: &[String]) -> Result<Scope, String> {
        let (mut include, mut exclude) = (Vec::new(), Vec::new());
        for text in globs {
            match text.strip_prefix('!') {
                Some(rest) => exclude.push(Glob::parse(rest)?),
                None => include.push(Glob::parse(text)?),
            }
        }
        if include.is_empty() {
            return Err(
                "scope has no include glob — name the files the rule applies to".to_owned(),
            );
        }
        Ok(Scope { include, exclude })
    }

    /// Путь от корня члена внутри области.
    pub(crate) fn contains(&self, path: &str) -> bool {
        self.include.iter().any(|g| g.matches(path))
            && !self.exclude.iter().any(|g| g.matches(path))
    }
}

/// Чем область `new` шире области `old`, по текстам элементов: добавленный включающий шаблон и
/// снятое исключение. Вложение языков шаблонов не вычисляется, поэтому переписанный шаблон —
/// новый шаблон и считается расширением. Снятый включающий шаблон и добавленное исключение
/// область только сужают и расширением не считаются. Сравнение консервативно в нужную сторону:
/// пустой ответ значит, что `new` не шире `old`.
pub(crate) fn widened(old: &[String], new: &[String]) -> Vec<String> {
    let split = |globs: &[String]| -> (Vec<String>, Vec<String>) {
        let mut parts = (Vec::new(), Vec::new());
        for glob in globs {
            match glob.strip_prefix('!') {
                Some(rest) => parts.1.push(rest.to_owned()),
                None => parts.0.push(glob.clone()),
            }
        }
        parts
    };
    let ((old_in, old_ex), (new_in, new_ex)) = (split(old), split(new));
    let mut out = Vec::new();
    for glob in &new_in {
        let line = format!("added `{glob}`");
        if !old_in.contains(glob) && !out.contains(&line) {
            out.push(line);
        }
    }
    for glob in &old_ex {
        if !new_ex.contains(glob) {
            out.push(format!("removed the exclusion `{glob}`"));
        }
    }
    out
}
