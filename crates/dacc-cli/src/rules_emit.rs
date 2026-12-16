//! Проекции правил о форме дерева (срез s-rules-entry, решение 60, работа
//! w-emit-rules): `cargo dacc emit rules [--check]` порождает `dacc.rules` в
//! корне рабочего пространства и `dacc.allow` в каждом его члене — раздел 4
//! технического проекта. Те же проекции сверяет шаг калитки `rules projections`.
//!
//! Входы: записи `rule!` реестра (их читает скан) и снимок рабочего
//! пространства `doc/workspace.tsv` (каталоги членов). Член для известного
//! долга — тот, чей каталог самый длинный префикс пути; путь вне всех членов —
//! отказ с этим путём. `dacc.allow` есть у каждого члена: без долга в нём одна
//! строка-заголовок, чтобы макрос отслеживал файл с самого начала.

use crate::code::{self, Code};
use crate::config::Config;
use crate::work::{refused, usage, Refusal};
use dacc_rules::{AllowEntry, MeasureBuf, Rule};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Имя проекции правил в корне рабочего пространства.
pub const RULES_FILE: &str = "dacc.rules";

/// Имя проекции долга в каталоге члена.
pub const ALLOW_FILE: &str = "dacc.allow";

/// Причина, по которой порождение не удалось: код и текст отказа.
pub type Problem = (Code, String);

/// Свежее порождение: пути от корня дерева и тексты файлов, по порядку путей.
pub struct Fresh {
    pub(crate) files: BTreeMap<String, String>,
    /// Каталоги членов, от корня дерева (`.` — сам корень).
    members: Vec<String>,
}

/// Каталоги членов из снимка рабочего пространства.
fn member_dirs(tree: &Path, config: &Config) -> Result<Vec<String>, Problem> {
    let shown = format!("{}/{}", config.doc, crate::workspace::FILE);
    let text = fs::read_to_string(crate::workspace::path(tree, config)).map_err(|error| {
        (
            code::WORKSPACE_NOT_READ,
            format!("{shown} is unreadable ({error}): run cargo dacc emit workspace"),
        )
    })?;
    let mut dirs = BTreeSet::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let dir = line.split('\t').nth(1).filter(|dir| !dir.is_empty());
        dirs.insert(dir.ok_or_else(|| {
            (
                code::WORKSPACE_NOT_READ,
                format!("{shown}: a line without a member directory"),
            )
        })?);
    }
    Ok(dirs.into_iter().map(str::to_owned).collect())
}

/// Член для пути: каталог с самым длинным префиксом; путь внутри члена.
fn member_of<'a>(members: &'a [String], path: &'a str) -> Option<(&'a str, &'a str)> {
    members
        .iter()
        .filter_map(|dir| {
            if dir == "." {
                return Some((dir.as_str(), path));
            }
            let rest = path.strip_prefix(dir.as_str())?.strip_prefix('/')?;
            Some((dir.as_str(), rest))
        })
        .max_by_key(|(dir, _)| if *dir == "." { 0 } else { dir.len() })
}

/// Что стоит в колонке погашения у закрепления правила `PatternInventory`: исполнителя долга у
/// него нет.
const PINNED: &str = "inventory";

/// Член и путь внутри него для пути записи правила; путь вне всех членов — отказ с правилом,
/// видом пути и самим путём.
fn placed<'a>(
    members: &'a [String],
    rule: &str,
    noun: &str,
    path: &'a str,
) -> Result<(&'a str, &'a str), Problem> {
    member_of(members, path).ok_or_else(|| {
        (
            code::RULE_PATH_NO_MEMBER,
            format!("{rule}: the {noun} {path} lies in no workspace member"),
        )
    })
}

/// Путь файла проекции члена от корня дерева.
fn allow_path(dir: &str) -> String {
    if dir == "." {
        ALLOW_FILE.to_owned()
    } else {
        format!("{dir}/{ALLOW_FILE}")
    }
}

/// Свежее порождение проекций для дерева `tree`.
pub fn render(tree: &Path, config: &Config) -> Result<Fresh, Problem> {
    let scanned = dacc_scan::rules::scan_rules(&tree.join(&config.doc))
        .map_err(|error| (code::RULES_NOT_READ, format!("rule records: {error}")))?;
    let members = member_dirs(tree, config)?;
    let mut rules = Vec::new();
    let mut allow: BTreeMap<&str, Vec<AllowEntry>> = members
        .iter()
        .map(|dir| (dir.as_str(), Vec::new()))
        .collect();
    for rule in &scanned {
        let measure = MeasureBuf::parse(&rule.measure_kind, &rule.measure_params)
            .map_err(|problem| (code::RULES_NOT_READ, format!("{}: {problem}", rule.id)))?;
        let mut built = Rule::new(rule.id.clone(), measure);
        built.members.clone_from(&rule.members);
        built.scope.clone_from(&rule.scope);
        built.tests.clone_from(&rule.tests);
        built
            .validate()
            .map_err(|problem| (code::RULES_NOT_READ, format!("{}: {problem}", rule.id)))?;
        rules.push(built);
        for known in &rule.known {
            let (dir, inside) = placed(&members, &rule.id, "known path", &known.path)?;
            allow.entry(dir).or_default().push(AllowEntry {
                rule: rule.id.clone(),
                path: inside.to_owned(),
                measure: known.measure,
                discharge: known.discharge.clone(),
            });
        }
        // Закрепление идёт в тот же `dacc.allow`, что и долг, но исполнителя у него нет: в колонке
        // стоит слово `inventory`, а что запись значит, говорит мера правила.
        for pin in &rule.inventory {
            let (dir, inside) = placed(&members, &rule.id, "inventory path", &pin.path)?;
            allow.entry(dir).or_default().push(AllowEntry {
                rule: rule.id.clone(),
                path: inside.to_owned(),
                measure: pin.count,
                discharge: PINNED.to_owned(),
            });
        }
    }
    let mut files = BTreeMap::new();
    files.insert(RULES_FILE.to_owned(), dacc_rules::render_rules(&rules));
    for (dir, mut entries) in allow {
        // Порядок не зависит от порядка записи в реестре.
        entries.sort_by(|a, b| (&a.rule, &a.path).cmp(&(&b.rule, &b.path)));
        files.insert(allow_path(dir), dacc_rules::render_allow(&entries));
    }
    Ok(Fresh { files, members })
}

/// Файлы `dacc.allow` в каталогах членов, которых порождение не ждёт. Обход
/// не заходит в `target` и скрытые каталоги и не идёт по символьным ссылкам.
fn unexpected(tree: &Path, fresh: &Fresh) -> Vec<String> {
    // Корень-член покрывает остальных: обходить их отдельно незачем.
    let roots: Vec<&str> = if fresh.members.iter().any(|dir| dir == ".") {
        vec!["."]
    } else {
        fresh.members.iter().map(String::as_str).collect()
    };
    let mut found = BTreeSet::new();
    for root in roots {
        let start = if root == "." {
            tree.to_path_buf()
        } else {
            tree.join(root)
        };
        walk(tree, &start, &mut found);
    }
    found
        .into_iter()
        .filter(|path| !fresh.files.contains_key(path))
        .collect()
}

fn walk(tree: &Path, dir: &Path, found: &mut BTreeSet<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if kind.is_dir() {
            if name != "target" && !name.starts_with('.') {
                walk(tree, &entry.path(), found);
            }
        } else if kind.is_file() && name == ALLOW_FILE {
            if let Ok(relative) = entry.path().strip_prefix(tree) {
                found.insert(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}

/// Пути проекций, которые расходятся со свежим порождением: чужой текст,
/// нет файла или лишний `dacc.allow` в члене.
pub fn stale(tree: &Path, fresh: &Fresh) -> Vec<String> {
    let mut out: Vec<String> = fresh
        .files
        .iter()
        .filter(|(path, text)| fs::read_to_string(tree.join(path)).ok().as_ref() != Some(text))
        .map(|(path, _)| path.clone())
        .collect();
    out.extend(unexpected(tree, fresh));
    out.sort();
    out
}

/// Сообщение об устаревших проекциях.
pub fn stale_message(paths: &[String]) -> String {
    format!("{} stale: run cargo dacc emit rules", paths.join(", "))
}

/// Записывает свежие проекции и убирает лишние; возвращает изменённые пути от
/// корня дерева. Лишний `dacc.allow` убирается, если его породил инструмент;
/// чужой — отказ, чтобы порождение не стирало написанное руками.
pub fn write(root: &Path, fresh: &Fresh) -> Result<Vec<String>, Refusal> {
    let mut changed = Vec::new();
    for path in unexpected(root, fresh) {
        let file = root.join(&path);
        let generated = fs::read_to_string(&file)
            .is_ok_and(|text| text.starts_with(dacc_rules::PROJECTION_HEADER));
        if !generated {
            return Err(refused(
                code::RULES_STALE,
                format!("{path} is not a generated projection: remove it by hand"),
            ));
        }
        fs::remove_file(&file).map_err(|error| {
            refused(code::FILE_NOT_READ, format!("{path} not removed: {error}"))
        })?;
        changed.push(path);
    }
    for (path, text) in &fresh.files {
        if fs::read_to_string(root.join(path)).ok().as_ref() == Some(text) {
            continue;
        }
        fs::write(root.join(path), text).map_err(|error| {
            refused(code::FILE_NOT_READ, format!("{path} not written: {error}"))
        })?;
        changed.push(path.clone());
    }
    Ok(changed)
}

/// `emit rules [--check]`. Журнал не сворачивается: проекции от него не зависят.
pub fn run(check: bool) -> Result<u8, Refusal> {
    let repo = crate::git::Repo::discover(Path::new("."))
        .map_err(|problem| usage(problem.code, problem.reason))?;
    let fresh = render(&repo.root, &repo.config).map_err(|(code, text)| refused(code, text))?;
    let paths = stale(&repo.root, &fresh);
    if check {
        if !paths.is_empty() {
            return Err(refused(code::RULES_STALE, stale_message(&paths)));
        }
        println!("rule projections are fresh");
        return Ok(0);
    }
    for path in write(&repo.root, &fresh)? {
        crate::outcome::changed(&path);
    }
    println!("{} rule projections written", fresh.files.len());
    Ok(0)
}
