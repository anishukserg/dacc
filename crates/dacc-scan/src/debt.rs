//! Долг продукта (решение 62): скан читает плоский файл идентификаторов,
//! названный в `dacc.toml` ключом `debt_ids`, и порождает модуль `debt` с
//! константой `DebtRef` на каждый идентификатор и таблицей статусов.
//!
//! Файл идентификаторов — проекция чужого реестра: скан его читает и не
//! пишет, а свежесть — забота инструмента продукта. Из `dacc.toml` читается
//! один ключ; остальные принадлежат инструменту и скану безразличны.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{rerun, Position, ScanError};

/// Имя файла настройки продукта.
const CONFIG: &str = "dacc.toml";
/// Ключ настройки: путь к файлу идентификаторов долга.
const KEY: &str = "debt_ids";

/// Запись файла идентификаторов.
struct Entry {
    id: String,
    ident: String,
    open: bool,
}

/// Порождает `debt.rs` в `out_dir` и объявляет перезапуск при правке
/// `dacc.toml` и файла идентификаторов.
pub(crate) fn emit(registry_dir: &Path, out_dir: &Path) -> Result<(), ScanError> {
    let entries = match find_config(registry_dir) {
        Some(config) => {
            rerun::declare_rerun(&config);
            match load(&config)? {
                Some((ids, entries)) => {
                    rerun::declare_rerun(&ids);
                    entries
                }
                None => Vec::new(),
            }
        }
        None => Vec::new(),
    };
    let path = out_dir.join("debt.rs");
    fs::write(&path, render(&entries))
        .map_err(|error| ScanError::Io(format!("{}: {error}", path.display())))
}

/// Ближайший `dacc.toml` от каталога реестра вверх, включая сам каталог.
fn find_config(registry_dir: &Path) -> Option<PathBuf> {
    registry_dir
        .ancestors()
        .map(|dir| dir.join(CONFIG))
        .find(|path| path.is_file())
}

/// Идентификатор долга по имени константы модуля `debt` — для проекции
/// `dacc.allow`, которой нужен идентификатор, а не имя. Имя из идентификатора
/// выводится не обратимо (`TD-1` и `TD.1` дают `TD_1`), поэтому идентификатор
/// берётся из файла. Внутренняя ошибка — причина отказа, которую называет
/// вызывающий; внешняя — негодный `dacc.toml` или файл идентификаторов.
/// Перезапуск сборки здесь не объявляется: его объявляет `emit`.
pub(crate) fn id_of(registry_dir: &Path, ident: &str) -> Result<Result<String, String>, ScanError> {
    let Some(config) = find_config(registry_dir) else {
        return Ok(Err("no `dacc.toml` declares the key `debt_ids`".to_owned()));
    };
    let Some((ids, entries)) = load(&config)? else {
        return Ok(Err(format!(
            "`{}` has no key `{KEY}`: there is no product debt registry",
            config.display()
        )));
    };
    Ok(entries
        .into_iter()
        .find(|entry| entry.ident == ident)
        .map(|entry| entry.id)
        .ok_or_else(|| format!("which is not in the debt ids file `{}`", ids.display())))
}

/// Читает ключ `debt_ids` и файл, на который он указывает: путь файла и его
/// записи. Нет ключа — `None`.
fn load(config: &Path) -> Result<Option<(PathBuf, Vec<Entry>)>, ScanError> {
    let name = config.display().to_string();
    let text =
        fs::read_to_string(config).map_err(|error| ScanError::Io(format!("{name}: {error}")))?;
    let record = dacc_journal::format::parse(&text).map_err(|error| ScanError::Parse {
        file: name.clone(),
        position: Some(Position {
            line: error.line,
            column: 1,
        }),
        detail: error.reason,
    })?;
    let Some(value) = record.get(KEY).map(str::trim) else {
        return Ok(None);
    };
    // Путь лежит внутри репозитория: абсолютный и `..` выводили бы скан за его
    // пределы (та же проверка у инструмента, `dacc-cli`, `config.rs`).
    let drive = value.as_bytes().get(1) == Some(&b':');
    let outside = value.is_empty()
        || value.starts_with(['/', '\\'])
        || drive
        || value.split(['/', '\\']).any(|part| part == "..");
    if outside {
        return Err(ScanError::parse(
            &name,
            format!("key `{KEY}` takes a path inside the repository, not `{value}`"),
        ));
    }
    let dir = config.parent().unwrap_or_else(|| Path::new(""));
    let ids = dir.join(value);
    let file = ids.display().to_string();
    let text =
        fs::read_to_string(&ids).map_err(|error| ScanError::Io(format!("{file}: {error}")))?;
    let entries = parse_entries(&text, &file)?;
    Ok(Some((ids, entries)))
}

/// Разбирает файл идентификаторов: `<id><TAB>open|closed`, пустые строки
/// пропускаются. Ошибка называет файл и строку.
fn parse_entries(text: &str, file: &str) -> Result<Vec<Entry>, ScanError> {
    let mut entries: Vec<Entry> = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let fail = |detail: String| ScanError::Parse {
            file: file.to_owned(),
            position: Some(Position {
                line: index + 1,
                column: 1,
            }),
            detail,
        };
        let Some((id, status)) = line.split_once('\t') else {
            return Err(fail(
                "expected `<id><TAB>open|closed`: the tab separator is missing".to_owned(),
            ));
        };
        if id.is_empty() || id.contains(char::is_whitespace) {
            return Err(fail(format!("debt id `{id}` is empty or holds whitespace")));
        }
        let open = match status {
            "open" => true,
            "closed" => false,
            other => {
                return Err(fail(format!(
                    "unknown status `{other}`: only `open` and `closed`"
                )))
            }
        };
        let ident = const_ident(id);
        if ident == "_" {
            return Err(fail(format!(
                "debt id `{id}` gives no usable constant name"
            )));
        }
        if let Some(same) = entries.iter().find(|entry| entry.id == id) {
            return Err(fail(format!("duplicate debt id `{}`", same.id)));
        }
        if let Some(same) = entries.iter().find(|entry| entry.ident == ident) {
            return Err(fail(format!(
                "debt ids `{}` and `{id}` both give the constant `{ident}`",
                same.id
            )));
        }
        entries.push(Entry {
            id: id.to_owned(),
            ident,
            open,
        });
    }
    Ok(entries)
}

/// Имя константы: прописные буквы, не-буквенно-цифровые знаки (ASCII) — в `_`,
/// ведущая цифра получает приставку `_`.
pub(crate) fn const_ident(id: &str) -> String {
    let mut ident: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect();
    if ident.starts_with(|c: char| c.is_ascii_digit()) {
        ident.insert(0, '_');
    }
    ident
}

/// Текст модуля `debt`. Без записей модуль есть, но пуст.
fn render(entries: &[Entry]) -> String {
    let mut out = String::from("// GENERATED by dacc-scan. Do not edit.\n\n");
    out.push_str("/// References to the product debt registry (decision 62): a path to a constant instead of a string.\n");
    out.push_str("#[allow(non_upper_case_globals, unused_imports)]\npub mod debt {\n    use dacc_core::{DebtRef, DebtStatus};\n");
    for entry in entries {
        let (id, ident) = (entry.id.as_str(), entry.ident.as_str());
        let _ = writeln!(
            out,
            "    /// Reference to product debt {id}.\n    pub const {ident}: DebtRef = DebtRef::__from_scan({id:?});"
        );
    }
    if entries.is_empty() {
        out.push_str("    /// Status of every product debt.\n    pub const STATUS: &[(DebtRef, DebtStatus)] = &[];\n");
    } else {
        out.push_str("    /// Status of every product debt.\n    pub const STATUS: &[(DebtRef, DebtStatus)] = &[\n");
        for entry in entries {
            let status = if entry.open { "Open" } else { "Closed" };
            let _ = writeln!(out, "        ({}, DebtStatus::{status}),", entry.ident);
        }
        out.push_str("    ];\n");
    }
    out.push_str("}\n");
    out
}
