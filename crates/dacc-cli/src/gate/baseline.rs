//! База добавочного шага калитки (ADR-2026-082, работа w-gate-baseline): ключ
//! `step_<имя>_baseline` называет файл дерева со строками `ключ<TAB>описание`, и
//! калитка сверяет с ним строки, которые шаг печатает в stdout.
//!
//! Сверка идёт по ключу (до первого TAB); описание только для печати: тот же ключ с другим
//! описанием — не новая строка. Адаптер `cargo-metadata` кладёт в ключ и источник
//! (`имя:источник`), поэтому смена источника известного пакета — новый ключ. Новый ключ — отказ
//! шага всегда. Исчезнувший ключ (есть в базе, нет в выводе) — отказ только при полном прогоне
//! (`gate --full`, посадка): такую строку удаляет тот же коммит. Ярусы commit и records в хуке и
//! ночной прогон частичные: у них нет коммита, чьё изменение базы они бы судили. Калитка базу не
//! пишет: рост файла базы — ручка ослабления (`loosening::quality`), удаление строк свободно.
//!
//! Источник строк и сверка разделены: [`stdout_lines`] делает строки из stdout шага, а
//! [`Gate::check_baseline`] принимает готовые строки, поэтому другой источник встаёт на место
//! первого без перестройки сверки: адаптер `step_<имя>_adapter` (`metadata_lines`, работа
//! w-transitive-deps-baseline) разбирает JSON `cargo metadata` в строки транзитивных зависимостей,
//! адаптер `cargo-dupes` (`baseline_dupes`, работа w-gate-dupes) — вывод `cargo dupes` и его stderr
//! в строки подгрупп точных дублей, адаптер `find-dup-defs` (`baseline_dup_defs`, работа w-gate-dup-defs) — вывод `find-dup-defs --json` в
//! строки членов кластеров ERROR, адаптер `rustqual-cycles` (`baseline_cycles`, работа w-gate-cycles) —
//! документы скрипта `tools/gate/cycles` в строки модулей, вошедших в циклы.
//! Шаг сначала проходит сам (код 0); базу сверяет только прошедший шаг.

use super::baseline_cycles::cycles_lines;
use super::baseline_dup_defs::dup_defs_lines;
use super::baseline_dupes::dupes_lines;
use super::Gate;
use crate::access::members;
use crate::config::extra::Adapter;
use crate::config::ExtraStep;
use crate::json_read::{self, Value};
use crate::render::head_and_count;
use crate::workspace::{self, list, text};
use crate::workspace_deps::{dependencies, source_class};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::ErrorKind;

/// Ключей в строке отказа; остальные — числом.
const KEYS_NAMED: usize = 3;

/// Строк перечня в ответе калитки; остальные — числом.
const SHOWN: usize = 20;

/// Строка базы: ключ и описание.
pub(super) type Line = (String, String);

/// Ключи строк базы: общий помощник тестов адаптеров.
#[cfg(test)]
pub(super) fn keys(lines: &[Line]) -> Vec<&str> {
    lines.iter().map(|(key, _)| key.as_str()).collect()
}

/// Начало строки stderr, которой инструмент шага сообщает о непрочитанном файле.
const WARNING: &str = "Warning:";

/// Первая строка stderr (обрезанная по пробелам), которую принимает `wanted`.
fn stderr_line(stderr: &str, wanted: impl Fn(&str) -> bool) -> Option<&str> {
    stderr.lines().map(str::trim).find(|line| wanted(line))
}

/// Отказ адаптера, чьему инструменту (`tool`) нужен stderr шага: строка, что после обрезки пробелов
/// начинается с `Warning:`, — файл не прочитан, и то, что называет `unknown` (дубли, циклы), было бы
/// «нулём» из слепоты. Общая у адаптеров `cargo-dupes` и `rustqual-cycles`.
pub(super) fn refuse_warning(stderr: &str, tool: &str, unknown: &str) -> Result<(), String> {
    match stderr_line(stderr, |line| line.starts_with(WARNING)) {
        Some(line) => Err(format!(
            "{tool} did not read a file, its {unknown} are unknown: {line}"
        )),
        None => Ok(()),
    }
}

/// Отказ адаптера, чей инструмент в нормальном прогоне молчит в stderr: любая непустая строка —
/// сообщение, которого адаптер не знает, и то, что называет `unknown`, не доверено. Адаптер
/// `find-dup-defs`.
pub(super) fn refuse_stderr(stderr: &str, tool: &str, unknown: &str) -> Result<(), String> {
    match stderr_line(stderr, |line| !line.is_empty()) {
        Some(line) => Err(format!(
            "{tool} wrote to stderr, its {unknown} are unknown: {line}"
        )),
        None => Ok(()),
    }
}

/// Источник строк — stdout шага: строки `ключ<TAB>описание`, `\r` в конце снят, пустые строки
/// пропущены. Повтор ключа в выводе свёртывается в первую строку. Ошибка называет номер строки
/// вывода.
pub(super) fn stdout_lines(stdout: &str) -> Result<Vec<Line>, String> {
    let mut seen = HashSet::new();
    let mut lines = parse(stdout, |number| format!("output line {number}"))?;
    lines.retain(|(key, _)| seen.insert(key.clone()));
    Ok(lines)
}

/// Источник строк — адаптер `cargo-metadata`: stdout `cargo metadata --format-version 1` (граф
/// зависимостей: обычный `cargo metadata` даёт `resolve` объектом, а с `--no-deps` оно `null`, и
/// тогда отказ) даёт строки `имя:источник<TAB>transitive` транзитивных сторонних зависимостей,
/// отсортированные по ключу.
/// Сторонний пакет — не член рабочего пространства; транзитивный — не прямая зависимость ни
/// одного члена (любого вида). Источник — класс `registry`, `git` или `path`, и он часть ключа:
/// смена источника известного пакета — новая строка, а прежняя исчезает; пакеты одного имени с
/// разными источниками — две строки, с одним (две версии) — одна. Разбор метаданных — общий
/// (`workspace_deps`), второго запуска cargo нет.
fn metadata_lines(stdout: &str) -> Result<Vec<Line>, String> {
    let metadata = json_read::parse(stdout)?;
    if metadata.get("resolve").is_none_or(Value::is_null) {
        return Err(
            "cargo metadata: no dependency graph (`resolve` is null): run without `--no-deps`"
                .to_owned(),
        );
    }
    let members: HashSet<&str> = list(&metadata, "workspace_members")?
        .iter()
        .map(|id| {
            id.as_str()
                .ok_or_else(|| "cargo metadata: a workspace member id is not a string".to_owned())
        })
        .collect::<Result<_, _>>()?;
    let (mut direct, mut outside) = (HashSet::new(), Vec::<&Value>::new());
    for package in list(&metadata, "packages")? {
        if members.contains(text(package, "id")?) {
            direct.extend(dependencies(package)?.into_iter().map(|dep| dep.name));
        } else {
            outside.push(package);
        }
    }
    let mut keys = BTreeSet::new();
    for package in outside {
        let name = text(package, "name")?;
        if !direct.contains(name) {
            keys.insert(format!("{name}:{}", source_class(package)?.name()));
        }
    }
    Ok(keys
        .into_iter()
        .map(|key| (key, "transitive".to_owned()))
        .collect())
}

/// Строки `ключ<TAB>описание` текста; `place(номер)` называет место строки в ошибке.
fn parse(text: &str, place: impl Fn(usize) -> String) -> Result<Vec<Line>, String> {
    let mut lines = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        match line.split_once('\t') {
            Some((key, description)) if !key.is_empty() => {
                lines.push((key.to_owned(), description.to_owned()));
            }
            _ => {
                return Err(format!(
                    "{} is not `key<TAB>description`: {line:?}",
                    place(index + 1)
                ));
            }
        }
    }
    Ok(lines)
}

/// Отказ сверки: строка вердикта и подробности (перечень строк). Печатает один
/// `extra_step`, через общий `render` с пределом ответа.
pub(super) struct BaselineRefusal {
    pub(super) line: String,
    pub(super) detail: String,
}

impl BaselineRefusal {
    /// Отказ без перечня.
    fn bare(line: String) -> BaselineRefusal {
        BaselineRefusal {
            line,
            detail: String::new(),
        }
    }
}

/// Ключи и строки печати: `ключ<TAB>описание` по строке.
fn rows(lines: &[&Line]) -> Vec<String> {
    lines
        .iter()
        .map(|(key, description)| format!("{key}\t{description}"))
        .collect()
}

impl Gate {
    /// Сверка stdout шага с его базой; вызывается после успешного шага. `journal` — текст
    /// журнала шага: у шага с базой в нём один stderr (stdout идёт в свой файл), и адаптер,
    /// которому нужен stderr, читает его оттуда; второго запуска нет. Ничего не печатает:
    /// отказ несёт вердикт и подробности.
    pub(super) fn baseline_step(
        &self,
        step: &ExtraStep,
        stdout: &str,
        journal: &str,
    ) -> Result<(), BaselineRefusal> {
        let lines = match step.adapter {
            None => stdout_lines(stdout),
            Some(Adapter::CargoMetadata) => metadata_lines(stdout),
            Some(Adapter::CargoDupes) => dupes_lines(stdout, journal, &self.tree),
            Some(Adapter::FindDupDefs) => dup_defs_lines(stdout, journal, &self.tree),
            Some(Adapter::RustqualCycles) => self
                .snapshot_members()
                .and_then(|members| cycles_lines(stdout, journal, &members)),
        }
        .map_err(|problem| {
            BaselineRefusal::bare(format!("extra step {}: baseline: {problem}", step.name))
        })?;
        self.check_baseline(step, &lines)
    }

    /// Имена членов из снимка рабочего пространства дерева калитки (`doc/workspace.tsv`).
    fn snapshot_members(&self) -> Result<Vec<String>, String> {
        members(&self.tree, &self.config)
            .map(|members| members.into_iter().map(|member| member.name).collect())
            .ok_or_else(|| {
                format!(
                    "{}/{} is unreadable: run cargo dacc emit workspace",
                    self.config.doc,
                    workspace::FILE
                )
            })
    }

    /// Сверка готовых строк с базой шага (`step.baseline`); без базы — сверять нечего.
    pub(super) fn check_baseline(
        &self,
        step: &ExtraStep,
        lines: &[Line],
    ) -> Result<(), BaselineRefusal> {
        let Some(path) = &step.baseline else {
            return Ok(());
        };
        let name = &step.name;
        let base = self
            .read_baseline(name, path)
            .map_err(BaselineRefusal::bare)?;
        let known: HashSet<&str> = base.iter().map(|(key, _)| key.as_str()).collect();
        let seen: HashSet<&str> = lines.iter().map(|(key, _)| key.as_str()).collect();
        let new: Vec<&Line> = lines
            .iter()
            .filter(|(key, _)| !known.contains(key.as_str()))
            .collect();
        let gone: Vec<&Line> = if self.full {
            base.iter()
                .filter(|(key, _)| !seen.contains(key.as_str()))
                .collect()
        } else {
            Vec::new()
        };
        if new.is_empty() && gone.is_empty() {
            return Ok(());
        }
        let (mut parts, mut detail) = (Vec::new(), String::new());
        for (lines, part, heading) in [
            (
                &new,
                "not in",
                "new lines, fix the cause (the baseline only shrinks):",
            ),
            (
                &gone,
                "gone from the output, still in",
                "gone lines, delete them from the baseline in this commit:",
            ),
        ] {
            if lines.is_empty() {
                continue;
            }
            let keys: Vec<String> = lines.iter().map(|(key, _)| key.clone()).collect();
            parts.push(format!(
                "{} {part} {path}: {}",
                lines.len(),
                head_and_count(&keys, KEYS_NAMED, ", ")
            ));
            detail.push_str(&format!(
                "{heading}\n{}\n",
                head_and_count(&rows(lines), SHOWN, "\n")
            ));
        }
        Err(BaselineRefusal {
            line: format!("extra step {name}: baseline: {}", parts.join("; ")),
            detail,
        })
    }

    /// Строки базы из дерева; файла нет, строка неразборчива или ключ повторён — отказ с местом.
    fn read_baseline(&self, name: &str, path: &str) -> Result<Vec<Line>, String> {
        let text = match fs::read_to_string(self.tree.join(path)) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Err(format!(
                    "extra step {name}: baseline file not found: {path}"
                ));
            }
            Err(error) => {
                return Err(format!("extra step {name}: baseline {path}: {error}"));
            }
        };
        let refuse = |problem: String| format!("extra step {name}: baseline {problem}");
        let lines = parse(&text, |number| format!("{path}:{number}")).map_err(refuse)?;
        let mut first: HashMap<&str, usize> = HashMap::new();
        for (index, (key, _)) in lines.iter().enumerate() {
            if let Some(before) = first.insert(key, index) {
                return Err(refuse(format!(
                    "{path}: key {key:?} is repeated (entries {} and {})",
                    before + 1,
                    index + 1
                )));
            }
        }
        Ok(lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(key: &str, description: &str) -> Line {
        (key.to_owned(), description.to_owned())
    }

    #[test]
    fn lines_split_at_the_first_tab_skip_blanks_and_fold_repeated_keys() {
        let lines = stdout_lines("a\tone\ttwo\r\n\nb\t\na\tlate\n").expect("разобрано");
        assert_eq!(lines, [line("a", "one\ttwo"), line("b", "")]);
    }

    #[test]
    fn a_line_without_a_tab_or_a_key_is_refused_with_its_place() {
        assert!(stdout_lines("a\tx\nplain\n")
            .expect_err("нет TAB")
            .starts_with("output line 2 is not"));
        assert!(stdout_lines("\tx\n")
            .expect_err("нет ключа")
            .starts_with("output line 1 is not"));
    }

    /// Фикстура метаданных: член `m` зависит от `direct` (реестр), `lib` (путь), `devtool`
    /// (dev, реестр) и `buildtool` (build, реестр); `direct` — от `deep` (реестр, одна версия из
    /// двух) и `git-dep` (git); `devtool` — от `devdeep`, `buildtool` — от `builddeep`; `lib` —
    /// член; `zeta` и `alpha` — чужие транзитивные. `extra` — дополнительные пакеты, `resolve` —
    /// текст поля `resolve` (у `--no-deps` оно `null`).
    fn metadata_with(extra: &str, resolve: &str) -> String {
        let dep = |name: &str, kind: &str, source: &str| {
            format!(r#"{{"name": "{name}", "kind": {kind}, "source": {source}}}"#)
        };
        let registry = r#""registry+https://github.com/rust-lang/crates.io-index""#;
        let git = r#""git+https://example.org/g?branch=main#abc""#;
        let package = |id: &str, source: &str, deps: &[String]| {
            let name = id.split(' ').next().expect("имя");
            format!(
                r#"{{"id": "{id}", "name": "{name}", "source": {source}, "dependencies": [{}]}}"#,
                deps.join(",")
            )
        };
        let normal = |name: &str, source: &str| dep(name, "null", source);
        let packages = [
            package(
                "m 0.1.0",
                "null",
                &[
                    normal("direct", registry),
                    normal("lib", "null"),
                    dep("devtool", r#""dev""#, registry),
                    dep("buildtool", r#""build""#, registry),
                ],
            ),
            package("lib 0.1.0", "null", &[normal("direct", registry)]),
            package(
                "direct 1.0.0",
                registry,
                &[
                    normal("zeta", registry),
                    normal("git-dep", git),
                    normal("alpha", registry),
                ],
            ),
            package("devtool 1.0.0", registry, &[normal("devdeep", registry)]),
            package(
                "buildtool 1.0.0",
                registry,
                &[normal("builddeep", registry)],
            ),
            package("devdeep 1.0.0", registry, &[]),
            package("builddeep 1.0.0", registry, &[]),
            package("zeta 1.0.0", registry, &[]),
            package("zeta 2.0.0", registry, &[]),
            package("git-dep 0.3.0", git, &[]),
            package("alpha 0.1.0", registry, &[]),
        ];
        format!(
            r#"{{"packages": [{}{extra}], "workspace_members": ["m 0.1.0", "lib 0.1.0"], "resolve": {resolve}}}"#,
            packages.join(",")
        )
    }

    fn metadata(extra: &str) -> String {
        metadata_with(extra, "{}")
    }

    fn transitive(key: &str) -> Line {
        line(key, "transitive")
    }

    #[test]
    fn the_adapter_lists_transitive_third_party_packages_sorted_by_name_and_source() {
        let lines = metadata_lines(&metadata("")).expect("разобрано");
        // `direct`, `devtool` и `buildtool` — прямые зависимости члена (обычная, dev, build),
        // `m` и `lib` — члены: ни одного нет в строках, а их транзитивные есть; две версии
        // `zeta` из одного источника — одна строка.
        assert_eq!(
            lines,
            [
                transitive("alpha:registry"),
                transitive("builddeep:registry"),
                transitive("devdeep:registry"),
                transitive("git-dep:git"),
                transitive("zeta:registry")
            ]
        );
    }

    #[test]
    fn one_name_from_two_sources_is_two_lines_and_a_changed_source_is_a_new_key() {
        let zeta = r#", {"id": "zeta 3.0.0", "name": "zeta", "source": "git+https://example.org/z#1", "dependencies": []}"#;
        let lines = metadata_lines(&metadata(zeta)).expect("разобрано");
        assert!(lines.contains(&transitive("zeta:registry")), "{lines:?}");
        assert!(lines.contains(&transitive("zeta:git")), "{lines:?}");
        assert_eq!(lines.len(), 6, "{lines:?}");
    }

    #[test]
    fn a_package_outside_the_workspace_by_path_is_a_path_line_and_a_direct_one_is_cut() {
        let outside = r#", {"id": "p 0.1.0", "name": "p", "source": null, "dependencies": []}"#;
        let lines = metadata_lines(&metadata(outside)).expect("разобрано");
        assert!(lines.contains(&transitive("p:path")), "{lines:?}");
        assert!(
            !lines.iter().any(|(key, _)| key.starts_with("direct:")),
            "{lines:?}"
        );
    }

    #[test]
    fn metadata_without_the_dependency_graph_is_refused() {
        // `cargo metadata --no-deps` печатает `"resolve": null`; без поля — тоже не граф.
        let refused = metadata_lines(&metadata_with("", "null")).expect_err("resolve null");
        assert!(refused.contains("no dependency graph"), "{refused}");
        let absent = r#"{"packages": [], "workspace_members": []}"#;
        assert!(metadata_lines(absent)
            .expect_err("нет resolve")
            .contains("no dependency graph"));
    }

    #[test]
    fn broken_metadata_is_refused_not_read_as_empty() {
        for text in [
            "not json",
            "{}",
            r#"{"resolve": {}}"#,
            r#"{"packages": [], "workspace_members": [1], "resolve": {}}"#,
            r#"{"packages": [{"id": "a", "name": "a", "source": "ftp+x", "dependencies": []}], "workspace_members": [], "resolve": {}}"#,
        ] {
            metadata_lines(text).expect_err(text);
        }
        // С `resolve` объектом отказывает уже отсутствие `workspace_members`, и отказ называет поле.
        let missing = metadata_lines(r#"{"resolve": {}}"#).expect_err("нет workspace_members");
        assert!(missing.contains("workspace_members"), "{missing}");
    }
}
