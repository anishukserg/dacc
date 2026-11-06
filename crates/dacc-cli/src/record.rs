//! Разбор записей реестра значениями полей — единственное место чтения
//! записей (работа w-access-split). Комментарии снимаются по лексике, строковые
//! литералы не трогаются, значение читается сбалансированной группой до запятой
//! или `;` верхнего уровня: `;` открывает секцию необязательных полей
//! (ADR-2026-076), её поля читаются как обычные. Форма записи не даёт спрятать
//! значение в комментарий, перенос строки или мультилайн. Идентификатор пути нормализуется в slug:
//! `crate::slice::s_access_contract` и файл `s-access-contract.rs` — одна
//! запись.

/// Поля записи: имя и значение в тексте макроса записи.
pub(crate) fn record_fields(text: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = strip_comments(text).chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut depth = 0i32;
    while i < chars.len() {
        match chars[i] {
            '"' => i = skip_string(&chars, i),
            '(' | '[' | '{' => {
                depth += 1;
                i += 1;
            }
            ')' | ']' | '}' => {
                depth -= 1;
                i += 1;
            }
            c if depth == 1 && (c.is_ascii_alphabetic() || c == '_') => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let name: String = chars[start..i].iter().collect();
                let mut j = i;
                while j < chars.len() && chars[j].is_whitespace() {
                    j += 1;
                }
                if chars.get(j) != Some(&':') {
                    continue;
                }
                i = j + 1;
                while i < chars.len() && chars[i].is_whitespace() {
                    i += 1;
                }
                let vstart = i;
                let mut level = 0i32;
                while i < chars.len() {
                    match chars[i] {
                        '"' => i = skip_string(&chars, i),
                        '(' | '[' | '{' => {
                            level += 1;
                            i += 1;
                        }
                        ')' | ']' | '}' if level == 0 => break,
                        ')' | ']' | '}' => {
                            level -= 1;
                            i += 1;
                        }
                        ',' | ';' if level == 0 => break,
                        _ => i += 1,
                    }
                }
                let value: String = chars[vstart..i].iter().collect();
                out.push((name, value.trim().to_owned()));
            }
            _ => i += 1,
        }
    }
    out
}

/// Текст записи без комментариев: снятие идёт по лексике, строковые литералы
/// не трогаются — значение не спрятать в комментарий.
pub(crate) fn strip_comments(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            let end = skip_string(&chars, i);
            out.extend(&chars[i..end]);
            i = end;
        } else if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && chars.get(i + 1) == Some(&'*') {
            // Блочные комментарии вкладываются: счёт глубины снимает весь
            // комментарий, а не до первого `*/` (работа
            // w-record-parsing-hardening).
            i += 2;
            let mut depth = 1;
            while i < chars.len() && depth > 0 {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// Индекс за закрывающей кавычкой строкового литерала.
fn skip_string(chars: &[char], start: usize) -> usize {
    let mut i = start + 1;
    while i < chars.len() {
        if chars[i] == '\\' {
            i += 2;
        } else if chars[i] == '"' {
            return i + 1;
        } else {
            i += 1;
        }
    }
    i
}

/// Значение поля записи.
pub(crate) fn field_value<'a>(fields: &'a [(String, String)], key: &str) -> Option<&'a str> {
    fields
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
}

/// Первый строковый литерал значения — заголовок и строки записи.
/// Escape-последовательности читаются настоящими символами: `\n` — перевод
/// строки, `\u{…}` — символ по коду (работа w-record-parsing-hardening).
pub(crate) fn string_literal(value: &str) -> Option<String> {
    let start = value.find('"')?;
    let mut out = String::new();
    let mut chars = value[start + 1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '0' => out.push('\0'),
                'u' => {
                    if chars.next()? == '{' {
                        let mut hex = String::new();
                        for c in chars.by_ref() {
                            if c == '}' {
                                break;
                            }
                            hex.push(c);
                        }
                        let code = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32);
                        out.push(code?);
                    }
                }
                other => out.push(other),
            },
            '"' => return Some(out),
            c => out.push(c),
        }
    }
    None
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
        match chars[i] {
            '"' => {
                i = skip_string(&chars, i);
                continue;
            }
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

    /// Секция необязательных полей (ADR-2026-076): `;` кончает значение
    /// последнего обязательного поля, а поля секции читаются как обычные;
    /// пустая секция и запятая перед `;` ничего не меняют.
    #[test]
    fn the_optional_section_after_a_semicolon_is_read_like_the_fields() {
        let section = "limitation!(\"l-x\",\n    title: NonEmptyStr::new(\"Заголовок\"),\n    violated: NonEmptyStr::new(\"Расхождение\");\n    status: LimitationStatus::Accepted(NonEmptyStr::new(\"Принято\")),\n);";
        let fields = record_fields(section);
        assert_eq!(
            field_value(&fields, "violated"),
            Some("NonEmptyStr::new(\"Расхождение\")")
        );
        assert_eq!(
            field_value(&fields, "status"),
            Some("LimitationStatus::Accepted(NonEmptyStr::new(\"Принято\"))")
        );
        assert_eq!(field_string(section, "status").as_deref(), Some("Принято"));
        for empty in [
            "work!(\"w-1\", title: A::new(\"Работа\"), radius: BlastRadius::Local;);",
            "work!(\"w-1\", title: A::new(\"Работа\"), radius: BlastRadius::Local,;);",
            "work!(\"w-1\", title: A::new(\"Работа\"), radius: BlastRadius::Local;,);",
        ] {
            let fields = record_fields(empty);
            assert_eq!(
                field_value(&fields, "radius"),
                Some("BlastRadius::Local"),
                "{empty}"
            );
            assert_eq!(
                field_value(&fields, "title"),
                Some("A::new(\"Работа\")"),
                "{empty}"
            );
        }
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

    /// Вложенный блочный комментарий снимается целиком: хвост после первого
    /// `*/` не читается как код (работа w-record-parsing-hardening).
    #[test]
    fn nested_comments_are_stripped_whole() {
        let text = "work!(\"w-001\",\n    /* /* хвост */ title: NonEmptyStr::new(\"Фальшь\"), */\n    title: NonEmptyStr::new(\"Настоящее\"),\n);";
        assert_eq!(title(text), "Настоящее");
    }

    /// Escape-последовательности строки читаются символами, а не буквами
    /// (работа w-record-parsing-hardening).
    #[test]
    fn string_literal_reads_escape_sequences() {
        assert_eq!(
            string_literal("NonEmptyStr::new(\"a\\nb\\u{410}\"),"),
            Some("a\nb\u{410}".to_owned())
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
}
