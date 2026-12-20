//! Порождённое порождается само (ADR-2026-063, работа w-derived-autoemit).
//!
//! Команда, которая умеет исправить устаревший порождённый файл, исправляет его,
//! а не отказывает; калитка остаётся строгим судьёй и сверяет свежесть, как
//! прежде. `commit` и `work done` перед набором путей вызывают
//! [`regenerate_derived`]: генераторы DACC (директивы `AGENTS.md`, снимок
//! рабочего пространства, проекции правил, блоки Upgrade notes `CHANGELOG.md`)
//! работают только над теми файлами,
//! которые проект уже завёл, — проект, не пользующийся ими, их не получает.
//! Файлы самого проекта (сайт, схемы) перепорождает его `regen_command` из
//! `dacc.toml`: DACC не знает их имён, поэтому входят те, что команда тронула, —
//! по сравнению `git status` до и после, а не все чужие правки дерева.
//!
//! Пол атак поднимается там же: если единственный отказ калитки — «прошло
//! больше атак, чем записано в точном `doctest_floor`», коммит записывает число
//! из отказа в `dacc.toml`, включает файл в коммит и повторяет попытку. Это
//! ужесточение. Число ниже пола остаётся отказом: ослабление требует
//! `Dacc-Loosen` и права. Выбор места — в команде, а не в хуке: хук работает на
//! выгруженном дереве коммита и не может изменить сам коммит, а отдельный
//! прогон атак перед каждым коммитом удвоил бы цену коммита ради редкого
//! случая; повтор платит вторым прогоном калитки только там, где пол и правда
//! поднимается.
//!
//! Исключение — дерево, чьё закрепление `dacc-work` старше инструмента (ADR-2026-076,
//! работа w-tool-tree-compat). Порождённые файлы такого дерева читает закреплённая
//! сборка, а их форма менялась между выпусками, поэтому генераторы DACC здесь не
//! пишут ничего: ни директивы, ни снимок, ни проекции, ни блоки `CHANGELOG.md`.
//! `regen_command` проекта запускается как обычно — это его команда. Ответ
//! называет пропуск одной строкой один раз за команду ([`Derived::announce_pin`]):
//! печатает её тот, кто отвечает за команду.
//!
//! Отказ от всего этого — флаг `--no-regen`: прежний отказ калитки с
//! исправлением. Вызывающий передаёт его явно (`work done` — внутреннему
//! коммиту аргументом), глобального состояния нет.
//!
//! Те же генераторы зовёт `cargo dacc emit all` (работа w-emit-all-regen), но
//! через [`regenerate`], которая не молчит о сбое: коммит и `work done` судит
//! калитка, а человек, попросивший `emit all`, ждёт ответа, и сбой шага —
//! отказ с его именем. Второго списка генераторов нет: [`regenerate_derived`]
//! — та же [`regenerate`] без отказа.

use crate::config::Config;
use crate::{changelog_emit, format, git, hint, layout, outcome, rules_emit, version, workspace};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::hash::{DefaultHasher, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Флаг отказа от перепорождения в командах `commit` и `work done`.
pub(crate) const NO_REGEN: &str = "--no-regen";

/// Имя шага команды проекта: оно же ключ `dacc.toml`.
pub(crate) const REGEN_COMMAND: &str = "regen_command";

/// Шаги генераторов DACC под теми же именами, что у шагов калитки.
const DIRECTIVES: &str = "directives";
const WORKSPACE: &str = "workspace";
const PROJECTIONS: &str = "rules projections";
const CHANGELOG: &str = "changelog";

/// Что делать с `AGENTS.md`, которого проект не завёл: `commit` и `work done`
/// его не создают, как и прочие порождённые файлы, а `emit all` создаёт.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Directives {
    IfPresent,
    Create,
}

/// Шаг, который не удался: имя шага и причина.
pub(crate) struct Failed {
    pub(crate) step: &'static str,
    pub(crate) reason: String,
}

/// Исход перепорождения: изменённые пути от корня репозитория, число файлов
/// DACC, что уже были свежи (файлы `regen_command` не в счёте: о них известно
/// лишь, что она тронула), строки о том, чего проект не завёл, сбои шагов и
/// закрепление, если оно старше инструмента и генераторы DACC не запускались.
#[derive(Default)]
pub(crate) struct Regeneration {
    pub(crate) changed: Vec<PathBuf>,
    pub(crate) unchanged: usize,
    pub(crate) absent: Vec<String>,
    pub(crate) failed: Vec<Failed>,
    pub(crate) pinned: Option<version::Pinned>,
}

impl Regeneration {
    fn fail(&mut self, step: &'static str, reason: impl Into<String>) {
        self.failed.push(Failed {
            step,
            reason: reason.into(),
        });
    }
}

/// Перепорождённое `commit` и `work done`: изменённые пути и закрепление дерева, если оно
/// старше инструмента.
pub(crate) struct Derived {
    pub(crate) changed: Vec<PathBuf>,
    /// `regen_command` проекта не удалась (о сбое уже напечатано).
    pub(crate) command_failed: bool,
    pinned: Option<version::Pinned>,
}

impl Derived {
    /// Ничего не перепорождалось: `--no-regen`.
    pub(crate) fn none() -> Derived {
        Derived {
            changed: Vec::new(),
            command_failed: false,
            pinned: None,
        }
    }

    /// Одна строка о том, что порождённые файлы ведёт версия закрепления. Печатает её тот, кто
    /// отвечает за команду: `commit` в своей внешней функции, `work done` в `done` (попытка
    /// повторяется, строка нужна один раз). Внутренний `commit::run_tailed` не печатает.
    pub(crate) fn announce_pin(&self) {
        let Some(pinned) = &self.pinned else {
            return;
        };
        let args: Vec<OsString> = std::env::args_os().collect();
        if format::scan(&args) != format::Format::Json {
            println!(
                "not regenerated: the generated files {}; raise the pin to hand them to the tool",
                pinned.follows()
            );
        }
    }
}

/// Перепорождает порождённые файлы проекта и возвращает изменённые пути от
/// корня репозитория. Не создаёт файлов, которых проект не завёл; сбой
/// генератора не отказ: файл остаётся как был, и судит калитка.
pub(crate) fn regenerate_derived(repo: &git::Repo, config: &Config) -> Derived {
    let done = regenerate(repo, config, Directives::IfPresent);
    // О сбое генератора молчим, судит калитка; о команде проекта говорили всегда.
    let mut command_failed = false;
    for failure in done.failed.iter().filter(|f| f.step == REGEN_COMMAND) {
        eprintln!("{} {}", failure.step, failure.reason);
        command_failed = true;
    }
    Derived {
        changed: done.changed,
        command_failed,
        pinned: done.pinned,
    }
}

/// Перепорождает те же файлы и ничего не скрывает: сбои шагов названы в
/// исходе, а шаги после сбойного всё равно идут — сделанное остаётся. Дерево
/// старше инструмента: генераторы DACC не запускаются (порождённое ведёт версия
/// закрепления), `regen_command` проекта запускается как обычно.
pub(crate) fn regenerate(
    repo: &git::Repo,
    config: &Config,
    directives: Directives,
) -> Regeneration {
    let root = repo.root.as_path();
    let mut done = Regeneration {
        pinned: version::older_tree(root),
        ..Regeneration::default()
    };
    if done.pinned.is_none() {
        // Порядок: проекции правил читают снимок рабочего пространства.
        workspace_snapshot(root, config, &mut done);
        rule_projections(root, config, &mut done);
        directive_file(root, config, directives, &mut done);
        changelog(root, config, &mut done);
    }
    project_files(root, config, &mut done);
    done.changed.sort();
    done.changed.dedup();
    done
}

/// Записывает `text` в `relative`, если файл другой: путь — в `changed`, равный
/// файл — в счёт неизменённых, сбой записи — сбой шага `step`.
fn refresh(root: &Path, relative: &str, text: &str, step: &'static str, done: &mut Regeneration) {
    let path = root.join(relative);
    if fs::read_to_string(&path).ok().as_deref() == Some(text) {
        done.unchanged += 1;
    } else if let Err(error) = fs::write(&path, text) {
        done.fail(step, format!("{relative} not written: {error}"));
    } else {
        done.changed.push(PathBuf::from(relative));
    }
}

/// Снимок рабочего пространства — если проект его завёл.
fn workspace_snapshot(root: &Path, config: &Config, done: &mut Regeneration) {
    let shown = format!("{}/{}", config.doc, workspace::FILE);
    if !workspace::path(root, config).is_file() {
        done.absent.push(format!(
            "not created: {shown} — the project has none; cargo dacc emit workspace creates it"
        ));
        return;
    }
    match workspace::render(root) {
        Ok(text) => refresh(root, &shown, &text, WORKSPACE, done),
        Err(problem) => done.fail(WORKSPACE, problem),
    }
}

/// Проекции правил — если проект завёл `dacc.rules` или записи правил (так же
/// решает шаг калитки).
fn rule_projections(root: &Path, config: &Config, done: &mut Regeneration) {
    let has_file = root.join(rules_emit::RULES_FILE).is_file();
    let has_records = fs::read_dir(root.join(&config.doc).join("rule"))
        .is_ok_and(|mut records| records.next().is_some());
    if !has_file && !has_records {
        done.absent.push(format!(
            "not created: {} — the project has neither it nor rule records; cargo dacc emit rules creates it",
            rules_emit::RULES_FILE
        ));
        return;
    }
    let fresh = match rules_emit::render(root, config) {
        Ok(fresh) => fresh,
        Err((_, problem)) => {
            done.fail(PROJECTIONS, problem);
            return;
        }
    };
    let pending = rules_emit::stale(root, &fresh);
    done.unchanged += fresh
        .files
        .keys()
        .filter(|path| !pending.contains(path))
        .count();
    match rules_emit::write(root, &fresh) {
        Ok(paths) => done.changed.extend(paths.into_iter().map(PathBuf::from)),
        // Записанное до сбоя остаётся в дереве, но не называется: `write` отдаёт
        // пути только целиком, как и для `commit`, который их тоже не получал.
        Err(refusal) => done.fail(PROJECTIONS, refusal.reason()),
    }
}

/// Директивы агентов — если проект завёл `AGENTS.md` или просит создать его.
fn directive_file(root: &Path, config: &Config, mode: Directives, done: &mut Regeneration) {
    if mode == Directives::IfPresent && !root.join("AGENTS.md").is_file() {
        return;
    }
    let text = crate::access::directives(config);
    refresh(root, "AGENTS.md", &text, DIRECTIVES, done);
}

/// Блоки Upgrade notes в `CHANGELOG.md` — если в нём есть размеченные блоки.
/// Выпуск записей без блока генератор не чинит (раздел — проза): файл остаётся
/// как был, и судит калитка.
fn changelog(root: &Path, config: &Config, done: &mut Regeneration) {
    match changelog_emit::fresh(root, config) {
        Ok(Some(notes)) => refresh(root, changelog_emit::FILE, &notes.fresh, CHANGELOG, done),
        Ok(None) => done.absent.push(format!(
            "not generated: {} — no marked upgrade-notes block in it; the blocks are written by hand",
            changelog_emit::FILE
        )),
        Err((_, problem)) => done.fail(CHANGELOG, problem),
    }
}

/// Файлы проекта: `regen_command` запускается в корне, входят затронутые ею.
fn project_files(root: &Path, config: &Config, done: &mut Regeneration) {
    let Some((program, args)) = config
        .regen_command
        .as_deref()
        .and_then(|words| words.split_first())
    else {
        return;
    };
    let before = dirty(root);
    let ran = Command::new(program).args(args).current_dir(root).output();
    match ran {
        Ok(out) if out.status.success() => {}
        Ok(out) => done.fail(
            REGEN_COMMAND,
            format!(
                "failed ({}): {}",
                out.status,
                String::from_utf8_lossy(&out.stderr).trim_end()
            ),
        ),
        Err(error) => done.fail(REGEN_COMMAND, format!("not started: {error}")),
    }
    let after = dirty(root);
    done.changed
        .extend(touched(&before, &after).into_iter().map(PathBuf::from));
}

/// Грязные пути рабочего дерева и отпечаток содержимого каждого (`None` —
/// файла нет): по отпечатку видно, что команда тронула и уже грязный файл.
fn dirty(root: &Path) -> BTreeMap<String, Option<u64>> {
    let status = git::command(root)
        .args([
            "status",
            "--porcelain",
            "-z",
            "--no-renames",
            "--untracked-files=all",
        ])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default();
    status
        .split('\0')
        .filter_map(|entry| entry.get(3..))
        .filter(|path| !path.is_empty())
        .map(|path| (path.to_owned(), fingerprint(&root.join(path))))
        .collect()
}

fn fingerprint(path: &Path) -> Option<u64> {
    let bytes = fs::read(path).ok()?;
    let mut hasher = DefaultHasher::new();
    hasher.write(&bytes);
    Some(hasher.finish())
}

/// Пути, ставшие грязными или изменившие содержимое между снимками.
fn touched(
    before: &BTreeMap<String, Option<u64>>,
    after: &BTreeMap<String, Option<u64>>,
) -> Vec<String> {
    after
        .iter()
        .filter(|(path, print)| before.get(*path) != Some(print))
        .map(|(path, _)| path.clone())
        .collect()
}

/// Добавляет в эффективный набор путей коммита перепорождённые, без повторов.
pub(crate) fn include(paths: &mut Vec<OsString>, extra: &[PathBuf]) {
    for path in extra {
        let path = path.as_os_str();
        if !paths.iter().any(|known| known == path) {
            paths.push(path.to_owned());
        }
    }
}

/// Называет перепорождённые файлы: строка `regenerated: <путь>` и путь в
/// машинном исходе. В машинном формате stdout — только исход.
pub(crate) fn announce(changed: &[PathBuf]) {
    let args: Vec<OsString> = std::env::args_os().collect();
    let text = format::scan(&args) != format::Format::Json;
    for path in changed {
        let shown = path.to_string_lossy();
        outcome::changed(&shown);
        if text {
            println!("regenerated: {shown}");
        }
    }
}

/// Поднятый пол: прежний текст `dacc.toml` для отката при дальнейшем отказе.
pub(crate) struct Raised {
    file: PathBuf,
    original: String,
}

impl Raised {
    /// Путь `dacc.toml` от корня репозитория — он входит в коммит.
    pub(crate) fn path() -> PathBuf {
        PathBuf::from(layout::CONFIG)
    }

    /// Возвращает прежний текст: отказ не оставляет правки в дереве.
    pub(crate) fn restore(&self) {
        let _ = fs::write(&self.file, &self.original);
    }
}

/// Поднимает точный пол атак в `dacc.toml`, если `output` — вывод калитки, чей
/// единственный отказ «прошло больше атак, чем пол». `paths` — набор путей
/// коммита: правка чужих несохранённых изменений `dacc.toml` в коммит не
/// попадает.
pub(crate) fn raise_floor(repo: &git::Repo, output: &str, paths: &[OsString]) -> Option<Raised> {
    if output.matches("GATE FAIL: ").count() != 1 {
        return None;
    }
    let floor = hint::exact_floor(output)?;
    let root = repo.root.as_path();
    let listed = paths
        .iter()
        .any(|path| path.to_str() == Some(layout::CONFIG));
    let clean = git::read(root, &["status", "--porcelain", "--", layout::CONFIG])
        .is_some_and(|status| status.is_empty());
    if !listed && !clean {
        return None;
    }
    let file = root.join(layout::CONFIG);
    let original = fs::read_to_string(&file).ok()?;
    let raised = with_floor(&original, floor)?;
    fs::write(&file, raised).ok()?;
    Some(Raised { file, original })
}

/// Текст настройки с новым значением явного `doctest_floor`; `None` — ключа
/// в файле нет.
fn with_floor(text: &str, floor: usize) -> Option<String> {
    let mut found = false;
    let lines: Vec<String> = text
        .lines()
        .map(|line| match line.split_once('=') {
            Some((key, _)) if key.trim() == "doctest_floor" => {
                found = true;
                format!("doctest_floor = \"{floor}\"")
            }
            _ => line.to_owned(),
        })
        .collect();
    let tail = if text.ends_with('\n') { "\n" } else { "" };
    found.then(|| format!("{}{tail}", lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_floor_line_is_replaced_and_the_rest_is_kept() {
        let text = "# комментарий\ngate_command = \"true\"\ndoctest_floor = \"3\"\n";
        assert_eq!(
            with_floor(text, 4).as_deref(),
            Some("# комментарий\ngate_command = \"true\"\ndoctest_floor = \"4\"\n")
        );
        assert_eq!(with_floor("gate_command = \"true\"\n", 4), None);
    }

    #[test]
    fn only_new_or_changed_dirty_paths_are_touched() {
        let map = |items: &[(&str, u64)]| -> BTreeMap<String, Option<u64>> {
            items
                .iter()
                .map(|(path, print)| ((*path).to_owned(), Some(*print)))
                .collect()
        };
        let before = map(&[("foreign.txt", 1), ("edited.txt", 2)]);
        let after = map(&[("foreign.txt", 1), ("edited.txt", 3), ("new.txt", 4)]);
        assert_eq!(touched(&before, &after), ["edited.txt", "new.txt"]);
    }

    #[test]
    fn included_paths_are_never_repeated() {
        let mut paths = vec![OsString::from("a"), OsString::from("b")];
        include(&mut paths, &[PathBuf::from("b"), PathBuf::from("c")]);
        assert_eq!(paths, ["a", "b", "c"].map(OsString::from));
    }
}
