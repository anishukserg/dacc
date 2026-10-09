//! Проверка крейта и строгий двусторонний храповик (§5).

use crate::measure::Measure;
use crate::project::{AllowEntry, Rule};
use crate::scan::{analyze, test_path, Analysis};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Вердикт проверки крейта.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    /// Ошибки `<путь от крейта>: <правило>: <что> — <действие>`, отсортированные, без повторов.
    pub errors: Vec<String>,
    /// Сколько файлов `.rs` просканировано в `src/` и `tests/`.
    pub files: usize,
}

impl Verdict {
    /// Ошибок нет.
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }

    /// Текст вердикта: по ошибке на строке; макрос и калитка печатают его дословно.
    pub fn render(&self) -> String {
        self.errors.join("\n")
    }
}

/// Файл крейта: путь от крейта и результат разбора (если он нужен и удался).
struct Source {
    rel: String,
    analysis: Analysis,
}

/// Нарушение одного правила в одном файле.
struct Violation {
    path: String,
    measure: usize,
    what: String,
}

/// Проверка крейта: обход `src/` и `tests/` (по имени, отсортированно), все правила, затем
/// храповик по списку `allow`. Fail-closed: нечитаемый или неразбираемый файл и крейт без
/// файлов — ошибки.
pub fn check_crate(crate_dir: &Path, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
    let mut errors = Vec::new();
    let mut ids = BTreeSet::new();
    for rule in rules {
        if !ids.insert(rule.id.as_str()) {
            errors.push(format!(".: {}: duplicate rule — keep one", rule.id));
        }
    }
    let paths = walk_crate(crate_dir, &mut errors);
    if paths.is_empty() {
        errors.push(
            ".: check: no .rs files found in src/ or tests/ — run the check on a crate directory"
                .to_owned(),
        );
    }
    let mut sources = Vec::new();
    let mut broken = BTreeSet::new();
    for rel in &paths {
        match read_source(crate_dir, rel) {
            Ok(source) => sources.push(source),
            Err(error) => {
                errors.push(format!("{rel}: check: {error}"));
                broken.insert(rel.as_str());
            }
        }
    }
    let scanned: BTreeSet<&str> = paths.iter().map(String::as_str).collect();
    for rule in rules {
        let found = violations(&rule.measure, &sources);
        let entries: Vec<&AllowEntry> = allow.iter().filter(|e| e.rule == rule.id).collect();
        ratchet(&rule.id, &found, &entries, &scanned, &broken, &mut errors);
    }
    for entry in allow {
        if !ids.contains(entry.rule.as_str()) {
            errors.push(format!(
                "{}: {}: allow entry names an unknown rule — remove the entry",
                entry.path, entry.rule
            ));
        }
    }
    errors.sort();
    errors.dedup();
    Verdict {
        errors,
        files: paths.len(),
    }
}

/// Пути `.rs` под `src/` и `tests/` от каталога крейта, отсортированные.
fn walk_crate(crate_dir: &Path, errors: &mut Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for top in ["src", "tests"] {
        walk(&crate_dir.join(top), top, true, 0, &mut out, errors);
    }
    out.sort();
    out
}

fn walk(
    dir: &Path,
    rel: &str,
    top: bool,
    depth: usize,
    out: &mut Vec<String>,
    errors: &mut Vec<String>,
) {
    if depth > 64 {
        errors.push(format!(
            "{rel}: check: directory nesting is too deep — remove the symlink loop"
        ));
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if top && e.kind() == ErrorKind::NotFound => return,
        Err(e) => {
            errors.push(format!(
                "{rel}: check: cannot read directory ({:?}) — fix permissions",
                e.kind()
            ));
            return;
        }
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let Ok(name) = entry.file_name().into_string() else {
            errors.push(format!(
                "{rel}: check: non-UTF-8 file name — rename the file"
            ));
            continue;
        };
        let child = format!("{rel}/{name}");
        let path = entry.path();
        // Символьная ссылка на файл читается как файл; на каталог — отказ (возможна петля).
        let Ok(meta) = fs::metadata(&path) else {
            errors.push(format!(
                "{child}: check: cannot read metadata — fix the link or permissions"
            ));
            continue;
        };
        let linked = entry.file_type().is_ok_and(|t| t.is_symlink());
        if meta.is_dir() && linked {
            errors.push(format!(
                "{child}: check: symlinked directory — replace it with a real directory"
            ));
        } else if meta.is_dir() {
            walk(&path, &child, false, depth + 1, out, errors);
        } else if name.ends_with(".rs") {
            out.push(child);
        }
    }
}

fn read_source(crate_dir: &Path, rel: &str) -> Result<Source, String> {
    let text = fs::read_to_string(crate_dir.join(rel)).map_err(|e| {
        format!(
            "cannot read file ({:?}) — fix permissions or encoding",
            e.kind()
        )
    })?;
    // Разбор безусловный: файл, который не разбирается, — ошибка при любом наборе правил.
    let analysis =
        analyze(&text).map_err(|e| format!("cannot parse file ({e}) — fix the syntax"))?;
    Ok(Source {
        rel: rel.to_owned(),
        analysis,
    })
}

/// Нарушения меры по всем файлам, в порядке путей.
fn violations(measure: &Measure, sources: &[Source]) -> Vec<Violation> {
    let mut out = Vec::new();
    for s in sources {
        if let Some((measure, what)) = violation_of(measure, s) {
            out.push(Violation {
                path: s.rel.clone(),
                measure,
                what,
            });
        }
    }
    out
}

/// Мера нарушения и его описание, если файл нарушает правило.
fn violation_of(measure: &Measure, s: &Source) -> Option<(usize, String)> {
    let name = s.rel.rsplit('/').next().unwrap_or("");
    let a = &s.analysis;
    let test = test_path(&s.rel) || a.whole_file_test;
    match *measure {
        Measure::FileLines { limit, test_limit } => {
            let (n, max, kind) = if test {
                (a.total, test_limit, "lines in a test file, test limit")
            } else {
                (a.production, limit, "production lines, limit")
            };
            (n > max).then(|| (n, format!("{n} {kind} {max}")))
        }
        Measure::NoModRs => (name == "mod.rs").then(|| (1, "mod.rs file".to_owned())),
        Measure::NoPartFiles => {
            is_part_file(name).then(|| (1, "part file `part_<letter>.rs`".to_owned()))
        }
        Measure::TestLocality => {
            let n = a.inline_test_mods;
            (!test && n > 0).then(|| (n, format!("{n} inline test module(s) in a production file")))
        }
        Measure::PubModCount { max } => {
            let root = s.rel == "src/lib.rs" || s.rel == "src/main.rs";
            let n = a.pub_mods;
            (root && n > max).then(|| (n, format!("{n} `pub mod` declarations, max {max}")))
        }
    }
}

/// `part_<буква>.rs`: ровно одна буква между `part_` и `.rs`.
fn is_part_file(name: &str) -> bool {
    let Some(letter) = name
        .strip_prefix("part_")
        .and_then(|n| n.strip_suffix(".rs"))
    else {
        return false;
    };
    let mut chars = letter.chars();
    chars.next().is_some_and(char::is_alphabetic) && chars.next().is_none()
}

/// Строгий двусторонний храповик одного правила (таблица §5).
fn ratchet(
    rule: &str,
    found: &[Violation],
    entries: &[&AllowEntry],
    scanned: &BTreeSet<&str>,
    broken: &BTreeSet<&str>,
    errors: &mut Vec<String>,
) {
    let mut by_path: BTreeMap<&str, &AllowEntry> = BTreeMap::new();
    for entry in entries {
        if by_path.insert(entry.path.as_str(), entry).is_some() {
            errors.push(format!(
                "{}: {rule}: duplicate allow entry — keep one",
                entry.path
            ));
        }
    }
    let mut hit = BTreeSet::new();
    for v in found {
        let path = &v.path;
        let Some(entry) = by_path.get(path.as_str()) else {
            errors.push(format!(
                "{path}: {rule}: {} — fix the violation or record known debt",
                v.what
            ));
            continue;
        };
        hit.insert(path.as_str());
        let recorded = entry.measure;
        if v.measure > recorded {
            errors.push(format!(
                "{path}: {rule}: {} — measure {} is above the recorded {recorded}; fix the violation",
                v.what, v.measure
            ));
        } else if v.measure < recorded {
            errors.push(format!(
                "{path}: {rule}: measure {} is below the recorded {recorded} — lower the allow entry to {}",
                v.measure, v.measure
            ));
        }
    }
    for (path, entry) in by_path {
        if hit.contains(path) || broken.contains(path) {
            continue;
        }
        if scanned.contains(path) {
            errors.push(format!(
                "{path}: {rule}: file is within the rule but the allow entry ({}) remains — remove the entry",
                entry.measure
            ));
        } else {
            errors.push(format!(
                "{path}: {rule}: allow entry names a file that is not under src/ or tests/ — remove the entry"
            ));
        }
    }
}
