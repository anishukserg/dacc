//! Проверка крейта и строгий двусторонний храповик (§5).

use crate::judge::Judge;
use crate::live;
use crate::measure::{MeasureBuf, MeasureOf};
use crate::project::{AllowEntry, Rule};
use crate::reach::Reach;
use crate::scan::{parse_file, Analysis};
use crate::shape;
use crate::walk::{relative_text, walk_crate};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Вердикт проверки крейта. Поля прибавляются (`scope_files`, `pattern_files`), поэтому вердикт
/// собирает только `check_crate` и `check_member`, а читают его по полям.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Verdict {
    /// Ошибки `<путь от крейта>: <правило>: <что> — <действие>`, отсортированные, без повторов.
    pub errors: Vec<String>,
    /// Сколько файлов `.rs` просканировано: каталог корня крейта, его `tests/`, `benches/` и
    /// `examples/` и файл `build.rs`.
    pub files: usize,
    /// Для каждого правила с областью или членами — сколько файлов крейта оно сканирует: файлы
    /// области, за вычетом тестовых при `production_only`; ноль у члена, в котором правило не
    /// действует. Правило с нулём во всех членах рабочего пространства ничего не проверяет: макрос
    /// видит один крейт и этого не знает, калитка суммирует по членам и отказывает. Правила без
    /// области и членов и негодные в счёт не входят.
    pub scope_files: BTreeMap<String, usize>,
    /// Для каждого правила с областью или тестовыми путями — сколько файлов крейта выбирает каждый
    /// элемент: ключ `scope:<шаблон>` (включающий — среди сканируемых файлов), `scope:!<шаблон>`
    /// (исключение — среди файлов крейта, которые выбирают включающие шаблоны области и которые оно
    /// убирает) или `tests:<шаблон>`.
    /// Ноль у члена, в котором правило не действует. Шаблон с нулём во всех членах — мёртвый:
    /// калитка суммирует по членам и отказывает, называя его (работа w-scope-glob-empty).
    pub pattern_files: BTreeMap<String, BTreeMap<String, usize>>,
}

impl Verdict {
    /// Ошибок нет.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }

    /// Текст вердикта: по ошибке на строке; макрос и калитка печатают его дословно.
    #[must_use]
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
    /// Тестовый ли файл по пути для каждого правила (индекс — как у списка правил): встроенная
    /// классификация и тестовые пути самого правила. У правила, которого нет в охвате, — `false`.
    test_paths: Vec<bool>,
}

/// Нарушение одного правила в одном файле.
struct Violation {
    path: String,
    measure: usize,
    what: String,
}

/// Проверка крейта: обход каталога корневого файла крейта и остальных целей cargo — `tests/`,
/// `benches/`, `examples/` и `build.rs` крейта (по имени, отсортированно), все правила, затем
/// храповик по списку `allow`. Fail-closed: нечитаемый или неразбираемый файл и крейт без файлов —
/// ошибки.
///
/// `root_file` — корневой файл крейта от `crate_dir` (`src/lib.rs`, `src/main.rs` или `lib.rs`
/// у члена, чей корень лежит в каталоге крейта). Обходится каталог этого файла: `src/` для
/// обычного крейта, весь каталог крейта для корня вне `src/`. Каталоги `tests/`, `benches/` и
/// `examples/` и файл `build.rs` крейта добавляются, если они есть и ещё не внутри обхода. Они
/// остаются производственными файлами: тестовым путём встроенная классификация считает только
/// `tests/`, `tests.rs` и `*_tests.rs`, а `benches/**` тестовым делает поле `tests` правила. Пути в
/// вердикте и в `allow` — от `crate_dir`.
///
/// Имени члена `check_crate` не знает: правило с `members` он отказывает, а прочие судит как
/// прежде. Крейт, чьё имя известно, проверяет [`check_member`].
#[must_use]
pub fn check_crate(
    crate_dir: &Path,
    root_file: &Path,
    rules: &[Rule],
    allow: &[AllowEntry],
) -> Verdict {
    check_member(None, crate_dir, root_file, rules, allow)
}

/// Меры с шаблоном разбираются один раз на правило. Негодная мера (правило собрано руками, а не
/// разбором проекции) — ошибка, а не молчаливый пропуск проверки. Возвращает судей и охваты по
/// индексу правила и идентификаторы правил, которые судить нельзя.
fn compile_rules<'a>(
    rules: &'a [Rule],
    member: Option<&str>,
    root_rel: &str,
    errors: &mut Vec<String>,
) -> (Vec<Option<Judge>>, Vec<Option<Reach>>, BTreeSet<&'a str>) {
    let mut judges: Vec<Option<Judge>> = Vec::with_capacity(rules.len());
    let mut reaches: Vec<Option<Reach>> = Vec::with_capacity(rules.len());
    let mut unusable = BTreeSet::new();
    for rule in rules {
        let judge = Judge::compile(&rule.measure, root_rel)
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
    (judges, reaches, unusable)
}

/// Запись `allow` на правило, которого нет среди `ids`, — ошибка.
fn unknown_rule_entries(allow: &[AllowEntry], ids: &BTreeSet<&str>, errors: &mut Vec<String>) {
    for entry in allow {
        if !ids.contains(entry.rule.as_str()) {
            errors.push(format!(
                "{}: {}: allow entry names an unknown rule — remove the entry",
                entry.path, entry.rule
            ));
        }
    }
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
    let (judges, reaches, unusable) = compile_rules(rules, member, &root_rel, &mut errors);
    let paths = walk_crate(crate_dir, root_file, &mut errors);
    if paths.is_empty() {
        errors.push(
            ".: check: no .rs files found under the crate root directory, tests/, benches/, examples/ or build.rs — run the check on a crate directory"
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
    let mut pattern_files = BTreeMap::new();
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
        // Живость каждого шаблона области и тестового пути правила (w-scope-glob-empty).
        if rule.scope_globs().is_some() || !rule.tests.is_empty() {
            let all: Vec<&str> = paths.iter().map(String::as_str).collect();
            let seen: Vec<&str> = sources
                .iter()
                .filter(|s| s.hits[index].is_some())
                .map(|s| s.rel.as_str())
                .collect();
            let globs = rule.scope_globs().unwrap_or_default();
            pattern_files.insert(
                rule.id.clone(),
                live::pattern_files(&globs, &rule.tests, &all, &seen, reach.applies()),
            );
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
    unknown_rule_entries(allow, &ids, &mut errors);
    errors.sort();
    errors.dedup();
    Verdict {
        errors,
        files: paths.len(),
        scope_files,
        pattern_files,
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
    // Классификация тестовых файлов — на правило: у каждого свои тестовые пути.
    let test_paths: Vec<bool> = reaches
        .iter()
        .map(|reach| reach.as_ref().is_some_and(|reach| reach.is_test_path(rel)))
        .collect();
    let hits = judges
        .iter()
        .zip(reaches)
        .zip(&test_paths)
        .map(|((judge, reach), &test)| {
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
        test_paths,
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
        // Число вхождений инвентаря сверяет не храповик долга, а закрепления (`inventory.rs`).
        MeasureOf::LintsInherited
        | MeasureOf::BannedEdges { .. }
        | MeasureOf::Acyclic { .. }
        | MeasureOf::BuildScripts { .. }
        | MeasureOf::PatternInventory { .. } => None,
        MeasureOf::ForbiddenPattern { .. }
        | MeasureOf::MarkerNear { .. }
        | MeasureOf::RequiredAttr { .. } => {
            let lines = s.hits.get(index)?.as_ref()?;
            if lines.is_empty() {
                return None;
            }
            Some((lines.len(), judge?.describe(lines)?))
        }
        // Меры формы: файл вне охвата правила не судится.
        MeasureOf::FileLines { .. }
        | MeasureOf::FileBytes { .. }
        | MeasureOf::NoModRs
        | MeasureOf::NoPartFiles
        | MeasureOf::NoNumberedParts
        | MeasureOf::TestLocality
        | MeasureOf::PubModCount { .. } => {
            s.hits.get(index)?.as_ref()?;
            let test_path = s.test_paths.get(index).copied().unwrap_or(false);
            shape::violation(measure, &s.rel, s.bytes, &s.analysis, test_path)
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
