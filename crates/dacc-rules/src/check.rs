//! Проверка крейта и строгий двусторонний храповик (§5).

use crate::judge::Judge;
use crate::measure::{MeasureBuf, MeasureOf};
use crate::project::{AllowEntry, Rule};
use crate::reach::Reach;
use crate::scan::{parse_file, test_path, Analysis};
use crate::shape;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Вердикт проверки крейта.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    /// Ошибки `<путь от крейта>: <правило>: <что> — <действие>`, отсортированные, без повторов.
    pub errors: Vec<String>,
    /// Сколько файлов `.rs` просканировано: каталог корня крейта и его `tests/`.
    pub files: usize,
    /// Для каждого правила с областью или членами — сколько файлов крейта оно сканирует: файлы
    /// области, за вычетом тестовых при `production_only`; ноль у члена, в котором правило не
    /// действует. Правило с нулём во всех членах рабочего пространства ничего не проверяет: макрос
    /// видит один крейт и этого не знает, калитка суммирует по членам и отказывает. Правила без
    /// области и членов и негодные в счёт не входят.
    pub scope_files: BTreeMap<String, usize>,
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
    /// Размер файла в байтах, как он лежит на диске.
    bytes: usize,
    analysis: Analysis,
    /// Строки нарушений по правилам (индекс — как у списка правил): вхождения запрещённого шаблона,
    /// вхождения шаблона без пометки, вхождения шаблона инвентаря (их сверяют с закреплениями) или
    /// единица у корня без требуемого атрибута; `None` — правило этот файл не смотрит (вне области,
    /// тестовый при `production_only`, не корень, правило не действует в этом члене). У меры формы
    /// строк нет: для неё `Some(пусто)` значит «файл под правилом».
    hits: Vec<Option<Vec<usize>>>,
}

/// Нарушение одного правила в одном файле.
struct Violation {
    path: String,
    measure: usize,
    what: String,
}

/// Проверка крейта: обход каталога корневого файла крейта и `tests/` крейта (по имени,
/// отсортированно), все правила, затем храповик по списку `allow`. Fail-closed: нечитаемый или
/// неразбираемый файл и крейт без файлов — ошибки.
///
/// `root_file` — корневой файл крейта от `crate_dir` (`src/lib.rs`, `src/main.rs` или `lib.rs`
/// у члена, чей корень лежит в каталоге крейта). Обходится каталог этого файла: `src/` для
/// обычного крейта, весь каталог крейта для корня вне `src/`. Каталог `tests/` крейта
/// добавляется, если он есть и ещё не внутри обхода. Пути в вердикте и в `allow` — от
/// `crate_dir`.
///
/// Имени члена `check_crate` не знает: правило с `members` он отказывает, а прочие судит как
/// прежде. Крейт, чьё имя известно, проверяет [`check_member`].
pub fn check_crate(
    crate_dir: &Path,
    root_file: &Path,
    rules: &[Rule],
    allow: &[AllowEntry],
) -> Verdict {
    check_member(None, crate_dir, root_file, rules, allow)
}

/// То же, что [`check_crate`], для члена с именем `member` (имя пакета из снимка рабочего
/// пространства). Правило с `members` действует, только если среди них есть `member`; в остальных
/// членах оно не смотрит ни одного файла, и записи `allow` на его файлы там — записи на файлы,
/// которых правило не сканирует. `None` — имя неизвестно: правило с `members` тогда отказывает, а
/// не молчит.
pub fn check_member(
    member: Option<&str>,
    crate_dir: &Path,
    root_file: &Path,
    rules: &[Rule],
    allow: &[AllowEntry],
) -> Verdict {
    let mut errors = Vec::new();
    let mut ids = BTreeSet::new();
    for rule in rules {
        if !ids.insert(rule.id.as_str()) {
            errors.push(format!(".: {}: duplicate rule — keep one", rule.id));
        }
    }
    // Корневой файл от каталога крейта: его судит `RequiredAttr`. Не разбираемый путь — ошибка
    // обхода ниже, а здесь корень остаётся как есть.
    let root_rel = relative_text(root_file).unwrap_or_else(|| root_file.display().to_string());
    // Меры с шаблоном разбираются один раз на правило. Негодная мера (правило собрано руками, а не
    // разбором проекции) — ошибка, а не молчаливый пропуск проверки.
    let mut judges: Vec<Option<Judge>> = Vec::with_capacity(rules.len());
    let mut reaches: Vec<Option<Reach>> = Vec::with_capacity(rules.len());
    let mut unusable = BTreeSet::new();
    for rule in rules {
        let judge = Judge::compile(&rule.measure, &root_rel)
            .map_err(|error| format!("invalid measure ({error}) — fix the measure of the rule"));
        match (judge, Reach::compile(rule, member)) {
            (Ok(judge), Ok(reach)) => {
                judges.push(judge);
                reaches.push(Some(reach));
            }
            (judge, reach) => {
                for error in [judge.err(), reach.err()].into_iter().flatten() {
                    errors.push(format!(".: {}: {error}", rule.id));
                }
                unusable.insert(rule.id.as_str());
                judges.push(None);
                reaches.push(None);
            }
        }
    }
    let paths = walk_crate(crate_dir, root_file, &mut errors);
    if paths.is_empty() {
        errors.push(
            ".: check: no .rs files found under the crate root directory or tests/ — run the check on a crate directory"
                .to_owned(),
        );
    }
    let mut sources = Vec::new();
    let mut broken = BTreeSet::new();
    for rel in &paths {
        match read_source(crate_dir, rel, &judges, &reaches) {
            Ok(source) => sources.push(source),
            Err(error) => {
                errors.push(format!("{rel}: check: {error}"));
                broken.insert(rel.as_str());
            }
        }
    }
    let scanned: BTreeSet<&str> = paths.iter().map(String::as_str).collect();
    let mut scope_files = BTreeMap::new();
    for (index, rule) in rules.iter().enumerate() {
        // Граф рабочего пространства судит скан реестра по снимку, а не крейт, который видит
        // только себя; записи долга такого правила называют манифесты членов, а не файлы крейта.
        if unusable.contains(rule.id.as_str()) || rule.measure.is_graph() {
            continue;
        }
        let judge = judges[index].as_ref();
        let Some(reach) = reaches[index].as_ref() else {
            continue;
        };
        // Корень, который правило обязано судить, но которого нет среди файлов, — ошибка: проверять
        // нечем, и это не «атрибут есть». Правило, не действующее в этом члене, корень не судит.
        if let Some(root) = judge
            .filter(|_| reach.applies())
            .and_then(Judge::required_root)
        {
            if !scanned.contains(root) {
                errors.push(format!(
                    "{root}: {}: the crate root file is not among the scanned sources — pass the root file of the crate",
                    rule.id
                ));
            }
        }
        let found = violations(index, rule, judge, &sources);
        let entries: Vec<&AllowEntry> = allow.iter().filter(|e| e.rule == rule.id).collect();
        // Правило с областью сканирует не все файлы: запись на остальные — запись на файл,
        // которого правило не сканирует.
        let in_scope: BTreeSet<&str>;
        let applicable = if judge.is_some() || reach.restricted() {
            in_scope = sources
                .iter()
                .filter(|s| s.hits[index].is_some())
                .map(|s| s.rel.as_str())
                .collect();
            // В счёт входят правила с областью или членами; корень — не область.
            if rule.scope_globs().is_some() || reach.restricted() {
                scope_files.insert(rule.id.clone(), in_scope.len());
            }
            &in_scope
        } else {
            &scanned
        };
        if let Some(Judge::Inventory(inventory)) = judge {
            // Записи правила — закрепления, а не долг: их сверяет инвентарь, не храповик долга.
            let seen: Vec<(&str, &[usize])> = sources
                .iter()
                .filter_map(|s| Some((s.rel.as_str(), s.hits[index].as_deref()?)))
                .collect();
            inventory.judge(&rule.id, &seen, &entries, &broken, &mut errors);
        } else {
            ratchet(&rule.id, &found, &entries, applicable, &broken, &mut errors);
        }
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
        scope_files,
    }
}

/// Пути `.rs` под каталогом корневого файла и под `tests/` от каталога крейта, отсортированные.
fn walk_crate(crate_dir: &Path, root_file: &Path, errors: &mut Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    // Корневой файл, не лежащий под каталогом крейта, — не крейт: обход вышел бы наружу.
    let root_dir = match root_file.parent() {
        Some(dir) if root_file.is_relative() && !has_parent_step(dir) => dir,
        _ => {
            errors.push(format!(
                "{}: check: crate root file must be a path below the crate directory — pass `src/lib.rs`",
                root_file.display()
            ));
            return out;
        }
    };
    let Some(root_rel) = relative_text(root_dir) else {
        errors.push(format!(
            "{}: check: non-UTF-8 crate root path — rename the directory",
            root_file.display()
        ));
        return out;
    };
    // Корень в каталоге крейта (`lib.rs`): обход охватывает и `tests/`. Иначе `tests/` крейта
    // добавляется, если он ещё не внутри обхода.
    walk(
        &crate_dir.join(root_dir),
        &root_rel,
        true,
        0,
        &mut out,
        errors,
    );
    let inside = root_rel.is_empty() || root_rel == "tests" || root_rel.starts_with("tests/");
    if !inside {
        walk(&crate_dir.join("tests"), "tests", true, 0, &mut out, errors);
    }
    out.sort();
    out.dedup();
    out
}

/// В пути есть `..` или корень: он вышел бы из каталога крейта.
fn has_parent_step(path: &Path) -> bool {
    path.components().any(|c| {
        !matches!(
            c,
            std::path::Component::Normal(_) | std::path::Component::CurDir
        )
    })
}

/// Путь с `/` без `.`-компонентов; пустая строка для `""` и `"."`.
fn relative_text(path: &Path) -> Option<String> {
    let mut parts = Vec::new();
    for c in path.components() {
        if let std::path::Component::Normal(name) = c {
            parts.push(name.to_str()?);
        }
    }
    Some(parts.join("/"))
}

fn walk(
    dir: &Path,
    rel: &str,
    top: bool,
    depth: usize,
    out: &mut Vec<String>,
    errors: &mut Vec<String>,
) {
    let shown = if rel.is_empty() { "." } else { rel };
    if depth > 64 {
        errors.push(format!(
            "{shown}: check: directory nesting is too deep — remove the symlink loop"
        ));
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if top && e.kind() == ErrorKind::NotFound => return,
        Err(e) => {
            errors.push(format!(
                "{shown}: check: cannot read directory ({:?}) — fix permissions",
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
                "{shown}: check: non-UTF-8 file name — rename the file"
            ));
            continue;
        };
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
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
            // `target/` и вложенные пакеты — не исходники этого крейта (корень в каталоге крейта).
            if name == "target" || path.join("Cargo.toml").is_file() {
                continue;
            }
            walk(&path, &child, false, depth + 1, out, errors);
        } else if name.ends_with(".rs") {
            out.push(child);
        }
    }
}

fn read_source(
    crate_dir: &Path,
    rel: &str,
    judges: &[Option<Judge>],
    reaches: &[Option<Reach>],
) -> Result<Source, String> {
    let text = fs::read_to_string(crate_dir.join(rel)).map_err(|e| {
        format!(
            "cannot read file ({:?}) — fix permissions or encoding",
            e.kind()
        )
    })?;
    // Разбор безусловный: файл, который не разбирается, — ошибка при любом наборе правил.
    let parsed =
        parse_file(&text).map_err(|e| format!("cannot parse file ({e}) — fix the syntax"))?;
    let test = test_path(rel);
    let hits = judges
        .iter()
        .zip(reaches)
        .map(|(judge, reach)| {
            let reach = reach.as_ref().filter(|reach| reach.applies())?;
            match judge {
                Some(judge) => judge.hits(rel, test, &parsed),
                // Мера формы: файл под правилом, если он в области охвата.
                None => reach.sees(rel, test, &parsed).then(Vec::new),
            }
        })
        .collect();
    Ok(Source {
        rel: rel.to_owned(),
        bytes: text.len(),
        analysis: parsed.analysis,
        hits,
    })
}

/// Нарушения правила `index` по всем файлам, в порядке путей.
fn violations(
    index: usize,
    rule: &Rule,
    judge: Option<&Judge>,
    sources: &[Source],
) -> Vec<Violation> {
    let mut out = Vec::new();
    for s in sources {
        if let Some((measure, what)) = violation_of(&rule.measure, index, judge, s) {
            out.push(Violation {
                path: s.rel.clone(),
                measure,
                what,
            });
        }
    }
    out
}

/// Мера нарушения и его описание, если файл нарушает правило номер `index`.
fn violation_of(
    measure: &MeasureBuf,
    index: usize,
    judge: Option<&Judge>,
    s: &Source,
) -> Option<(usize, String)> {
    match *measure {
        // Меру графа судит скан реестра (`MeasureOf::is_graph`); `check_crate` её пропускает.
        MeasureOf::LintsInherited
        | MeasureOf::BannedEdges { .. }
        | MeasureOf::Acyclic { .. }
        | MeasureOf::BuildScripts { .. } => None,
        MeasureOf::ForbiddenPattern { .. }
        | MeasureOf::MarkerNear { .. }
        | MeasureOf::RequiredAttr { .. } => {
            let lines = s.hits.get(index)?.as_ref()?;
            if lines.is_empty() {
                return None;
            }
            Some((lines.len(), judge?.describe(lines)?))
        }
        // Число вхождений инвентаря сверяет не храповик долга, а закрепления (`inventory.rs`).
        MeasureOf::PatternInventory { .. } => None,
        // Меры формы: файл вне охвата правила не судится.
        _ => {
            s.hits.get(index)?.as_ref()?;
            shape::violation(measure, &s.rel, s.bytes, &s.analysis)
        }
    }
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
                "{path}: {rule}: allow entry names a file that is not among the scanned sources — remove the entry"
            ));
        }
    }
}
