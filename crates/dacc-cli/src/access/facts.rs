//! Поля записей `intake!`, `component!`, `third_party!` и `rule!` для `ls`, `show` и `refs`
//! (работа w-access-new-records). У этих видов нет статуса документа, а у
//! компонента и правила нет заголовка, поэтому статус, заголовок и поля
//! читаются из значений полей записи тем же разбором, что у остальных
//! читателей ([`crate::record`]): комментарий записи поля не подделывает.
//!
//! Статус заявки — вариант исхода (`Open`, `BecameWork`, `DecidedBy`,
//! `Answered`, `Noted`, `Rejected`), компонента — вход в правила (`macro`,
//! `exempt`), правила — `debt`, когда известный долг не пуст, и `clean`.
//!
//! Запись `upgrade!` (работа w-upgrade-action) называет статусом действие
//! (`Required`, `None`, `Unmarked`), а заголовком — начало subject; полей у неё
//! для `show` нет.
//!
//! Запись `limitation!` (работа w-limitation-accepted; статус — работа
//! w-1-1-0-limitation-status, ADR-2026-078) называет статусом `accepted`,
//! `resolved`, `live` или `unreadable`: принятая секция после `;` несёт причину,
//! снятая — работу, живая — умолчание без секции; заголовком — заголовок записи и
//! после него причина или работа, обрезанные как subject в `ls upgrade`.
//! Статус читается из ТЕКСТА поля `status` разбором полей записи, а не
//! вычисляется: узнаются ровно три литеральные формы (перед `LimitationStatus`
//! и `NonEmptyStr` допустим путь, `dacc::LimitationStatus::…`), запись без
//! секции живая, комментарий записи статус не подделывает, а любое иное
//! выражение — `const`, условие — статус `unreadable`, не живой и не принятый;
//! `status` называет такие записи числом и первыми slug'ами. Арбитр —
//! сборка реестра: скан порождает по каждой читаемой записи утверждение, что
//! класс статуса из текста совпадает со значением компилятора, и тип-тень
//! `mod LimitationStatus` в файле записи — ошибка сборки со slug записи
//! ([`super::limitation`]).

use super::form::json_string;
use super::locate;
use crate::config::Config;
use crate::gate::intake::date::Day;
use crate::record::{
    self, crate_refs, field_value, flat, last_ident, list_items, record_fields, slug_of,
    string_literal, variant_fields, variant_name,
};
use crate::work_upgrade::Action;
use std::fmt;
use std::path::Path;

/// Значение поля: скаляр, список или набор полей. Один тип на текст и JSON:
/// ответ в двух форматах не расходится в составе.
pub(super) enum Field {
    Text(String),
    Number(i64),
    Flag(bool),
    Null,
    List(Vec<Field>),
    Map(Vec<(String, Field)>),
}

/// Что известно о записи вида с полями.
pub(super) struct Reading {
    pub status: String,
    pub title: String,
    /// Поля вида; `None` у видов без полей.
    pub fields: Option<Vec<(String, Field)>>,
}

/// Связь в ответе `refs`: вид и slug записи на другом конце. Связь, названная
/// текстом записи, `via` не несёт; выведенная из реестра — несёт.
pub(super) struct Edge {
    pub kind: String,
    pub id: String,
    /// Откуда связь, когда запись её не называет: `rules-entry`.
    pub via: Option<&'static str>,
}

/// Откуда связь правила с компонентом: правила судят каждого члена со входом
/// `Macro`, но записи правила и компонента друг на друга не ссылаются.
const RULES_ENTRY: &str = "rules-entry";

impl Edge {
    /// Связь, названная текстом записи.
    pub(super) fn named(kind: &str, id: &str) -> Edge {
        Edge {
            kind: kind.to_owned(),
            id: id.to_owned(),
            via: None,
        }
    }
}

/// Строка текстового ответа: `вид slug`, а у выведенной связи — ещё откуда
/// она (`via rules entry`).
impl fmt::Display for Edge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.kind, self.id)?;
        match self.via {
            Some(via) => write!(f, " (via {})", via.replace('-', " ")),
            None => Ok(()),
        }
    }
}

/// Связи массивом JSON, без скобок: `{"kind": …, "id": …}`; у выведенной
/// связи есть ещё `"via"`.
pub(super) fn edges_json(edges: &[Edge]) -> String {
    let edges: Vec<String> = edges
        .iter()
        .map(|edge| {
            let via = edge.via.map_or_else(String::new, |via| {
                format!(", \"via\": {}", json_string(via))
            });
            format!(
                "{{\"kind\": {}, \"id\": {}{via}}}",
                json_string(&edge.kind),
                json_string(&edge.id)
            )
        })
        .collect();
    edges.join(", ")
}

impl Field {
    /// JSON: строки экранирует единая форма инструмента.
    pub(super) fn json(&self) -> String {
        match self {
            Field::Text(text) => json_string(text),
            Field::Number(number) => number.to_string(),
            Field::Flag(flag) => flag.to_string(),
            Field::Null => "null".to_owned(),
            Field::List(items) => {
                let items: Vec<String> = items.iter().map(Field::json).collect();
                format!("[{}]", items.join(", "))
            }
            Field::Map(pairs) => pairs_json(pairs),
        }
    }

    /// Значение в строке текста: строки в кавычках, набор — `ключ=значение`
    /// через пробел.
    fn inline(&self) -> String {
        match self {
            Field::Text(text) => json_string(text),
            Field::List(items) => {
                let items: Vec<String> = items.iter().map(Field::inline).collect();
                format!("[{}]", items.join(", "))
            }
            Field::Map(pairs) => {
                let pairs: Vec<String> = pairs
                    .iter()
                    .map(|(key, value)| format!("{key}={}", value.inline()))
                    .collect();
                pairs.join(" ")
            }
            other @ (Field::Number(_) | Field::Flag(_) | Field::Null) => other.json(),
        }
    }
}

/// Объект JSON из полей в порядке записи.
pub(super) fn pairs_json(pairs: &[(String, Field)]) -> String {
    let pairs: Vec<String> = pairs
        .iter()
        .map(|(key, value)| format!("{}: {}", json_string(key), value.json()))
        .collect();
    format!("{{{}}}", pairs.join(", "))
}

/// Поля построчно: `ключ: значение`. Пустого значения нет — строка не
/// выводится; пустой список — `none`; список наборов — по строке на набор.
pub(super) fn lines(fields: &[(String, Field)]) -> String {
    let mut out = String::new();
    for (key, field) in fields {
        match field {
            Field::Null => {}
            Field::Text(text) => out.push_str(&format!("{key}: {text}\n")),
            Field::List(items) if items.is_empty() => out.push_str(&format!("{key}: none\n")),
            Field::Map(pairs) if pairs.is_empty() => out.push_str(&format!("{key}: none\n")),
            Field::List(items) if items.iter().any(|item| matches!(item, Field::Map(_))) => {
                out.push_str(&format!("{key}:\n"));
                for item in items {
                    out.push_str(&format!("  - {}\n", item.inline()));
                }
            }
            other @ (Field::Number(_) | Field::Flag(_) | Field::List(_) | Field::Map(_)) => {
                out.push_str(&format!("{key}: {}\n", other.inline()));
            }
        }
    }
    out
}

/// Чтение записи вида с полями; другой вид — `None`.
pub(super) fn read(kind: &str, text: &str, tree: &Path, config: &Config) -> Option<Reading> {
    match kind {
        "intake" => Some(intake(text)),
        "component" => Some(component(text, tree, config)),
        "third_party" => Some(third_party(text)),
        "rule" => Some(rule(text)),
        "upgrade" => Some(upgrade(text)),
        "limitation" => Some(super::limitation::reading(text)),
        _ => None,
    }
}

/// Строка или `Null`, когда значения нет.
fn text_or_null(value: Option<String>) -> Field {
    value
        .filter(|value| !value.is_empty())
        .map_or(Field::Null, Field::Text)
}

fn pair(key: &str, field: Field) -> (String, Field) {
    (key.to_owned(), field)
}

/// Slug записи из первой ссылки `crate::модуль::идентификатор` значения.
fn first_ref(value: &str) -> Option<String> {
    crate_refs(value)
        .into_iter()
        .next()
        .map(|(_, ident)| ident.replace('_', "-"))
}

fn intake(text: &str) -> Reading {
    let fields = record_fields(text);
    let value = |key: &str| field_value(&fields, key);
    let outcome = value("outcome").unwrap_or_default();
    let variant = variant_name(outcome);
    let reason = matches!(variant.as_str(), "Noted" | "Rejected")
        .then(|| string_literal(outcome))
        .flatten();
    // Дата в записи — `date!(г, м, д)`; нечитаемую форму показываем как есть.
    let day = |key: &str| {
        value(key).map(|raw| Day::from_macro(raw).map_or_else(|| flat(raw), |day| day.to_string()))
    };
    let status = if variant.is_empty() {
        "-".to_owned()
    } else {
        variant.clone()
    };
    Reading {
        status,
        title: record::title(text),
        fields: Some(vec![
            pair("kind", text_or_null(value("kind").map(variant_name))),
            pair(
                "source",
                text_or_null(value("source").and_then(string_literal)),
            ),
            pair("owner", text_or_null(value("owner").and_then(slug_of))),
            pair("opened", text_or_null(day("opened"))),
            pair("due", text_or_null(day("due"))),
            pair("outcome", text_or_null(Some(variant))),
            pair("outcome_ref", text_or_null(first_ref(outcome))),
            pair("outcome_reason", text_or_null(reason)),
        ]),
    }
}

/// Имя члена компонента: из снимка рабочего пространства, а без него — слаг
/// идентификатора.
fn member_of(text: &str, tree: &Path, config: &Config) -> Option<String> {
    let fields = record_fields(text);
    let ident = field_value(&fields, "member").and_then(last_ident)?;
    Some(locate::member_name(tree, config, &ident).unwrap_or_else(|| ident.replace('_', "-")))
}

/// Компонент подчинён правилам реестра: его вход — `Macro`.
fn under_rules(text: &str) -> bool {
    let fields = record_fields(text);
    field_value(&fields, "rules")
        .map(locate::rules_entry)
        .as_deref()
        == Some("macro")
}

fn component(text: &str, tree: &Path, config: &Config) -> Reading {
    let fields = record_fields(text);
    let value = |key: &str| field_value(&fields, key);
    let member = member_of(text, tree, config);
    let subsystem = value("subsystem").and_then(|v| locate::taxon_name(v, "Subsystem"));
    let owner = value("owner").and_then(|v| locate::taxon_name(v, "Team"));
    let rules = value("rules").map(locate::rules_entry);
    let status = rules
        .as_deref()
        .and_then(|rules| rules.split(" (").next())
        .unwrap_or("-")
        .to_owned();
    let unknown = |name: &Option<String>| name.clone().unwrap_or_else(|| "?".to_owned());
    Reading {
        status,
        title: format!(
            "{} ({}, {})",
            unknown(&member),
            unknown(&subsystem),
            unknown(&owner)
        ),
        fields: Some(vec![
            pair("member", text_or_null(member)),
            pair("subsystem", text_or_null(subsystem)),
            pair("owner", text_or_null(owner)),
            pair("rules", text_or_null(rules)),
        ]),
    }
}

/// Запись `third_party!`: у неё нет жизненного цикла (статус «-»), заголовок — что даёт пакет, а
/// поле — имя пакета, как в `Cargo.lock`. Поля читает общий разбор записей ([`crate::record`]).
fn third_party(text: &str) -> Reading {
    let fields = record_fields(text);
    let package = field_value(&fields, "package").and_then(string_literal);
    Reading {
        status: "-".to_owned(),
        title: record::title(text),
        fields: Some(vec![pair("package", text_or_null(package))]),
    }
}

/// Параметр меры и поле долга: строка, число, флаг, список; прочее — текстом
/// без пробелов.
fn param(raw: &str) -> Field {
    let raw = raw.trim();
    if raw.starts_with('"') {
        return string_literal(raw).map_or_else(|| Field::Text(raw.to_owned()), Field::Text);
    }
    match raw {
        "true" => return Field::Flag(true),
        "false" => return Field::Flag(false),
        _ => {}
    }
    let digits: String = raw.chars().filter(|c| *c != '_').collect();
    if let Ok(number) = digits.parse::<i64>() {
        return Field::Number(number);
    }
    if raw.starts_with('&') || raw.starts_with('[') {
        return Field::List(list_items(raw).iter().map(|item| param(item)).collect());
    }
    Field::Text(flat(raw))
}

/// Запись известного долга `Known { path, measure, discharge }`: файл, мера,
/// способ погашения и погашающая запись.
fn debt(item: &str) -> Field {
    let (_, parts) = variant_fields(item);
    let part = |key: &str| field_value(&parts, key);
    let discharge = part("discharge").unwrap_or_default();
    Field::Map(vec![
        pair("path", text_or_null(part("path").and_then(string_literal))),
        pair("measure", part("measure").map_or(Field::Null, param)),
        pair("discharge", text_or_null(Some(variant_name(discharge)))),
        pair("ref", text_or_null(first_ref(discharge))),
    ])
}

/// Запись upgrade: статус — действие, заголовок — начало subject.
pub(super) fn upgrade(text: &str) -> Reading {
    let fields = record_fields(text);
    let subject = field_value(&fields, "subject")
        .and_then(string_literal)
        .unwrap_or_default();
    Reading {
        status: Action::of(field_value(&fields, "action")).name().to_owned(),
        title: super::upgrade::subject_head(&subject),
        fields: None,
    }
}

fn rule(text: &str) -> Reading {
    let fields = record_fields(text);
    let value = |key: &str| field_value(&fields, key);
    let (measure, params) = value("measure").map(variant_fields).unwrap_or_default();
    let params: Vec<(String, Field)> = params
        .into_iter()
        .map(|(key, raw)| (key, param(&raw)))
        .collect();
    let known: Option<Vec<Field>> =
        value("known").map(|raw| list_items(raw).iter().map(|item| debt(item)).collect());
    let status = match &known {
        Some(rows) if rows.is_empty() => "clean",
        Some(_) => "debt",
        None => "-",
    };
    let params = Field::Map(params);
    let title = if matches!(&params, Field::Map(pairs) if pairs.is_empty()) {
        measure.clone()
    } else {
        format!("{measure} {}", params.inline())
    };
    Reading {
        status: status.to_owned(),
        title,
        fields: Some(vec![
            pair("origin", text_or_null(value("origin").and_then(slug_of))),
            pair("measure", text_or_null(Some(measure))),
            pair("params", params),
            pair("known", known.map_or(Field::Null, Field::List)),
        ]),
    }
}

/// Связи, которых запись не называет: член компонента (из его поля), правила,
/// что судят компонент со входом `Macro`, и компоненты, что подчинены
/// правилу. `entries` — все записи реестра: (вид, slug, текст).
pub(super) fn links(
    kind: &str,
    text: &str,
    entries: &[(String, String, String)],
    tree: &Path,
    config: &Config,
) -> (Vec<Edge>, Vec<Edge>) {
    let (mut outgoing, mut incoming) = (Vec::new(), Vec::new());
    let derived = |kind: &str, id: &String| Edge {
        kind: kind.to_owned(),
        id: id.clone(),
        via: Some(RULES_ENTRY),
    };
    match kind {
        "component" => {
            if let Some(member) = member_of(text, tree, config) {
                outgoing.push(Edge {
                    kind: "member".to_owned(),
                    id: member,
                    via: None,
                });
            }
            if under_rules(text) {
                outgoing.extend(
                    entries
                        .iter()
                        .filter(|(entry, ..)| entry == "rule")
                        .map(|(_, id, _)| derived("rule", id)),
                );
            }
        }
        "rule" => incoming.extend(
            entries
                .iter()
                .filter(|(entry, _, record)| entry == "component" && under_rules(record))
                .map(|(_, id, _)| derived("component", id)),
        ),
        _ => {}
    }
    (outgoing, incoming)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json_read;

    fn read_in_empty_tree(kind: &str, text: &str) -> Reading {
        // Дерево без снимка: компонент называет член по слагу идентификатора.
        read(kind, text, Path::new("/nonexistent"), &Config::default()).expect("вид с полями")
    }

    fn field<'a>(reading: &'a Reading, key: &str) -> &'a Field {
        let fields = reading.fields.as_ref().expect("поля вида");
        &fields.iter().find(|(name, _)| name == key).expect(key).1
    }

    /// JSON полей — один корректный объект при кавычках, обратной косой
    /// черте и переводе строки в значениях.
    #[test]
    fn fields_render_as_one_well_formed_json_object() {
        let pairs = vec![
            pair("text", Field::Text("a \"b\" \\ c\nd".to_owned())),
            pair("none", Field::Null),
            pair(
                "rows",
                Field::List(vec![Field::Map(vec![
                    pair("n", Field::Number(3)),
                    pair("on", Field::Flag(true)),
                ])]),
            ),
        ];
        let parsed = json_read::parse(&pairs_json(&pairs)).expect("корректный JSON");
        assert_eq!(
            parsed.get("text").and_then(json_read::Value::as_str),
            Some("a \"b\" \\ c\nd")
        );
        assert_eq!(parsed.get("none"), Some(&json_read::Value::Null));
        let rows = parsed.get("rows").and_then(json_read::Value::as_array);
        assert_eq!(rows.map(<[_]>::len), Some(1));
    }

    /// Заявка читается по значениям: комментарий с другим сроком и исходом
    /// поля не подменяет, исход называет запись, на которую ссылается.
    #[test]
    fn an_intake_reads_values_and_not_comments() {
        let reading = read_in_empty_tree(
            "intake",
            "// due: date!(2020, 1, 1)\n// outcome: IntakeOutcome::Open\n\
             dacc_work::intake!(\"i-x\",\n    title: NonEmptyStr::new(\"Заявка\"),\n    \
             kind: IntakeKind::Question,\n    owner: crate::admission::a_maintainer,\n    \
             opened: date!(2026, 1, 2),\n    due: date!(2026, 12, 31),\n    \
             outcome: IntakeOutcome::Answered { by: KnowledgeRef::Rfc(crate::rfc::rfc_0003) },\n);",
        );
        assert_eq!(reading.status, "Answered");
        assert_eq!(reading.title, "Заявка");
        assert_eq!(field(&reading, "due").json(), "\"2026-12-31\"");
        assert_eq!(field(&reading, "kind").json(), "\"Question\"");
        assert_eq!(field(&reading, "outcome_ref").json(), "\"rfc-0003\"");
        assert_eq!(field(&reading, "source").json(), "null");
    }

    /// Нечитаемая запись не роняет чтение: статус «-», поля — `null`.
    #[test]
    fn an_unreadable_record_degrades_to_nulls() {
        for kind in ["intake", "component", "rule"] {
            let reading = read_in_empty_tree(kind, "not a record at all");
            assert_eq!(reading.status, "-", "{kind}");
            let fields = reading.fields.expect("поля вида");
            let nulls = fields
                .iter()
                .filter(|(_, field)| matches!(field, Field::Null))
                .count();
            assert!(nulls >= 3, "{kind}: {nulls}");
        }
    }

    /// Известный долг читается строками: файл, мера числом, способ погашения
    /// и погашающая запись; запятая в пути и вторая строка не теряются.
    #[test]
    fn a_rule_lists_every_known_debt_row() {
        let reading = read_in_empty_tree(
            "rule",
            "dacc_work::rule!(\"r-x\",\n    origin: crate::adr::adr_2026_001,\n    \
             measure: dacc_rules::Measure::FileLines { limit: 500, test_limit: 1_000 },\n    \
             known: &[\n        dacc_work::Known { path: \"a.rs\", measure: 510, discharge: \
             dacc_work::DebtDischarge::ByWork(crate::work::w_a) },\n        \
             dacc_work::Known { path: \"b, c.rs\", measure: 7, discharge: \
             dacc_work::DebtDischarge::ByDebt(crate::debt::d_b) },\n    ],\n);",
        );
        assert_eq!(reading.status, "debt");
        assert_eq!(reading.title, "FileLines limit=500 test_limit=1000");
        let Field::List(rows) = field(&reading, "known") else {
            panic!("known не список");
        };
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[1].json(),
            "{\"path\": \"b, c.rs\", \"measure\": 7, \"discharge\": \"ByDebt\", \"ref\": \"d-b\"}"
        );
    }

    /// Выведенная связь называет, откуда она; названная текстом — нет.
    #[test]
    fn an_edge_names_its_origin_only_when_derived() {
        let named = Edge::named("work", "w-1");
        assert_eq!(named.to_string(), "work w-1");
        assert_eq!(
            edges_json(&[named]),
            "{\"kind\": \"work\", \"id\": \"w-1\"}"
        );
        let derived = Edge {
            kind: "rule".to_owned(),
            id: "r-1".to_owned(),
            via: Some(RULES_ENTRY),
        };
        assert_eq!(derived.to_string(), "rule r-1 (via rules entry)");
        assert!(edges_json(&[derived]).ends_with("\"via\": \"rules-entry\"}"));
    }
}
