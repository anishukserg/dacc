//! Проекции `dacc.rules` и `dacc.allow` (§4): TSV, первая строка — комментарий.

use crate::measure::MeasureBuf;
use crate::params::parse_number;

/// Первая строка обеих проекций.
pub const PROJECTION_HEADER: &str = "# порождено cargo dacc emit rules — не править";

/// Правило: идентификатор записи реестра и мера.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Идентификатор записи, например `r-file-size`.
    pub id: String,
    /// Что правило измеряет.
    pub measure: MeasureBuf,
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

/// Разбор `dacc.rules`. Строки-комментарии (`#`) пропускаются; пустая строка, неверное число
/// полей, неверный идентификатор, повтор идентификатора и неверная мера — ошибка.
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
        let measure = MeasureBuf::parse(fields[1], params.unwrap_or("")).map_err(at)?;
        if rules.iter().any(|rule| rule.id == fields[0]) {
            return Err(at(format!("duplicate rule `{}`", fields[0])));
        }
        rules.push(Rule {
            id: fields[0].to_owned(),
            measure,
        });
    }
    Ok(rules)
}

/// Вывод `dacc.rules`: комментарий и по строке на правило, в данном порядке.
pub fn render_rules(rules: &[Rule]) -> String {
    let mut out = format!("{PROJECTION_HEADER}\n");
    for rule in rules {
        out.push_str(&rule.id);
        out.push('\t');
        out.push_str(rule.measure.kind());
        let params = rule.measure.params();
        if !params.is_empty() {
            out.push('\t');
            out.push_str(&params);
        }
        out.push('\n');
    }
    out
}

/// Разбор `dacc.allow`: ровно четыре поля `правило, путь, мера, погашение`.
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
pub fn render_allow(entries: &[AllowEntry]) -> String {
    let mut out = format!("{PROJECTION_HEADER}\n");
    for e in entries {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            e.rule, e.path, e.measure, e.discharge
        ));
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
