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
//!
//! Судейство вынесено из шага в функции, которые зовёт и `cargo dacc rules`
//! (работа w-rules-command): [`ruling`] — сам суд (ёмкость долга, проекция,
//! снимок, маркер пакета, вердикт по членам), [`judge_tree`] — он же после
//! проверки свежести снимка и проекций, как идут шаги `workspace`, `rules projections` и
//! `rules` калитки. Текст и код
//! отказа при нарушениях строит [`Judgement::refusal`], один на оба входа:
//! шаг калитки и команда не расходятся.

use super::call_scan::calls_check_crate;
use super::debt_capacity::within_capacity;
use super::freshness::{projections_fresh, workspace_fresh};
use super::{fail, Fail, Gate};
use crate::code;
use crate::config::Config;
use crate::record::{self, Entry};
use crate::rules_emit::{ALLOW_FILE, RULES_FILE};
use dacc_rules::{AllowEntry, Rule, Verdict};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

mod scope;
use scope::{empty_patterns, empty_scopes, EmptyScope};

/// Файл, который `cargo package` пишет в пакет: по нему `check_crate!()` узнаёт
/// упакованный крейт и ничего не проверяет.
const PACKAGED_MARKER: &str = "Cargo.toml.orig";

/// Строка снимка: нужны имя, каталог и корневой файл цели.
struct Member {
    name: String,
    dir: String,
    root: String,
}

impl Gate {
    /// Шаг 6: правила проекции проходят все члены, а у не освобождённых членов
    /// в корне стоит вызов `check_crate!(`. Все нарушения — одним перечнем.
    /// Известный долг члена сверяется строгим храповиком `dacc-rules` (решение 40):
    /// рост меры, молчаливое уменьшение, погашенная запись остаются ошибками.
    #[dacc_derive::doc_anchor(id = "baseline-ratchet")]
    #[dacc_derive::governed_by("adr-2026-060")]
    pub(super) fn rules(&mut self) -> Result<(), Fail> {
        let judgement = match ruling(&self.tree, &self.config)? {
            Ruling::NotRun(line) => {
                println!("{line}");
                self.skipped.push("rules");
                return Ok(());
            }
            Ruling::Judged(judgement) => judgement,
        };
        let errors = judgement.errors();
        if errors.is_empty() {
            self.passed += 1;
            return Ok(());
        }
        for error in &errors {
            println!("  {error}");
        }
        Err(judgement.refusal())
    }
}

/// Что судейство правил сказало о дереве.
pub(crate) enum Ruling {
    /// У шага нет предмета: строка называет, чего в дереве нет.
    NotRun(String),
    /// Вердикт по членам и рабочему пространству; нарушений в нём может не быть.
    Judged(Judgement),
}

/// Судейство правил дерева — тело шага калитки `rules`: ёмкость долга, проекция `dacc.rules`,
/// снимок рабочего пространства, маркер пакета в члене и вердикт `dacc-rules` по каждому члену.
/// Не собирает дерево и не печатает.
pub(crate) fn ruling(tree: &Path, config: &Config) -> Result<Ruling, Fail> {
    within_capacity(tree, config)?;
    let rules_path = tree.join(RULES_FILE);
    let records = tree.join(&config.doc).join("rule");
    if !rules_path.is_file() {
        // Записи правил — файлы `.rs` каталога, а не сам каталог: пустой
        // каталог правил не объявляет.
        let declared = fs::read_dir(&records).is_ok_and(|entries| {
            entries
                .flatten()
                .any(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
        });
        if declared {
            return Err(fail(format!(
                "rules: {RULES_FILE} is missing — run cargo dacc emit rules"
            )));
        }
        return Ok(Ruling::NotRun(format!(
            "rules: no {RULES_FILE} and no rule records in the tree — step not run"
        )));
    }
    let snapshot = crate::workspace::path(tree, config);
    if !snapshot.is_file() {
        return Ok(Ruling::NotRun(
            "rules: no workspace snapshot in the tree — members unknown, step not run".to_owned(),
        ));
    }
    let rules =
        read(&rules_path)?.ok_or_else(|| fail(format!("rules: {RULES_FILE} is not readable")))?;
    let rules = dacc_rules::parse_rules(&rules)
        .map_err(|error| fail(format!("rules: {RULES_FILE}: {error}")))?;
    let members = members(&read(&snapshot)?.unwrap_or_default())?;
    let entries = components(tree, config)?;
    if let Some(marker) = packaged_marker(tree, &members) {
        return Err(Fail {
            step: format!(
                "rules: {marker} is in the source tree — it marks a packaged crate and switches check_crate!() off"
            ),
            refusal: code::PACKAGED_MARKER_IN_TREE,
            exit_code: 1,
        });
    }
    Ok(Ruling::Judged(judge(tree, &rules, &members, &entries)?))
}

/// Шаги калитки `workspace`, `rules projections` и `rules` подряд, как они идут в калитке:
/// свежесть снимка рабочего пространства, свежесть проекций и судейство. Устаревший снимок или проекция — отказ тем же
/// кодом и текстом, что у калитки: по устаревшему членов и правил не судят. Шаг без предмета не
/// останавливает следующие, как в калитке. Вход `cargo dacc rules`.
pub(crate) fn judge_tree(tree: &Path, config: &Config) -> Result<Ruling, Fail> {
    workspace_fresh(tree, config)?;
    projections_fresh(tree, config)?;
    ruling(tree, config)
}

/// Первый маркер пакета в каталоге члена: `Cargo.toml.orig` выключает
/// `check_crate!()` в сборке (ADR-2026-067), а в дереве исходников его быть не
/// должно. Путь — от корня дерева.
fn packaged_marker(tree: &Path, members: &[Member]) -> Option<String> {
    members
        .iter()
        .map(|member| format!("{}/{PACKAGED_MARKER}", member.dir))
        .find(|path| tree.join(path).exists())
}

/// Записи компонентов: идентификатор члена и вход правил. Запись, которую не
/// разобрать, — отказ: молчаливое освобождение открыло бы обход.
fn components(tree: &Path, config: &Config) -> Result<BTreeMap<String, Entry>, Fail> {
    let dir = tree.join(&config.doc).join("component");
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
        let text = read(path)?.ok_or_else(|| fail(format!("rules: {shown} is not readable")))?;
        let fields = record::record_fields(&text);
        let member = record::field_value(&fields, "member")
            .and_then(|value| value.rsplit("::").next())
            .ok_or_else(|| fail(format!("rules: {shown}: no `member` field")))?;
        let rules = record::field_value(&fields, "rules").unwrap_or_default();
        let entry = bare_entry_of(rules).ok_or_else(|| {
            fail(format!(
                "rules: {shown}: `rules` is neither Macro nor Exempt"
            ))
        })?;
        out.insert(member.trim().to_owned(), entry);
    }
    Ok(out)
}

/// Вход правил из поля `rules`: калитка принимает только запись, сырое значение которой начинается
/// с `RulesEntry::Macro` или `RulesEntry::Exempt` (голая форма, без пути и пробелов внутри имени), и
/// только если её читает общий разбор [`record::entry_form`]; запись с путём
/// (`dacc::RulesEntry::…`) отвергает: освобождение не читается вскользь.
pub(crate) fn bare_entry_of(rules: &str) -> Option<Entry> {
    let bare = ["RulesEntry::Macro", "RulesEntry::Exempt"]
        .iter()
        .any(|prefix| rules.starts_with(prefix));
    record::entry_form(rules).filter(|_| bare)
}

/// Проблема с вызовом макроса в корне члена; `None` — вызов стоит.
fn presence(tree: &Path, member: &Member) -> Option<String> {
    if member.root == "-" {
        return Some("no root file — nothing to carry check_crate!()".to_owned());
    }
    let shown = format!("{}/{}", member.dir, member.root);
    let path = tree.join(&member.dir).join(&member.root);
    match fs::read_to_string(&path) {
        Ok(text) if calls_check_crate(&text) => None,
        Ok(_) => Some(format!(
            "{}: check_crate!() is missing — add dacc::check_crate!() to the crate root, or exempt the component: set rules: RulesEntry::Exempt {{ reason: … }} in its component! record",
            member.root
        )),
        Err(error) => Some(format!("{shown}: check: {error}")),
    }
}

/// Вердикт калитки по дереву: нарушения по членам и правила, чья область не выбирает ни одного
/// файла ни в одном члене — нарушение рабочего пространства, а не члена.
pub(crate) struct Judgement {
    /// Члены в порядке снимка и отсортированные строки их нарушений.
    pub(crate) members: Vec<MemberLines>,
    /// Правила с пустой областью.
    empty: Vec<EmptyScope>,
    /// Сколько правил проекции — с мерой графа: их здесь не судят, судит скан реестра при сборке.
    pub(crate) graph: usize,
}

/// Имя в перечне для нарушений, которые принадлежат не члену, а рабочему пространству.
const WORKSPACE: &str = "workspace";

impl Judgement {
    /// Перечень нарушений: члены, затем рабочее пространство, если у него есть своё.
    pub(crate) fn listing(&self) -> Vec<MemberLines> {
        let mut out = self.members.clone();
        if !self.empty.is_empty() {
            let lines = self.empty.iter().map(EmptyScope::line).collect();
            out.push((WORKSPACE.to_owned(), lines));
        }
        out
    }

    /// Все нарушения одним перечнем `<член>: <строка>`: отсортированы, без повторов. Его печатает
    /// шаг калитки, а число строк — число нарушений в тексте отказа.
    pub(crate) fn errors(&self) -> Vec<String> {
        let mut errors = Vec::new();
        for (name, lines) in self.listing() {
            errors.extend(lines.into_iter().map(|line| format!("{name}: {line}")));
        }
        errors.sort();
        errors.dedup();
        errors
    }

    /// Отказ при нарушениях: калитка и `cargo dacc rules` строят его здесь. Правило без единого
    /// сканируемого файла ничего не проверяет: пустая проверка не бывает зелёной, и отказ несёт
    /// собственный код даже рядом с другими нарушениями.
    pub(crate) fn refusal(&self) -> Fail {
        let count = self.errors().len();
        match self.empty.as_slice() {
            [] => fail(format!(
                "rules: {count} violations in the tree — see the list above"
            )),
            [only] if count == 1 => Fail {
                step: only.reason(),
                refusal: code::RULE_SCOPE_EMPTY,
                exit_code: 1,
            },
            _ => Fail {
                step: format!(
                    "rules: {count} violations in the tree, among them a rule scope, pattern or test path that matches no file — see the list above"
                ),
                refusal: code::RULE_SCOPE_EMPTY,
                exit_code: 1,
            },
        }
    }
}

/// Строки нарушений по членам: вердикт `dacc-rules` и присутствие вызова
/// `check_crate!(` у члена, не освобождённого записью компонента; затем правила с областью,
/// пустой во всех членах сразу. Общая часть шага калитки и `cargo dacc status`: одно дерево —
/// один вердикт.
fn judge(
    tree: &Path,
    rules: &[Rule],
    members: &[Member],
    entries: &BTreeMap<String, Entry>,
) -> Result<Judgement, Fail> {
    let mut out = Vec::new();
    let mut scanned: BTreeMap<String, usize> = BTreeMap::new();
    let mut patterns: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for member in members {
        let dir = tree.join(&member.dir);
        let allow = allow(&dir, &member.name)?;
        let verdict = check(member, &dir, rules, &allow);
        for (rule, files) in verdict.scope_files {
            *scanned.entry(rule).or_default() += files;
        }
        for (rule, counts) in verdict.pattern_files {
            let sum = patterns.entry(rule).or_default();
            for (pattern, files) in counts {
                *sum.entry(pattern).or_default() += files;
            }
        }
        let mut lines = verdict.errors;
        let ident = member.name.replace('-', "_");
        if entries.get(&ident) != Some(&Entry::Exempt) {
            lines.extend(presence(tree, member));
        }
        lines.sort();
        lines.dedup();
        out.push((member.name.clone(), lines));
    }
    Ok(Judgement {
        members: out,
        empty: [
            empty_scopes(rules, &scanned),
            empty_patterns(rules, &scanned, &patterns),
        ]
        .concat(),
        graph: rules.iter().filter(|rule| rule.measure.is_graph()).count(),
    })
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

/// Вердикт `dacc-rules` для одного члена; имя и корень — из снимка. Правило с `members` действует
/// в члене, чьё имя оно называет. Члену без корня (`-`) остаётся обход по умолчанию: `src/` и цели крейта, а об отсутствии корня
/// говорит проверка присутствия вызова макроса.
fn check(member: &Member, dir: &Path, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
    let root = if member.root == "-" {
        "src/lib.rs"
    } else {
        &member.root
    };
    dacc_rules::check_member(Some(&member.name), dir, Path::new(root), rules, allow)
}

/// Член и отсортированные строки его нарушений.
pub(crate) type MemberLines = (String, Vec<String>);

/// Нарушения правил для `cargo dacc status`: тот же вердикт `dacc-rules`, что у шага калитки, без
/// остановки на первой ошибке. `Ok(None)` — у шага нет предмета (нет проекции правил или снимка
/// рабочего пространства); иначе пара для каждого члена и нарушения рабочего пространства.
pub(crate) fn member_violations(tree: &Path, config: &Config) -> Result<Option<Judgement>, String> {
    let rules_path = tree.join(RULES_FILE);
    let snapshot = crate::workspace::path(tree, config);
    if !rules_path.is_file() || !snapshot.is_file() {
        return Ok(None);
    }
    let failed = |fail: Fail| fail.step;
    let rules = read(&rules_path)
        .map_err(failed)?
        .ok_or_else(|| format!("rules: {RULES_FILE} is not readable"))?;
    let rules =
        dacc_rules::parse_rules(&rules).map_err(|error| format!("rules: {RULES_FILE}: {error}"))?;
    let members = members(&read(&snapshot).map_err(failed)?.unwrap_or_default()).map_err(failed)?;
    let entries = components(tree, config).map_err(failed)?;
    let out = judge(tree, &rules, &members, &entries).map_err(failed)?;
    Ok(Some(out))
}
