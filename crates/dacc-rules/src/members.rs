//! Члены охвата как шаблоны имён пакетов (работа w-members-glob, решение 70, ADR-2026-070).
//!
//! Элемент поля `members` правила — шаблон имени пакета, а не только имя. Язык закрыт и мал, на
//! него смотрит и проекция `dacc.rules`, и запись `rule!`:
//!
//! - знаки имени пакета: буквы ASCII, цифры, `-` и `_` — обычные знаки, подстановки они не
//!   значат и друг друга не заменяют;
//! - `*` — любая подстрока имени, в том числе пустая, `?` — ровно один знак; шаблон сопоставляется
//!   с именем целиком (`engine-*` не ловит `x-engine-a`), регистр значим;
//! - `!` первым знаком — исключение: член выбран, если его имя подходит под какой-либо включающий
//!   шаблон и ни под один исключающий, и исключение главнее включения, в каком бы порядке они ни
//!   стояли;
//! - других знаков нет: `**`, `[`, `{`, `/`, пробел, `!` не первым, пустой шаблон и голый `!` —
//!   отказ с причиной, чтобы запись будущего языка не меняла смысл молча;
//! - хотя бы один включающий нужен: список из одних исключений отказывает, а пустой список, как
//!   и прежде, значит «все члены»; повтор элемента — отказ.
//!
//! Имя без знаков значит то же, что прежде: сопоставляется с именем целиком.
//!
//! Живость элементов судят не члены крейта, а снимок рабочего пространства: [`members_fault`] —
//! вход скана реестра. Шаблон, выбирающий не больше членов, чем снимок, — мёртвый и отказ, как мёртвый
//! шаблон области (w-scope-glob-empty). Ручки храповика членов сравнивают тексты (`loosen.rs`).

use crate::glob::name_matches;

/// Один элемент: текст без `!` и знаки шаблона для сопоставления.
type Element = (String, Vec<char>);

/// Разобранные члены правила: включающие и исключающие шаблоны.
pub(crate) struct Members {
    include: Vec<Element>,
    exclude: Vec<Element>,
}

impl Members {
    /// Разбор элементов `members`; отказ называет элемент и причину. Хотя бы один включающий
    /// нужен. Непустой список: пустой означает «все члены» и до разбора не доходит.
    pub(crate) fn parse(items: &[String]) -> Result<Members, String> {
        let (mut include, mut exclude) = (Vec::new(), Vec::new());
        for (index, item) in items.iter().enumerate() {
            let (list, body) = match item.strip_prefix('!') {
                Some(rest) => (&mut exclude, rest),
                None => (&mut include, item.as_str()),
            };
            list.push((body.to_owned(), name_pattern(item, body)?));
            if items[..index].contains(item) {
                return Err(format!("`{item}` is named twice"));
            }
        }
        if include.is_empty() {
            return Err(
                "members have no include pattern — an exclusion needs members to remove from: write `*` for all of them first, or leave members out to mean all".to_owned(),
            );
        }
        Ok(Members { include, exclude })
    }

    /// Выбирает ли список члена с именем `name`: подходит под какой-либо включающий шаблон и ни
    /// под один исключающий.
    pub(crate) fn selects(&self, name: &str) -> bool {
        let name: Vec<char> = name.chars().collect();
        self.chosen(&name) && !self.excluded(&name)
    }

    /// Имя подходит под какой-либо включающий шаблон.
    fn chosen(&self, name: &[char]) -> bool {
        self.include
            .iter()
            .any(|(_, glob)| name_matches(glob, name))
    }

    /// Имя подходит под какой-либо исключающий шаблон.
    fn excluded(&self, name: &[char]) -> bool {
        self.exclude
            .iter()
            .any(|(_, glob)| name_matches(glob, name))
    }
}

/// Знаки шаблона одного элемента; `item` — элемент как записан (с `!`), `body` — без него.
fn name_pattern(item: &str, body: &str) -> Result<Vec<char>, String> {
    let fail = |why: &str| Err(format!("`{item}` is not a member name pattern: {why}"));
    if body.is_empty() {
        return fail(if item.is_empty() {
            "it is empty"
        } else {
            "nothing follows `!`"
        });
    }
    if body.contains("**") {
        return fail("`**` is not a pattern here, one `*` already matches any substring");
    }
    match body
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '*' | '?')))
    {
        Some('!') => fail("`!` excludes only as the first character"),
        Some(c) => fail(&format!(
            "`{c}` is not allowed — a package name has letters, digits, `-` and `_`, and a pattern adds `*` for any substring and `?` for one character"
        )),
        None => Ok(body.chars().collect()),
    }
}

/// Что не так с членами правила против членов снимка рабочего пространства.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MembersFault {
    /// Элементы не разбираются: причина, как у проекции.
    Syntax(String),
    /// Включающий элемент (имя или шаблон) не выбирает ни одного члена снимка.
    DeadInclude(String),
    /// Исключение, записанное с `!`, не убирает ни одного члена, которого выбрали включающие.
    DeadExclusion(String),
    /// Каждый элемент жив, но после исключений не осталось ни одного члена: правило ничего не судит.
    NoMember,
}

/// Судит элементы `items` поля `members` против имён членов снимка. Вызывающий передаёт непустой
/// список: пустой значит «все члены» и снимка не требует. Первый дефект по порядку: мёртвые
/// включающие, затем мёртвые исключения, затем пустой итог. Годен список или нет, от порядка
/// элементов не зависит; когда дефектов несколько, названный может зависеть от порядка.
///
/// - включающий жив, если выбирает хотя бы одного члена снимка, независимо от исключений;
/// - исключение живо, если убирает хотя бы одного члена, которого выбрали включающие (другие
///   исключения в счёт не входят: вложенное исключение рядом с широким живо);
/// - итог — члены снимка, выбранные включающими, за вычетом исключённых, — не пуст.
///
/// # Errors
///
/// [`MembersFault`] называет первый дефект: элементы не разбираются, включающий или исключающий
/// элемент мёртв либо итог пуст.
pub fn members_fault(items: &[String], snapshot: &[String]) -> Result<(), MembersFault> {
    let members = Members::parse(items).map_err(MembersFault::Syntax)?;
    let names: Vec<Vec<char>> = snapshot.iter().map(|name| name.chars().collect()).collect();
    for (text, glob) in &members.include {
        if !names.iter().any(|name| name_matches(glob, name)) {
            return Err(MembersFault::DeadInclude(text.clone()));
        }
    }
    let chosen: Vec<&Vec<char>> = names.iter().filter(|name| members.chosen(name)).collect();
    for (text, glob) in &members.exclude {
        if !chosen.iter().any(|name| name_matches(glob, name)) {
            return Err(MembersFault::DeadExclusion(format!("!{text}")));
        }
    }
    if chosen.iter().all(|name| members.excluded(name)) {
        return Err(MembersFault::NoMember);
    }
    Ok(())
}
