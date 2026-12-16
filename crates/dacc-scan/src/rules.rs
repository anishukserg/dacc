//! Записи правил о форме дерева (срез s-rules-entry, решения 56 и 60): скан
//! разбирает вызов `rule!` синтаксическим деревом и отдаёт данные для
//! проекций `dacc.rules` и `dacc.allow`, а реестру — модуль `rule` со
//! ссылками `RuleRef` и сверку исполнителей долга.
//!
//! Скан читает только литералы записи: меру и её параметры, путь, записанную
//! меру и работу-исполнителя. Всё, что не литерал, — отказ с именем файла:
//! проекция не может зависеть от значения, которое скан не видит. Ссылки
//! записи (`origin`, исполнитель долга) судит компилятор.
//!
//! Каталога `rule` может не быть: реестр без правил — пустой реестр, а не
//! ошибка.

use std::{collections::HashSet, fmt::Write as _, path::Path};

use quote::ToTokens;
use syn::{parse::ParseStream, Expr, ExprLit, Ident, Lit, LitStr, Member, Token};

use crate::{debt, graph, plan, ScanError, ScannedSlug, Status};

mod inventory;
mod measure;
mod reach;
use measure::measure_of;

/// Правило реестра: данные проекции `dacc.rules` и долга для `dacc.allow`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedRule {
    /// Идентификатор: имя файла записи.
    pub id: String,
    /// Путь файла записи, как его видел скан.
    pub file: String,
    /// Имя меры в проекции: `file-lines`, `no-mod-rs`, …
    pub measure_kind: String,
    /// Параметры меры в проекции: `limit=500,test_limit=1000`; без параметров — пусто.
    pub measure_params: String,
    /// Известный долг в порядке записи.
    pub known: Vec<ScannedKnown>,
    /// Закрепления правила `PatternInventory` в порядке записи; у остальных мер пусто. Не долг:
    /// в `debt_capacity` не входят.
    pub inventory: Vec<ScannedPin>,
    /// Члены, в которых правило действует: шаблоны имён пакетов (`*`, `?`, `!` первым знаком
    /// исключает; имя без знаков значит то же, что прежде); пусто — во всех. Каждый элемент выбирает
    /// члена снимка рабочего пространства, иначе скан реестра отказывает.
    pub members: Vec<String>,
    /// Область у мер без собственной области: шаблоны путей от каталога члена; пусто — все файлы.
    /// У мер с собственной областью поле пусто, а область лежит в параметрах меры.
    pub scope: Vec<String>,
    /// Тестовые пути: шаблоны путей от каталога члена, которые правило считает тестовыми вдобавок к
    /// встроенным; только включающие, пусто — одна встроенная классификация. Поле принимают
    /// `FileLines`, `TestLocality` и меры с шаблоном при `production_only`.
    pub tests: Vec<String>,
}

/// Закрепление файла правилом `PatternInventory`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedPin {
    /// Путь файла от корня рабочего пространства.
    pub path: String,
    /// Допустимое число вхождений шаблона; всегда положительное.
    pub count: usize,
}

/// Запись известного долга правила.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedKnown {
    /// Путь файла от корня рабочего пространства.
    pub path: String,
    /// Записанная мера файла; всегда положительная.
    pub measure: usize,
    /// Погашение: идентификатор работы (`w-split-gate`) или `debt:<id>` долга продукта.
    pub discharge: String,
}

/// Сканирует каталог `rule` реестра. Нет каталога — нет правил.
///
/// # Errors
///
/// Каталог или файл правила не читается либо запись правила нарушает форму.
pub fn scan_rules(registry_dir: &Path) -> Result<Vec<ScannedRule>, ScanError> {
    let dir = registry_dir.join("rule");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut rules = Vec::new();
    for entry in plan::scan_plan(&dir, &plan::RULES)? {
        let text =
            std::fs::read_to_string(&entry.file).map_err(|e| ScanError::Io(e.to_string()))?;
        rules.push(parse_rule(&text, &entry.slug, &entry.file, registry_dir)?);
    }
    reach::check_members(registry_dir, &rules)?;
    Ok(rules)
}

/// Порождает правила реестра: модули, ссылки, список и сверку исполнителей
/// долга. Каждое правило проходит `scan_rules`, поэтому негодная запись
/// останавливает и порождение.
pub(crate) fn emit(registry_dir: &Path) -> Result<String, ScanError> {
    let rules = scan_rules(registry_dir)?;
    let entries: Vec<ScannedSlug> = rules
        .iter()
        .map(|rule| ScannedSlug {
            slug: rule.id.clone(),
            status: Status::Draft,
            file: rule.file.clone(),
        })
        .collect();
    let mut code = plan::emit_plan(&entries, &plan::RULES);
    code.push_str(&emit_checks(&rules));
    // Правила о графе рабочего пространства судятся по снимку, а не файлами крейта.
    code.push_str(&graph::emit_checks(registry_dir, &rules)?);
    Ok(code)
}

/// Утверждение «исполнитель каждой записи долга жив» на правило с долгом и, для
/// каждого погашения долгом продукта, отдельное утверждение, чьё сообщение
/// называет долг: закрытый долг не должен прятаться за общим отказом правила.
/// Вычисляет их компилятор по свёртке журнала и таблице `debt::STATUS`.
fn emit_checks(rules: &[ScannedRule]) -> String {
    let mut out = String::new();
    for rule in rules.iter().filter(|rule| !rule.known.is_empty()) {
        if out.is_empty() {
            out.push_str(
                "// The discharge of every known debt is live: the work is not abandoned, the product debt is open — the compiler evaluates it.\n",
            );
        }
        let ident = dacc_core::anchor_rules::slug_ident(&rule.id);
        let _ = writeln!(
            out,
            "const _: () = assert!(dacc_work::rule_discharges_live(&{ident}::RULE, WORK_STATES, debt::STATUS), \"dacc: the rule {id} names an abandoned or unknown discharge work or a closed or unknown product debt\");",
            id = rule.id
        );
        for known in &rule.known {
            let Some(debt_id) = known.discharge.strip_prefix("debt:") else {
                continue;
            };
            let message = format!(
                "dacc: the rule {} discharges the known debt {} by the product debt {debt_id}, which is closed or not in the debt registry",
                rule.id, known.path
            );
            let _ = writeln!(
                out,
                "const _: () = assert!(dacc_work::debt_is_open(debt::{}, debt::STATUS), {message:?});",
                debt::const_ident(debt_id)
            );
        }
    }
    out
}

/// Разбор одного файла записи.
fn parse_rule(
    text: &str,
    id: &str,
    file: &str,
    registry_dir: &Path,
) -> Result<ScannedRule, ScanError> {
    let fail = |detail: String| ScanError::parse(file, detail);
    let ast = syn::parse_file(text).map_err(|e| ScanError::syntax(file, text, &e))?;
    let mac = ast
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Macro(m) if last_ident(&m.mac.path).is_some_and(|i| i == "rule") => {
                Some(&m.mac)
            }
            _ => None,
        })
        .ok_or_else(|| fail("no rule! call found".to_owned()))?;
    let fields = syn::parse::Parser::parse2(parse_fields, mac.tokens.clone())
        .map_err(|e| ScanError::syntax(file, text, &e))?;

    let mut seen: HashSet<String> = HashSet::new();
    let (mut measure, mut known, mut pins) = (None, None, None);
    let (mut members, mut scope, mut tests) = (None, None, None);
    for (name, value) in &fields {
        if !seen.insert(name.to_string()) {
            return Err(fail(format!("duplicate field `{name}`")));
        }
        match name.to_string().as_str() {
            "origin" => {}
            "measure" => measure = Some(value),
            "known" => known = Some(value),
            "inventory" => pins = Some(value),
            "members" => members = Some(value),
            "scope" => scope = Some(value),
            "tests" => tests = Some(value),
            other => return Err(fail(format!("unknown field `{other}` of rule!"))),
        }
    }
    for field in ["origin", "measure", "known"] {
        if !seen.contains(field) {
            return Err(fail(format!("missing field `{field}` of rule!")));
        }
    }
    if pins.is_some() || members.is_some() || scope.is_some() || tests.is_some() {
        reach::check_order(&fields, &fail)?;
    }
    let (measure_kind, measure_params) = measure_of(measure.expect("checked"), &fail)?;
    let known = known_of(known.expect("checked"), registry_dir, &fail)?;
    let inventory = match pins {
        Some(expr) => inventory::pins_of(expr, &fail)?,
        None => Vec::new(),
    };
    inventory::check_belonging(&measure_kind, known.len(), inventory.len(), &fail)?;
    graph::check_known(&measure_kind, &measure_params, &known, &fail)?;
    let members = members
        .map(|expr| reach::reach_list("members", expr, &fail))
        .transpose()?
        .unwrap_or_default();
    let scope = scope
        .map(|expr| reach::reach_list("scope", expr, &fail))
        .transpose()?
        .unwrap_or_default();
    let tests = tests
        .map(|expr| reach::reach_list("tests", expr, &fail))
        .transpose()?
        .unwrap_or_default();
    if !members.is_empty() || !scope.is_empty() || !tests.is_empty() {
        let buf = dacc_rules::MeasureBuf::parse(&measure_kind, &measure_params).map_err(fail)?;
        reach::check_belonging(&buf, (&members, &scope, &tests), &fail)?;
    }
    Ok(ScannedRule {
        id: id.to_owned(),
        file: file.to_owned(),
        measure_kind,
        measure_params,
        known,
        inventory,
        members,
        scope,
        tests,
    })
}

/// `"<id>", name: expr, …` — тело вызова `rule!`.
fn parse_fields(input: ParseStream<'_>) -> syn::Result<Vec<(Ident, Expr)>> {
    input.parse::<LitStr>()?;
    let mut fields = Vec::new();
    while !input.is_empty() {
        input.parse::<Token![,]>()?;
        if input.is_empty() {
            break;
        }
        let name: Ident = input.parse()?;
        input.parse::<Token![:]>()?;
        fields.push((name, input.parse::<Expr>()?));
    }
    Ok(fields)
}

fn last_ident(path: &syn::Path) -> Option<&Ident> {
    path.segments.last().map(|segment| &segment.ident)
}

/// Предпоследний сегмент пути: `Measure` в `dacc_rules::Measure::NoModRs`.
fn parent_ident(path: &syn::Path) -> Option<&Ident> {
    let count = path.segments.len();
    count
        .checked_sub(2)
        .and_then(|at| path.segments.iter().nth(at))
        .map(|segment| &segment.ident)
}

fn tokens(expr: &impl ToTokens) -> String {
    expr.to_token_stream().to_string()
}

/// Положительное целое число из литерала. Всё, что не литерал, и ноль — отказ.
fn number(what: &str, expr: &Expr, fail: &dyn Fn(String) -> ScanError) -> Result<usize, ScanError> {
    let value = count(what, expr, fail)?;
    if value == 0 {
        return Err(fail(format!(
            "{what} is zero: a zero measure expresses nothing"
        )));
    }
    Ok(value)
}

/// Целое число из литерала; ноль — значение. Всё, что не литерал, — отказ.
fn count(what: &str, expr: &Expr, fail: &dyn Fn(String) -> ScanError) -> Result<usize, ScanError> {
    let Expr::Lit(ExprLit {
        lit: Lit::Int(int), ..
    }) = expr
    else {
        return Err(fail(format!(
            "{what} must be an integer literal, found `{}`",
            tokens(expr)
        )));
    };
    int.base10_parse()
        .map_err(|_| fail(format!("{what} is not a number in range: `{int}`")))
}

/// Записи известного долга из выражения `&[Known { … }, …]`.
fn known_of(
    expr: &Expr,
    registry_dir: &Path,
    fail: &dyn Fn(String) -> ScanError,
) -> Result<Vec<ScannedKnown>, ScanError> {
    let list = match expr {
        Expr::Reference(r) => &*r.expr,
        other => other,
    };
    let Expr::Array(array) = list else {
        return Err(fail(format!(
            "known must be a literal list `&[…]`, found `{}`",
            tokens(expr)
        )));
    };
    let mut found: Vec<ScannedKnown> = Vec::new();
    for element in &array.elems {
        let entry = known_entry(element, registry_dir, fail)?;
        if found.iter().any(|other| other.path == entry.path) {
            return Err(fail(format!("duplicate known path `{}`", entry.path)));
        }
        found.push(entry);
    }
    Ok(found)
}

fn known_entry(
    expr: &Expr,
    registry_dir: &Path,
    fail: &dyn Fn(String) -> ScanError,
) -> Result<ScannedKnown, ScanError> {
    let Expr::Struct(entry) = expr else {
        return Err(fail(format!(
            "a known entry must be a `Known {{ … }}` literal, found `{}`",
            tokens(expr)
        )));
    };
    if entry.rest.is_some() || last_ident(&entry.path).is_none_or(|name| name != "Known") {
        return Err(fail(format!(
            "a known entry must be a `Known {{ … }}` literal, found `{}`",
            tokens(expr)
        )));
    }
    let (mut path, mut measure, mut discharge) = (None, None, None);
    for field in &entry.fields {
        let Member::Named(name) = &field.member else {
            return Err(fail("known fields must be named".to_owned()));
        };
        let slot = match name.to_string().as_str() {
            "path" => &mut path,
            "measure" => &mut measure,
            "discharge" => &mut discharge,
            other => return Err(fail(format!("unknown field `{other}` of Known"))),
        };
        if slot.replace(&field.expr).is_some() {
            return Err(fail(format!("duplicate field `{name}` of Known")));
        }
    }
    let missing = |name: &str| fail(format!("missing field `{name}` of Known"));
    let path = path.ok_or_else(|| missing("path"))?;
    let measure = measure.ok_or_else(|| missing("measure"))?;
    let discharge = discharge.ok_or_else(|| missing("discharge"))?;

    let path = path_literal("a known entry", path, fail)?;
    Ok(ScannedKnown {
        measure: number(&format!("the measure of `{path}`"), measure, fail)?,
        discharge: discharge_of(discharge, registry_dir, fail)?,
        path,
    })
}

/// Путь файла записи — непустой строковый литерал без управляющих символов; `owner` называет запись
/// в отказе: «a known entry», «an inventory entry».
fn path_literal(
    owner: &str,
    expr: &Expr,
    fail: &dyn Fn(String) -> ScanError,
) -> Result<String, ScanError> {
    let Expr::Lit(ExprLit {
        lit: Lit::Str(path),
        ..
    }) = expr
    else {
        return Err(fail(format!(
            "the path of {owner} must be a string literal, found `{}`",
            tokens(expr)
        )));
    };
    let path = path.value();
    // Проекция — строки TSV: путь с управляющим символом её разорвал бы.
    if path.is_empty() || path.chars().any(char::is_control) {
        return Err(fail(format!(
            "the path of {owner} is empty or has a control character: {path:?}"
        )));
    }
    Ok(path)
}

/// Погашение из `DebtDischarge::ByWork(crate::work::w_slug)` или
/// `DebtDischarge::ByDebt(crate::debt::TD_X)`. Работа: идентификатор — имя
/// константы с дефисами вместо подчёркиваний (slug не содержит подчёркиваний,
/// отображение обратимо), файл работы обязан быть. Долг продукта: идентификатор
/// берётся из файла `debt_ids` (имя константы необратимо), проекция — `debt:<id>`.
fn discharge_of(
    expr: &Expr,
    registry_dir: &Path,
    fail: &dyn Fn(String) -> ScanError,
) -> Result<String, ScanError> {
    let unsupported = || {
        fail(format!(
            "discharge must be `DebtDischarge::ByWork(crate::work::<work>)` or `DebtDischarge::ByDebt(crate::debt::<DEBT>)`, found `{}`",
            tokens(expr)
        ))
    };
    let Expr::Call(call) = expr else {
        return Err(unsupported());
    };
    let args: Vec<&Expr> = call.args.iter().collect();
    let (Expr::Path(func), [Expr::Path(work)]) = (&*call.func, args.as_slice()) else {
        return Err(unsupported());
    };
    let (kind, parent) = match last_ident(&func.path).map(Ident::to_string).as_deref() {
        Some("ByWork") => ("work", "work"),
        Some("ByDebt") => ("debt", "debt"),
        _ => return Err(unsupported()),
    };
    if parent_ident(&work.path).is_none_or(|found| found != parent) {
        return Err(unsupported());
    }
    if kind == "debt" {
        let ident = last_ident(&work.path)
            .map(Ident::to_string)
            .ok_or_else(unsupported)?;
        return match debt::id_of(registry_dir, &ident)? {
            Ok(id) => Ok(format!("debt:{id}")),
            Err(reason) => Err(fail(format!(
                "the discharge names the product debt `{ident}`, {reason}"
            ))),
        };
    }
    let slug = last_ident(&work.path)
        .map(|ident| ident.to_string().replace('_', "-"))
        .ok_or_else(unsupported)?;
    if !registry_dir
        .join("work")
        .join(format!("{slug}.rs"))
        .is_file()
    {
        return Err(fail(format!(
            "the discharge names the work `{slug}`, which is not in the registry"
        )));
    }
    Ok(slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule_text(measure: &str, known: &str) -> String {
        format!("dacc_work::rule!(\"r-x\", origin: crate::adr::a, measure: {measure}, known: {known},);")
    }

    fn parse(text: &str) -> Result<ScannedRule, ScanError> {
        parse_rule(text, "r-x", "rule/r-x.rs", Path::new("/no/such/registry"))
    }

    #[test]
    fn a_rule_without_debt_needs_no_registry_files() {
        let rule = parse(&rule_text("dacc_rules::Measure::NoModRs", "&[]")).unwrap();
        assert_eq!(rule.measure_kind, "no-mod-rs");
        assert_eq!(rule.known, Vec::new());
    }

    #[test]
    fn missing_and_unknown_fields_are_refused() {
        let text = "dacc_work::rule!(\"r-x\", origin: crate::adr::a, known: &[],);";
        assert!(parse(text).unwrap_err().to_string().contains("measure"));
        let text =
            rule_text("dacc_rules::Measure::NoModRs", "&[]").replace("known:", "extra: 1, known:");
        assert!(parse(&text).unwrap_err().to_string().contains("extra"));
    }

    #[test]
    fn checks_do_not_swallow_assertions() {
        let rule = ScannedRule {
            id: "r-x".into(),
            file: "f".into(),
            measure_kind: "no-mod-rs".into(),
            measure_params: String::new(),
            known: vec![ScannedKnown {
                path: "a".into(),
                measure: 1,
                discharge: "w-a".into(),
            }],
            inventory: Vec::new(),
            members: Vec::new(),
            scope: Vec::new(),
            tests: Vec::new(),
        };
        let code = emit_checks(&[rule]);
        crate::tests::assert_no_swallowed_checks("rule checks", &code);
        assert!(
            code.contains("rule_discharges_live(&r_x::RULE, WORK_STATES, debt::STATUS)"),
            "{code}"
        );
        assert_eq!(emit_checks(&[]), "");
    }

    /// Погашение долгом продукта получает своё утверждение с именем долга.
    #[test]
    fn debt_discharge_gets_its_own_named_assertion() {
        let rule = ScannedRule {
            id: "r-x".into(),
            file: "f".into(),
            measure_kind: "no-mod-rs".into(),
            measure_params: String::new(),
            known: vec![ScannedKnown {
                path: "a".into(),
                measure: 1,
                discharge: "debt:TD-2026-1".into(),
            }],
            inventory: Vec::new(),
            members: Vec::new(),
            scope: Vec::new(),
            tests: Vec::new(),
        };
        let code = emit_checks(&[rule]);
        crate::tests::assert_no_swallowed_checks("debt checks", &code);
        assert!(
            code.contains("debt_is_open(debt::TD_2026_1, debt::STATUS)"),
            "{code}"
        );
        assert!(code.contains("by the product debt TD-2026-1"), "{code}");
    }
}
