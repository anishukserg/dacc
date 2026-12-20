//! Невыразимость подделки ссылки внутри крейта реестра (работа
//! w-registry-bypass): конструкторы ссылок и подключение чужого кода допустимы
//! только в порождённом скану коде. Проверяются два рода файлов.
//!
//! - Файл записи (`adr/<slug>.rs`, `work/<slug>.rs`, ...) — чистые данные:
//!   в нём нет конструкторов скана, `include!`, `#[path]`, `mod x;` и
//!   `macro_rules!`, которыми код прячется от пофайлового поиска по токенам.
//! - Ручной модуль реестра (всё прочее `.rs` в каталоге реестра, кроме
//!   `build.rs`): конструкторов скана в нём тоже нет, `#[path]` запрещён, а
//!   `include!` допустим лишь в точной форме `include!(concat!(env!("OUT_DIR"),
//!   "/имя.rs"))` — подключении того, что породил сам скан.
//!
//! Поиск идёт по токенам, а не по тексту: проза в строковых литералах и в
//! комментариях — не идентификатор и ложной тревоги не даёт.

use std::{
    fs,
    path::{Path, PathBuf},
};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use crate::ScanError;

/// Конструкторы, допустимые только в порождённом коде. Их появление в тексте
/// реестра — обход невыразимости, а не опечатка.
#[dacc_derive::doc_anchor(id = "bypass-idents")]
pub(crate) const BYPASS_IDENTS: [&str; 2] = ["__from_scan", "__new_unchecked"];

/// Каталоги записей: их файлы `<slug>.rs` проверяет скан записей, а не обход
/// ручных модулей.
const RECORD_DIRS: [&str; 18] = [
    "component",
    "third_party",
    "intake",
    "adr",
    "rfc",
    "thrust",
    "slice",
    "work",
    "obligation",
    "limitation",
    "upgrade",
    "invariant",
    "review",
    "guarantee",
    "level",
    "admission",
    "rule",
    "journal",
];

/// Встроенные макросы, чьё подменённое `macro_rules!`-определение сделало бы
/// «точную форму» `include!` ложной.
const SHADOWABLE: [&str; 3] = ["include", "concat", "env"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Record,
    Module,
}

/// Проверяет текст файла записи.
pub(crate) fn check_record(text: &str, file: &str) -> Result<(), ScanError> {
    // Нелексируемый файл отвергнет разбор записи со своей причиной.
    match text.parse::<TokenStream>() {
        Ok(stream) => walk(stream, Mode::Record, file),
        Err(_) => Ok(()),
    }
}

/// Проверяет каждый ручной `.rs`-файл каталога реестра: прямо в нём (кроме
/// `build.rs`), в его подкаталогах и `mod.rs` каталогов записей.
pub(crate) fn check_registry_modules(registry_dir: &Path) -> Result<(), ScanError> {
    let mut files = Vec::new();
    collect(registry_dir, Level::Root, &mut files)?;
    files.sort();
    for path in files {
        let file = path.display().to_string();
        let text = fs::read_to_string(&path).map_err(|e| ScanError::Io(format!("{file}: {e}")))?;
        let stream = text
            .parse::<TokenStream>()
            .map_err(|e| ScanError::parse(&file, e.to_string()))?;
        walk(stream, Mode::Module, &file)?;
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Root,
    RecordDir,
    Other,
}

fn collect(dir: &Path, level: Level, out: &mut Vec<PathBuf>) -> Result<(), ScanError> {
    let entries =
        fs::read_dir(dir).map_err(|e| ScanError::Io(format!("{}: {e}", dir.display())))?;
    for entry in entries {
        let entry = entry.map_err(|e| ScanError::Io(e.to_string()))?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
        if is_dir {
            if name.starts_with('.') || name == "target" {
                continue;
            }
            let next = if level == Level::Root && RECORD_DIRS.contains(&name.as_str()) {
                Level::RecordDir
            } else {
                Level::Other
            };
            collect(&path, next, out)?;
        } else if name.ends_with(".rs") && path.is_file() {
            let is_record = level == Level::RecordDir && name != "mod.rs";
            let is_build = level == Level::Root && name == "build.rs";
            if !is_record && !is_build {
                out.push(path);
            }
        }
    }
    Ok(())
}

fn import(file: &str, construct: &str) -> ScanError {
    ScanError::Import {
        file: file.to_owned(),
        construct: construct.to_owned(),
    }
}

/// Имя идентификатора без префикса сырого: `r#__from_scan` — тот же конструктор.
fn name_of(ident: &proc_macro2::Ident) -> String {
    let name = ident.to_string();
    name.strip_prefix("r#").map(str::to_owned).unwrap_or(name)
}

fn is_punct(token: Option<&TokenTree>, ch: char) -> bool {
    matches!(token, Some(TokenTree::Punct(p)) if p.as_char() == ch)
}

fn is_ident(token: Option<&TokenTree>, word: &str) -> bool {
    matches!(token, Some(TokenTree::Ident(i)) if i == word)
}

fn walk(stream: TokenStream, mode: Mode, file: &str) -> Result<(), ScanError> {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    for (i, token) in tokens.iter().enumerate() {
        match token {
            TokenTree::Ident(ident) => check_ident(&tokens, i, &name_of(ident), mode, file)?,
            TokenTree::Punct(p) if p.as_char() == '#' => check_attribute(&tokens, i, file)?,
            TokenTree::Group(group) => walk(group.stream(), mode, file)?,
            _ => {}
        }
    }
    Ok(())
}

fn check_ident(
    tokens: &[TokenTree],
    i: usize,
    name: &str,
    mode: Mode,
    file: &str,
) -> Result<(), ScanError> {
    if BYPASS_IDENTS.contains(&name) {
        return Err(ScanError::Bypass {
            file: file.to_owned(),
            ident: name.to_owned(),
        });
    }
    let next = tokens.get(i + 1);
    match name {
        "include" => {
            let call = is_punct(next, '!');
            // `std::include!` и `use core::include as inc` — тот же макрос.
            let qualified = i > 0 && is_punct(tokens.get(i - 1), ':');
            let renamed = is_ident(next, "as");
            let exact = mode == Mode::Module
                && call
                && !qualified
                && matches!(tokens.get(i + 2), Some(TokenTree::Group(g)) if is_out_dir_arg(g.stream()));
            if (call || qualified || renamed) && !exact {
                let construct = if call { "include!" } else { "use of include" };
                return Err(import(file, construct));
            }
        }
        "macro_rules" if is_punct(next, '!') => {
            let shadows = matches!(tokens.get(i + 2), Some(TokenTree::Ident(n))
                if SHADOWABLE.contains(&name_of(n).as_str()));
            if mode == Mode::Record || shadows {
                return Err(import(file, "macro_rules!"));
            }
        }
        "mod" if mode == Mode::Record => {
            if let (Some(TokenTree::Ident(n)), true) = (next, is_punct(tokens.get(i + 2), ';')) {
                return Err(import(file, &format!("mod {n};")));
            }
        }
        _ => {}
    }
    Ok(())
}

/// Атрибут `#[...]` или `#![...]`, в котором на любой глубине (в том числе под
/// `cfg_attr`) стоит `path =`.
fn check_attribute(tokens: &[TokenTree], i: usize, file: &str) -> Result<(), ScanError> {
    let at = if is_punct(tokens.get(i + 1), '!') {
        i + 2
    } else {
        i + 1
    };
    match tokens.get(at) {
        Some(TokenTree::Group(g))
            if g.delimiter() == Delimiter::Bracket && has_path_assign(g.stream()) =>
        {
            Err(import(file, "#[path]"))
        }
        _ => Ok(()),
    }
}

fn has_path_assign(stream: TokenStream) -> bool {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    tokens.iter().enumerate().any(|(i, t)| match t {
        TokenTree::Ident(ident) => name_of(ident) == "path" && is_punct(tokens.get(i + 1), '='),
        TokenTree::Group(g) => has_path_assign(g.stream()),
        _ => false,
    })
}

/// Аргумент `include!` в точной форме: `concat!(env!("OUT_DIR"), "/имя.rs")`,
/// где путь состоит из безопасных символов и не поднимается выше `OUT_DIR`.
fn is_out_dir_arg(stream: TokenStream) -> bool {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let [concat, bang, TokenTree::Group(args)] = &tokens[..] else {
        return false;
    };
    if !is_ident(Some(concat), "concat") || !is_punct(Some(bang), '!') {
        return false;
    }
    let args: Vec<TokenTree> = args.stream().into_iter().collect();
    // env!("OUT_DIR") , "/path" [,]
    let [env, bang, TokenTree::Group(var), comma, TokenTree::Literal(path), rest @ ..] = &args[..]
    else {
        return false;
    };
    let trailing_ok = rest.is_empty() || (rest.len() == 1 && is_punct(rest.first(), ','));
    let var: Vec<TokenTree> = var.stream().into_iter().collect();
    is_ident(Some(env), "env")
        && is_punct(Some(bang), '!')
        && is_punct(Some(comma), ',')
        && trailing_ok
        && matches!(&var[..], [TokenTree::Literal(l)] if l.to_string() == "\"OUT_DIR\"")
        && is_safe_path_literal(&path.to_string())
}

/// Строковый литерал только из символов имени файла и `/`, без `..`.
fn is_safe_path_literal(literal: &str) -> bool {
    let Some(body) = literal
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    else {
        return false;
    };
    !body.contains("..")
        && body
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-'))
}
