//! Проекции `dacc.rules` и `dacc.allow` (§4): TSV, первая строка — комментарий.

use crate::measure::MeasureBuf;
use crate::params::parse_number;
use crate::reach;

/// Первая строка обеих проекций.
pub const PROJECTION_HEADER: &str = "# порождено cargo dacc emit rules — не править";

/// Правило: идентификатор записи реестра, мера, охват (члены и область) и тестовые пути.
///
/// Охват и тестовые пути лежат в правиле, а не в мере (`reach.rs`): прежняя запись без них остаётся
/// той же. Правило собирают [`Rule::new`] и `with_*`, а не литералом: поля правила будут не
/// последними.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Rule {
    /// Идентификатор записи, например `r-file-size`.
    pub id: String,
    /// Что правило измеряет.
    pub measure: MeasureBuf,
    /// Шаблоны имён пакетов членов, в которых правило действует (`members.rs`: `*`, `?`, `!` первым
    /// знаком исключает; имя без знаков значит то же, что прежде); пусто — во всех.
    pub members: Vec<String>,
    /// Шаблоны путей от каталога члена у мер без собственной области; пусто — все файлы. У мер с
    /// собственной областью (`ForbiddenPattern`, `MarkerNear`, `PatternInventory`) область — параметр
    /// меры, и это поле пусто.
    pub scope: Vec<String>,
    /// Шаблоны путей от каталога члена, которые правило считает тестовыми вдобавок к встроенным
    /// (каталог `tests/`, `tests.rs`, `*_tests.rs`); только включающие. Пусто — одна встроенная
    /// классификация. Поле принимают меры, различающие тесты (`FileLines`, `TestLocality` и меры с
    /// шаблоном при `production_only`); остальные отказывают.
    pub tests: Vec<String>,
}

impl Rule {
    /// Правило без охвата и тестовых путей: во всех членах, по всем файлам, встроенная
    /// классификация тестов.
    pub fn new(id: impl Into<String>, measure: MeasureBuf) -> Rule {
        Rule {
            id: id.into(),
            measure,
            members: Vec::new(),
            scope: Vec::new(),
            tests: Vec::new(),
        }
    }

    /// То же правило в членах `members`. Не проверяет имена: проверка — [`Rule::validate`].
    #[must_use]
    pub fn with_members(mut self, members: &[&str]) -> Rule {
        self.members = members.iter().map(|m| (*m).to_owned()).collect();
        self
    }

    /// То же правило с областью `scope` у меры без собственной области. Не проверяет шаблоны.
    #[must_use]
    pub fn with_scope(mut self, scope: &[&str]) -> Rule {
        self.scope = scope.iter().map(|g| (*g).to_owned()).collect();
        self
    }

    /// То же правило с тестовыми путями `tests` вдобавок к встроенным. Не проверяет шаблоны.
    #[must_use]
    pub fn with_tests(mut self, tests: &[&str]) -> Rule {
        self.tests = tests.iter().map(|g| (*g).to_owned()).collect();
        self
    }

    /// Проверка параметров меры, охвата и тестовых путей тем же кодом, что читает проекцию: шаблон,
    /// пометка, область и атрибут разбираются; члены названы как пакеты и не повторяются; область
    /// есть только у мер файлов, члены — только у мер, что судят крейт; тестовые пути — только
    /// включающие шаблоны и только у мер, которые различают тесты.
    ///
    /// # Errors
    ///
    /// Мера, охват или тестовые пути негодны по любому из перечисленных условий.
    pub fn validate(&self) -> Result<(), String> {
        self.measure.validate()?;
        reach::validate(self)
    }

    /// Область правила в том виде, как она записана (`!` в начале — исключение): область меры либо
    /// область охвата; `None` — правило смотрит все файлы. Калитка называет её в отказе о правиле,
    /// которое не выбирает ни одного файла.
    #[must_use]
    pub fn scope_globs(&self) -> Option<Vec<&str>> {
        self.measure.scope().or_else(|| {
            (!self.scope.is_empty()).then(|| self.scope.iter().map(String::as_str).collect())
        })
    }
}

/// Строка `dacc.allow`: известный долг одного файла.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowEntry {
    /// Идентификатор правила.
    pub rule: String,
    /// Путь от каталога крейта, с `/`.
    pub path: String,
    /// Замороженная мера файла.
    pub measure: usize,
    /// Чем долг погашается: `w-slug` или `debt:ID`.
    pub discharge: String,
}

/// Разбор `dacc.rules`. Строки-комментарии (`#`) пропускаются.
///
/// # Errors
///
/// Пустая строка, неверное число полей, неверный или повторный идентификатор, неверная мера,
/// неверный охват или неверные тестовые пути; текст ошибки называет номер строки.
pub fn parse_rules(text: &str) -> Result<Vec<Rule>, String> {
    let mut rules: Vec<Rule> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.starts_with('#') {
            continue;
        }
        let at = |what: String| format!("line {}: {what}", index + 1);
        let fields: Vec<&str> = line.split('\t').collect();
        if !(2..=3).contains(&fields.len()) {
            return Err(at(format!(
                "expected 2 or 3 tab-separated fields, found {}",
                fields.len()
            )));
        }
        check_id(fields[0]).map_err(at)?;
        // Третье поле, если оно есть, не бывает пустым: у мер без параметров его нет вовсе.
        let params = fields.get(2).copied();
        if params == Some("") {
            return Err(at("empty parameter field".to_owned()));
        }
        let split = reach::split(fields[1], params.unwrap_or("")).map_err(at)?;
        let measure = MeasureBuf::parse(fields[1], &split.measure).map_err(at)?;
        if rules.iter().any(|rule| rule.id == fields[0]) {
            return Err(at(format!("duplicate rule `{}`", fields[0])));
        }
        let mut rule = Rule::new(fields[0], measure);
        rule.members = split.members;
        rule.scope = split.scope;
        rule.tests = split.tests;
        rule.validate().map_err(at)?;
        rules.push(rule);
    }
    Ok(rules)
}

/// Вывод `dacc.rules`: комментарий и по строке на правило, в данном порядке.
#[must_use]
pub fn render_rules(rules: &[Rule]) -> String {
    let mut out = format!("{PROJECTION_HEADER}\n");
    for rule in rules {
        out.push_str(&rule.id);
        out.push('\t');
        out.push_str(rule.measure.kind());
        let mut parts = Vec::new();
        let params = rule.measure.params();
        if !params.is_empty() {
            parts.push(params);
        }
        parts.extend(reach::render(rule));
        if !parts.is_empty() {
            out.push('\t');
            out.push_str(&parts.join(","));
        }
        out.push('\n');
    }
    out
}

/// Разбор `dacc.allow`: ровно четыре поля `правило, путь, мера, погашение`.
///
/// # Errors
///
/// Строка без четырёх полей или с неверным идентификатором, путём, мерой либо погашением;
/// текст ошибки называет номер строки.
pub fn parse_allow(text: &str) -> Result<Vec<AllowEntry>, String> {
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.starts_with('#') {
            continue;
        }
        let at = |what: String| format!("line {}: {what}", index + 1);
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 4 {
            return Err(at(format!(
                "expected 4 tab-separated fields, found {}",
                fields.len()
            )));
        }
        check_id(fields[0]).map_err(at)?;
        check_path(fields[1]).map_err(at)?;
        let measure = parse_number("measure", fields[2]).map_err(at)?;
        check_discharge(fields[3]).map_err(at)?;
        entries.push(AllowEntry {
            rule: fields[0].to_owned(),
            path: fields[1].to_owned(),
            measure,
            discharge: fields[3].to_owned(),
        });
    }
    Ok(entries)
}

/// Вывод `dacc.allow`: комментарий и по строке на запись, в данном порядке.
#[must_use]
pub fn render_allow(entries: &[AllowEntry]) -> String {
    let mut out = format!("{PROJECTION_HEADER}\n");
    for e in entries {
        for field in [&e.rule, &e.path] {
            out.push_str(field);
            out.push('\t');
        }
        out.push_str(&e.measure.to_string());
        out.push('\t');
        out.push_str(&e.discharge);
        out.push('\n');
    }
    out
}

fn check_id(id: &str) -> Result<(), String> {
    let ok = !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if ok {
        Ok(())
    } else {
        Err(format!("invalid rule id `{id}`"))
    }
}

fn check_path(path: &str) -> Result<(), String> {
    let ok = !path.contains(char::is_whitespace)
        && !path.contains('\\')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..");
    if ok {
        Ok(())
    } else {
        Err(format!("invalid path `{path}`"))
    }
}

fn check_discharge(discharge: &str) -> Result<(), String> {
    let ok = !discharge.is_empty() && !discharge.contains(char::is_whitespace);
    if ok {
        Ok(())
    } else {
        Err(format!("invalid discharge `{discharge}`"))
    }
}
