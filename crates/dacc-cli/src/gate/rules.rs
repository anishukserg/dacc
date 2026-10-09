//! Шаг 6 калитки: правила о форме дерева (решения 56 и 60, ADR-2026-060).
//! Калитка — судья: она сканирует каждого члена рабочего пространства тем же
//! кодом вердикта `dacc-rules`, что и макрос `check_crate!()`, и не опирается ни
//! на артефакты сборки, ни на время изменения файлов — перезапись файла на
//! месте со старым временем не прячет нарушение. Заодно требует вызов макроса в
//! корне каждого члена, если запись компонента его не освобождает.
//!
//! Предмет шага — проекция `dacc.rules` в корне дерева. Нет ни её, ни каталога
//! записей `rule` — у шага нет предмета, он называется невыполненным. Записи
//! без проекции — отказ. Нет снимка рабочего пространства — членов не назвать:
//! шаг тоже невыполненный, и вывод говорит об этом. Нечитаемый вход — отказ.

use super::{fail, Fail, Gate};
use crate::record;
use dacc_rules::{AllowEntry, Rule};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Файл проекции правил в корне дерева.
const RULES_FILE: &str = "dacc.rules";

/// Список исключений в каталоге члена.
const ALLOW_FILE: &str = "dacc.allow";

/// Строка снимка: нужны имя, каталог и корневой файл цели.
struct Member {
    name: String,
    dir: String,
    root: String,
}

/// Что запись компонента говорит о вызове макроса.
#[derive(PartialEq)]
enum Entry {
    Macro,
    Exempt,
}

impl Gate {
    /// Шаг 6: правила проекции проходят все члены, а у не освобождённых членов
    /// в корне стоит вызов `check_crate!(`. Все нарушения — одним перечнем.
    /// Известный долг члена сверяется строгим храповиком `dacc-rules` (решение 40):
    /// рост меры, молчаливое уменьшение, погашенная запись остаются ошибками.
    #[dacc_derive::doc_anchor(id = "baseline-ratchet")]
    #[dacc_derive::governed_by("adr-2026-060")]
    pub(super) fn rules(&mut self) -> Result<(), Fail> {
        let rules_path = self.tree.join(RULES_FILE);
        let records = self.tree.join(&self.config.doc).join("rule");
        if !rules_path.is_file() {
            // Записи правил — файлы `.rs` каталога, а не сам каталог: пустой
            // каталог правил не объявляет.
            let declared = std::fs::read_dir(&records).is_ok_and(|entries| {
                entries
                    .flatten()
                    .any(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
            });
            if declared {
                return Err(fail(format!(
                    "rules: {RULES_FILE} is missing — run cargo dacc emit rules"
                )));
            }
            println!("rules: no {RULES_FILE} and no rule records in the tree — step not run");
            self.skipped.push("rules");
            return Ok(());
        }
        let snapshot = crate::workspace::path(&self.tree, &self.config);
        if !snapshot.is_file() {
            println!("rules: no workspace snapshot in the tree — members unknown, step not run");
            self.skipped.push("rules");
            return Ok(());
        }
        let rules = read(&rules_path)?
            .ok_or_else(|| fail(format!("rules: {RULES_FILE} is not readable")))?;
        let rules = dacc_rules::parse_rules(&rules)
            .map_err(|error| fail(format!("rules: {RULES_FILE}: {error}")))?;
        let members = members(&read(&snapshot)?.unwrap_or_default())?;
        let entries = self.components()?;

        let mut errors = Vec::new();
        for member in &members {
            let dir = self.tree.join(&member.dir);
            let allow = allow(&dir, &member.name)?;
            for line in check(&dir, &member.root, &rules, &allow) {
                errors.push(format!("{}: {line}", member.name));
            }
            let ident = member.name.replace('-', "_");
            if entries.get(&ident) != Some(&Entry::Exempt) {
                if let Some(problem) = self.presence(member) {
                    errors.push(format!("{}: {problem}", member.name));
                }
            }
        }
        errors.sort();
        errors.dedup();
        if errors.is_empty() {
            self.passed += 1;
            return Ok(());
        }
        for error in &errors {
            println!("  {error}");
        }
        Err(fail(format!(
            "rules: {} violations in the tree — see the list above",
            errors.len()
        )))
    }

    /// Записи компонентов: идентификатор члена и вход правил. Запись, которую не
    /// разобрать, — отказ: молчаливое освобождение открыло бы обход.
    fn components(&self) -> Result<BTreeMap<String, Entry>, Fail> {
        let dir = self.tree.join(&self.config.doc).join("component");
        let mut names = Vec::new();
        match fs::read_dir(&dir) {
            Ok(listing) => {
                for item in listing {
                    let item =
                        item.map_err(|error| fail(format!("rules: {}: {error}", dir.display())))?;
                    names.push(item.path());
                }
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(fail(format!("rules: {}: {error}", dir.display()))),
        }
        names.sort();
        let mut out = BTreeMap::new();
        for path in names
            .iter()
            .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        {
            let shown = path.display();
            let text =
                read(path)?.ok_or_else(|| fail(format!("rules: {shown} is not readable")))?;
            let fields = record::record_fields(&text);
            let member = record::field_value(&fields, "member")
                .and_then(|value| value.rsplit("::").next())
                .ok_or_else(|| fail(format!("rules: {shown}: no `member` field")))?;
            let rules = record::field_value(&fields, "rules").unwrap_or_default();
            let entry = if rules.starts_with("RulesEntry::Macro") {
                Entry::Macro
            } else if rules.starts_with("RulesEntry::Exempt") {
                Entry::Exempt
            } else {
                return Err(fail(format!(
                    "rules: {shown}: `rules` is neither Macro nor Exempt"
                )));
            };
            out.insert(member.trim().to_owned(), entry);
        }
        Ok(out)
    }

    /// Проблема с вызовом макроса в корне члена; `None` — вызов стоит.
    fn presence(&self, member: &Member) -> Option<String> {
        if member.root == "-" {
            return Some("no root file — nothing to carry check_crate!()".to_owned());
        }
        let shown = format!("{}/{}", member.dir, member.root);
        let path = self.tree.join(&member.dir).join(&member.root);
        match fs::read_to_string(&path) {
            Ok(text) if calls_check_crate(&text) => None,
            Ok(_) => Some(format!(
                "{}: check_crate!() is missing — add dacc::check_crate!() to the crate root or exempt the component",
                member.root
            )),
            Err(error) => Some(format!("{shown}: check: {error}")),
        }
    }
}

/// Текст файла; `None` — файла нет, прочие ошибки — отказ.
fn read(path: &Path) -> Result<Option<String>, Fail> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(fail(format!("rules: {}: {error}", path.display()))),
    }
}

/// Члены из снимка рабочего пространства.
fn members(snapshot: &str) -> Result<Vec<Member>, Fail> {
    let mut out = Vec::new();
    for (index, line) in snapshot.lines().enumerate() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 3 || fields[..3].iter().any(|field| field.is_empty()) {
            return Err(fail(format!(
                "rules: workspace snapshot line {} is malformed",
                index + 1
            )));
        }
        out.push(Member {
            name: fields[0].to_owned(),
            dir: fields[1].to_owned(),
            root: fields[2].to_owned(),
        });
    }
    Ok(out)
}

/// Список исключений члена; нет файла — пустой список.
fn allow(dir: &Path, name: &str) -> Result<Vec<AllowEntry>, Fail> {
    let path = dir.join(ALLOW_FILE);
    match read(&path)? {
        None => Ok(Vec::new()),
        Some(text) => dacc_rules::parse_allow(&text)
            .map_err(|error| fail(format!("rules: {name}: {ALLOW_FILE}: {error}"))),
    }
}

/// Строки вердикта `dacc-rules` для одного члена; корень — из снимка. Члену без корня
/// (`-`) остаётся обход по умолчанию: `src/` и `tests/`, а об отсутствии корня
/// говорит проверка присутствия вызова макроса.
fn check(dir: &Path, root: &str, rules: &[Rule], allow: &[AllowEntry]) -> Vec<String> {
    let root = if root == "-" { "src/lib.rs" } else { root };
    dacc_rules::check_crate(dir, Path::new(root), rules, allow).errors
}

/// Есть ли в тексте вызов `check_crate!(` вне комментариев и литералов.
/// Лексика по тексту: вложенные блочные комментарии, строки, сырые строки и
/// символы обходятся; имя с приставкой (`my_check_crate!(`) — не вызов.
fn calls_check_crate(text: &str) -> bool {
    const CALL: &[char] = &[
        'c', 'h', 'e', 'c', 'k', '_', 'c', 'r', 'a', 't', 'e', '!', '(',
    ];
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 1;
            i += 2;
            while i < chars.len() && depth > 0 {
                match (chars[i], chars.get(i + 1)) {
                    ('/', Some('*')) => {
                        depth += 1;
                        i += 2;
                    }
                    ('*', Some('/')) => {
                        depth -= 1;
                        i += 2;
                    }
                    _ => i += 1,
                }
            }
        } else if c == '"' {
            i = skip_string(&chars, i + 1, 0);
        } else if c == 'r' && is_raw_start(&chars, i) {
            let mut at = i + 1;
            while chars.get(at) == Some(&'#') {
                at += 1;
            }
            i = skip_string(&chars, at + 1, at - i - 1);
        } else if c == '\'' {
            i = skip_char(&chars, i);
        } else if chars[i..].starts_with(CALL)
            && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_'))
        {
            return true;
        } else {
            i += 1;
        }
    }
    false
}

/// Начало сырой строки: `r"`, `r#"` … и не хвост другого имени.
fn is_raw_start(chars: &[char], at: usize) -> bool {
    if at > 0 && (chars[at - 1].is_alphanumeric() || chars[at - 1] == '_') {
        return false;
    }
    let mut next = at + 1;
    while chars.get(next) == Some(&'#') {
        next += 1;
    }
    chars.get(next) == Some(&'"')
}

/// Индекс за закрывающей кавычкой; `hashes` — число `#` сырой строки (0 — обычная
/// строка с экранированием).
fn skip_string(chars: &[char], mut i: usize, hashes: usize) -> usize {
    while i < chars.len() {
        match chars[i] {
            '\\' if hashes == 0 => i += 2,
            '"' if chars[i + 1..].iter().take(hashes).all(|&c| c == '#')
                && chars.len() - i > hashes =>
            {
                return i + 1 + hashes;
            }
            _ => i += 1,
        }
    }
    chars.len()
}

/// Символьный литерал (`'a'`, `'\n'`) пропускается, время жизни (`'a`) — нет.
fn skip_char(chars: &[char], at: usize) -> usize {
    match (chars.get(at + 1), chars.get(at + 2)) {
        (Some('\\'), _) => {
            let mut i = at + 2;
            while i < chars.len() && chars[i] != '\'' {
                i += 1;
            }
            i + 1
        }
        (Some(_), Some('\'')) => at + 3,
        _ => at + 1,
    }
}

#[cfg(test)]
mod tests {
    use super::calls_check_crate;

    #[test]
    fn the_call_is_found_only_in_code() {
        assert!(calls_check_crate("dacc::check_crate!();"));
        assert!(calls_check_crate("dacc_rules_macro::check_crate!();\n"));
        assert!(calls_check_crate("// x\ncheck_crate!()"));
        assert!(!calls_check_crate("// dacc::check_crate!();"));
        assert!(!calls_check_crate("/* a /* b */ check_crate!( */"));
        assert!(!calls_check_crate("let s = \"check_crate!(\";"));
        assert!(!calls_check_crate("let s = r#\"check_crate!(\"#;"));
        assert!(!calls_check_crate("let c = '\"'; // check_crate!("));
        assert!(!calls_check_crate("my_check_crate!();"));
        assert!(calls_check_crate("fn f<'a>(x: &'a str) { check_crate!() }"));
    }
}
