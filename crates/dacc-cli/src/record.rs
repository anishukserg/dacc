//! Разбор записей реестра значениями полей — единственное место чтения
//! записей командами (работа w-access-split). Текстовый разбор полей —
//! комментарии, строки, значения, секция после `;` — живёт в
//! `dacc_scan::record_text` и один на скан и команды (работа
//! w-limitation-status-agreement); здесь он подключён, а поверх него — чтение
//! ссылок, списков, вариантов и заголовка. Идентификатор пути нормализуется в
//! slug: `crate::slice::s_access_contract` и файл `s-access-contract.rs` — одна
//! запись.

use crate::config::Config;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) use dacc_scan::record_text::{
    field_value, record_fields, skip_literal, string_literal, strip_comments,
};

/// Записи каталога `<doc>/<dir>/` рабочего дерева, разобранные `parse(slug, text)`: slug — имя файла
/// `.rs` без расширения; порядок — по возрастанию имени файла; нет каталога — пусто. Файлы читаются и
/// разбираются по одному: первый отказ чтения или разбора — причина отказа.
pub(crate) fn read_dir_parsed<T>(
    tree: &Path,
    config: &Config,
    dir: &str,
    parse: fn(&str, &str) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let dir = tree.join(&config.doc).join(dir);
    let listing = match fs::read_dir(&dir) {
        Ok(listing) => listing,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", dir.display())),
    };
    let mut paths = Vec::new();
    for item in listing {
        paths.push(
            item.map_err(|error| format!("{}: {error}", dir.display()))?
                .path(),
        );
    }
    paths.sort();
    let mut out = Vec::new();
    for path in paths
        .iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
    {
        let id = path
            .file_stem()
            .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        let text =
            fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
        out.push(parse(&id, &text)?);
    }
    Ok(out)
}

/// Последний сегмент пути `a::b::c` — идентификатор записи.
pub(crate) fn last_ident(value: &str) -> Option<String> {
    let ident = value
        .rsplit("::")
        .next()?
        .trim()
        .trim_end_matches(')')
        .trim();
    (!ident.is_empty()).then(|| ident.to_owned())
}

/// Rust-идентификатор из slug: дефисы заменяются подчёркиваниями (обратное к [`slug_of`] по
/// последнему сегменту пути).
pub(crate) fn ident_of(slug: &str) -> String {
    slug.replace('-', "_")
}

/// Последний сегмент пути в виде slug: подчёркивания — дефисы. Ссылка
/// `crate::slice::s_access_contract` и файл `s-access-contract.rs` называют
/// одну запись (работа w-access-split).
pub(crate) fn slug_of(value: &str) -> Option<String> {
    last_ident(value).map(|ident| ident.replace('_', "-"))
}

/// Ссылка на обязательство из происхождения работы (решение 35):
/// `WorkOrigin::Obligation(crate::obligation::o_fix_x)` — `o-fix-x`.
pub(crate) fn obligation_ref(value: &str) -> Option<String> {
    let start = value.find("Obligation(")? + "Obligation(".len();
    let end = value[start..]
        .find(')')
        .map_or(value.len(), |offset| start + offset);
    slug_of(value[start..end].trim().trim_end_matches(','))
}

/// Ссылки вида `crate::модуль::идентификатор` в тексте записи без
/// комментариев — в порядке появления. Модуль и идентификатор остаются так,
/// как записаны (`adr`, `adr_2026_040`).
pub(crate) fn crate_refs(text: &str) -> Vec<(String, String)> {
    let text = strip_comments(text);
    let mut out = Vec::new();
    for segment in text.split("crate::").skip(1) {
        let end = segment
            .find([',', ';', ')', '\n', '"', ' '])
            .unwrap_or(segment.len());
        let mut parts = segment[..end].split("::");
        if let (Some(module), Some(ident), None) = (parts.next(), parts.next(), parts.next()) {
            if !module.is_empty() && !ident.is_empty() {
                out.push((module.to_owned(), ident.to_owned()));
            }
        }
    }
    out
}

/// Имя варианта в значении поля: последний сегмент пути до скобки —
/// `IntakeOutcome::Answered { … }` — `Answered`, `IntakeKind::Request` —
/// `Request`.
pub(crate) fn variant_name(value: &str) -> String {
    let head = value.split(['(', '{']).next().unwrap_or("");
    head.rsplit("::").next().unwrap_or("").trim().to_owned()
}

/// Вариант со структурными полями: `Measure::Limit { a: 1, b: 2 }` — имя
/// варианта и его поля тем же разбором, что поля записи. У варианта без
/// фигурных скобок полей нет.
pub(crate) fn variant_fields(value: &str) -> (String, Vec<(String, String)>) {
    let value = value.trim();
    let fields = match value.find('{') {
        Some(at) if !value[..at].contains('(') => {
            let end = value
                .rfind('}')
                .filter(|end| *end > at)
                .unwrap_or(value.len());
            record_fields(&format!("x({})", &value[at + 1..end]))
        }
        _ => Vec::new(),
    };
    (variant_name(value), fields)
}

/// Элементы списка `&[a, b]` по запятым верхнего уровня: строки и вложенные
/// скобки не делятся. Значение, не являющееся списком, даёт пустой перечень.
pub(crate) fn list_items(value: &str) -> Vec<String> {
    let value = value.trim().trim_start_matches('&').trim_start();
    let Some(inner) = value
        .strip_prefix('[')
        .and_then(|rest| rest.trim_end().strip_suffix(']'))
    else {
        return Vec::new();
    };
    let chars: Vec<char> = inner.chars().collect();
    let mut items = Vec::new();
    let (mut start, mut depth, mut i) = (0, 0i32, 0);
    while i < chars.len() {
        if let Some(end) = skip_literal(&chars, i) {
            i = end;
            continue;
        }
        match chars[i] {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                items.push(chars[start..i].iter().collect::<String>());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    items.push(chars[start..].iter().collect());
    items
        .into_iter()
        .map(|item| item.trim().to_owned())
        .filter(|item| !item.is_empty())
        .collect()
}

/// Текст без пробелов: сравнение путей и идентификаторов без формы.
pub(crate) fn flat(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Что запись компонента говорит о вызове макроса `check_crate!()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Entry {
    Macro,
    Exempt,
}

/// Вход правил из значения поля `rules` записи компонента — единственный разбор: вариант читается
/// без пробелов, до `{` (причина `Exempt` в разбор не входит), с путём и без; `None` — ни `Macro`, ни
/// `Exempt`. Калитка сверх этого требует голую форму по сырому тексту (`gate::rules::bare_entry_of`).
pub(crate) fn entry_form(value: &str) -> Option<Entry> {
    let text = flat(value);
    let name = text.split('{').next().unwrap_or("");
    if name.ends_with("RulesEntry::Macro") {
        Some(Entry::Macro)
    } else if name.ends_with("RulesEntry::Exempt") {
        Some(Entry::Exempt)
    } else {
        None
    }
}

/// Пустой список якорей `&[]` в любой форме записи.
pub(crate) fn anchor_list_is_empty(value: &str) -> bool {
    let flat = flat(value);
    let list = flat.trim_start_matches('&');
    let inner = list
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(list);
    inner.is_empty()
}

/// Заголовок записи: `title: NonEmptyStr::new("…")` в любой форме записи; у
/// записей без поля title (инварианты) заголовком служит statement.
pub(crate) fn title(text: &str) -> String {
    field_string(text, "title")
        .or_else(|| field_string(text, "statement"))
        .unwrap_or_default()
}

/// Строковое значение поля записи: `key: NonEmptyStr::new("…")` — значением.
pub(crate) fn field_string(text: &str, key: &str) -> Option<String> {
    field_value(&record_fields(text), key).and_then(string_literal)
}

/// Ссылка поля в виде slug: `thrust: crate::thrust::t_access_layer` —
/// `t-access-layer`.
pub(crate) fn field_slug(text: &str, key: &str) -> Option<String> {
    field_value(&record_fields(text), key).and_then(slug_of)
}

/// Значение поля текстом, обрезанное по краям.
pub(crate) fn field_text(text: &str, key: &str) -> Option<String> {
    field_value(&record_fields(text), key).map(|value| value.trim().to_owned())
}

/// Статус документа — имя внешнего варианта значения поля `status`:
/// `status: DocStatus::X` — `X`, `DocStatus::SupersededBy(crate::adr::x)` —
/// `SupersededBy`, `InvariantStatus::Enforced(Enforced::Unrepresentable)` —
/// `Enforced`; вложенный вариант не называется. Без поля статуса — `None`.
pub(crate) fn doc_status(text: &str) -> Option<String> {
    field_text(text, "status").map(|value| variant_name(&value))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Значение читается из поля, а не из подстроки: комментарий с тем же
    /// текстом значения не подделывает.
    #[test]
    fn fields_come_from_values_not_from_comments() {
        let text = "work!(\"w-001\",\n    // title: NonEmptyStr::new(\"Фальшь\")\n    title: NonEmptyStr::new(\"Настоящее\"),\n);";
        assert_eq!(title(text), "Настоящее");
    }

    /// Идентификатор пути нормализуется в slug: подчёркивания — дефисы.
    #[test]
    fn path_idents_become_slugs() {
        assert_eq!(
            field_slug(
                "slice!(\"s-001\", thrust: crate::thrust::t_001,);",
                "thrust"
            ),
            Some("t-001".to_owned())
        );
    }

    /// Строка поля секции после `;` читается как строка обычного поля (ADR-2026-076); разбор
    /// полей живёт в `dacc_scan::record_text`, а `field_string` — здесь.
    #[test]
    fn a_string_field_of_the_optional_section_is_read() {
        let section = "limitation!(\"l-x\",\n    title: NonEmptyStr::new(\"Заголовок\"),\n    violated: NonEmptyStr::new(\"Расхождение\");\n    status: LimitationStatus::Accepted(NonEmptyStr::new(\"Принято\")),\n);";
        assert_eq!(field_string(section, "status").as_deref(), Some("Принято"));
        assert_eq!(
            field_string(section, "violated").as_deref(),
            Some("Расхождение")
        );
    }

    /// Ссылка на запись перед `;` читается без знака `;`.
    #[test]
    fn a_reference_before_the_semicolon_is_read_without_it() {
        assert_eq!(
            crate_refs("component!(\"c-x\", member: crate::workspace::dacc_cli; a: 1)"),
            [("workspace".to_owned(), "dacc_cli".to_owned())]
        );
    }

    /// Статус читается значением: форма пути и комментарии не участвуют.
    #[test]
    fn doc_status_reads_the_variant() {
        assert_eq!(
            doc_status("adr!(status: DocStatus::Active,),"),
            Some("Active".to_owned())
        );
        assert_eq!(doc_status("slice!(\"s-001\",),"), None);
    }

    /// Статус — имя внешнего варианта, а не хвост значения (работа
    /// w-ls-status-value): значение с полями, с переносом строки и с полным
    /// путём даёт то же имя, вложенный вариант не называется.
    #[test]
    fn doc_status_names_the_outer_variant_of_a_value_with_fields() {
        for (text, expected) in [
            (
                "adr!(status: DocStatus::SupersededBy(crate::adr::adr_2026_003),)",
                "SupersededBy",
            ),
            (
                "adr!(status: DocStatus::SupersededBy(\n        crate::adr::adr_2026_003\n    ),\n    x: 1,)",
                "SupersededBy",
            ),
            (
                "adr!(status: DocStatus::SupersededBy\n    (crate::adr::x),)",
                "SupersededBy",
            ),
            (
                "invariant!(\"i-x\", status: InvariantStatus::Enforced(Enforced::Unrepresentable),)",
                "Enforced",
            ),
            (
                "invariant!(\"i-x\", status: InvariantStatus::Enforced(Enforced::Adversarial {\n        bypass: NonEmptyStr::new(\"Обход (опробован), {атакой}.\"),\n        tests: nonempty![crate::anchor::a],\n    }),\n    statement: NonEmptyStr::new(\"s\"),)",
                "Enforced",
            ),
            (
                "invariant!(\"i-x\", status: InvariantStatus::Claimed {\n        bypass: NonEmptyStr::new(\"Обход не опробован.\"),\n    },\n    statement: NonEmptyStr::new(\"s\"),)",
                "Claimed",
            ),
            (
                "invariant!(\"i-x\", status: InvariantStatus::Planned, statement: NonEmptyStr::new(\"s\"),)",
                "Planned",
            ),
            (
                "adr!(status: dacc_knowledge::DocStatus::Deprecated,)",
                "Deprecated",
            ),
            (
                "adr!(status: ::dacc_knowledge::DocStatus::SupersededBy(crate::adr::x),)",
                "SupersededBy",
            ),
            ("adr!(status: DocStatus::Draft;)", "Draft"),
        ] {
            assert_eq!(doc_status(text).as_deref(), Some(expected), "{text}");
        }
    }

    /// Список делится по запятым верхнего уровня: запятая в строке и во
    /// вложенных скобках остаётся внутри элемента; хвостовая запятая и пустой
    /// список не дают пустых элементов; не список — пусто.
    #[test]
    fn list_items_split_at_the_top_level_only() {
        assert_eq!(
            list_items("&[\"a, b\", K { x: [1, 2] }, f(1, 2),]"),
            ["\"a, b\"", "K { x: [1, 2] }", "f(1, 2)"]
        );
        assert_eq!(list_items("&[]"), Vec::<String>::new());
        assert_eq!(list_items("[ ]"), Vec::<String>::new());
        assert_eq!(list_items("crate::x::y"), Vec::<String>::new());
    }

    /// Вариант читается по имени и полям: вложенный путь значения поля и
    /// запятая в строке не сбивают разбор.
    #[test]
    fn variant_fields_read_name_and_fields() {
        let (name, fields) = variant_fields(
            "dacc_rules::Measure::Limit { limit: 500, scope: &[\"a\", \"b\"], via: crate::work::w_x }",
        );
        assert_eq!(name, "Limit");
        assert_eq!(field_value(&fields, "limit"), Some("500"));
        assert_eq!(field_value(&fields, "scope"), Some("&[\"a\", \"b\"]"));
        assert_eq!(field_value(&fields, "via"), Some("crate::work::w_x"));
        let (unit, none) = variant_fields("dacc_rules::Measure::NoModRs");
        assert_eq!((unit.as_str(), none.len()), ("NoModRs", 0));
        let (tuple, none) = variant_fields("IntakeOutcome::BecameWork(crate::work::w_x)");
        assert_eq!((tuple.as_str(), none.len()), ("BecameWork", 0));
    }

    /// Ссылки на записи читаются в порядке появления; комментарий ссылки не
    /// даёт.
    #[test]
    fn crate_refs_keep_the_order_and_skip_comments() {
        let refs =
            crate_refs("x!(a: crate::adr::adr_1, // crate::adr::adr_2\n b: Y(crate::work::w_3))");
        assert_eq!(
            refs,
            [
                ("adr".to_owned(), "adr_1".to_owned()),
                ("work".to_owned(), "w_3".to_owned())
            ]
        );
    }

    /// Запись без поля title показывает statement (работа
    /// w-record-parsing-hardening).
    #[test]
    fn title_falls_back_to_the_statement() {
        let text =
            "invariant!(\"i-001\",\n    statement: NonEmptyStr::new(\"инвариант держится\"),\n);";
        assert_eq!(title(text), "инвариант держится");
    }

    /// Ссылка на обязательство читается из происхождения, включая переносы и
    /// хвостовую запятую (работа w-close-obligation).
    #[test]
    fn obligation_ref_reads_the_origin() {
        assert_eq!(
            obligation_ref("WorkOrigin::Obligation(crate::obligation::o_fix_x)"),
            Some("o-fix-x".to_owned())
        );
        assert_eq!(
            obligation_ref("WorkOrigin::Obligation(\n        crate::obligation::o_fix_x,\n    )"),
            Some("o-fix-x".to_owned())
        );
        assert_eq!(
            obligation_ref("WorkOrigin::Divergence { specification: crate::rfc::rfc_001 }"),
            None
        );
    }

    /// Каталог записей читается и разбирается файл за файлом: когда `a.rs` не разбирается, а `b.rs`
    /// не читается (каталог с именем файла), причина отказа — разбор `a.rs`, а не чтение `b.rs`.
    #[test]
    fn a_directory_of_records_is_read_and_parsed_file_by_file() {
        let root = std::env::temp_dir().join(format!("dacc-record-dir-{}", std::process::id()));
        let dir = root.join("doc").join("kind");
        fs::create_dir_all(dir.join("b.rs")).unwrap();
        fs::write(dir.join("a.rs"), "x").unwrap();
        fs::write(dir.join("c.txt"), "skipped").unwrap();
        let config = Config::default();
        let parse = |id: &str, text: &str| Err::<(), String>(format!("parse {id}: {text}"));
        let first = read_dir_parsed(&root, &config, "kind", parse);
        fs::remove_file(dir.join("a.rs")).unwrap();
        let second = read_dir_parsed(&root, &config, "kind", parse);
        let none = read_dir_parsed(&root, &config, "absent", parse);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(first, Err("parse a: x".to_owned()));
        assert!(second.unwrap_err().contains("b.rs"));
        assert_eq!(none, Ok(Vec::new()));
    }
}
