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
//! Отказ от всего этого — флаг `--no-regen`: прежний отказ калитки с
//! исправлением. Вызывающий передаёт его явно (`work done` — внутреннему
//! коммиту аргументом), глобального состояния нет.

use crate::config::Config;
use crate::{changelog_emit, format, git, hint, layout, outcome, rules_emit, workspace};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::hash::{DefaultHasher, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Флаг отказа от перепорождения в командах `commit` и `work done`.
pub(crate) const NO_REGEN: &str = "--no-regen";

/// Перепорождает порождённые файлы проекта и возвращает изменённые пути от
/// корня репозитория. Не создаёт файлов, которых проект не завёл; сбой
/// генератора не отказ: файл остаётся как был, и судит калитка.
pub(crate) fn regenerate_derived(repo: &git::Repo, config: &Config) -> Vec<PathBuf> {
    let root = repo.root.as_path();
    let mut changed = Vec::new();
    // Порядок: проекции правил читают снимок рабочего пространства.
    workspace_snapshot(root, config, &mut changed);
    rule_projections(root, config, &mut changed);
    directives(root, config, &mut changed);
    changelog(root, config, &mut changed);
    project_files(root, config, &mut changed);
    changed.sort();
    changed.dedup();
    changed
}

/// Записывает `text` в `relative`, если файл другой; путь — в `changed`.
fn refresh(root: &Path, relative: &str, text: &str, changed: &mut Vec<PathBuf>) {
    let path = root.join(relative);
    if fs::read_to_string(&path).ok().as_deref() != Some(text) && fs::write(&path, text).is_ok() {
        changed.push(PathBuf::from(relative));
    }
}

/// Снимок рабочего пространства — если проект его завёл.
fn workspace_snapshot(root: &Path, config: &Config, changed: &mut Vec<PathBuf>) {
    if !workspace::path(root, config).is_file() {
        return;
    }
    if let Ok(text) = workspace::render(root) {
        let shown = format!("{}/{}", config.doc, workspace::FILE);
        refresh(root, &shown, &text, changed);
    }
}

/// Проекции правил — если проект завёл `dacc.rules` или записи правил (так же
/// решает шаг калитки).
fn rule_projections(root: &Path, config: &Config, changed: &mut Vec<PathBuf>) {
    let has_file = root.join(rules_emit::RULES_FILE).is_file();
    let has_records = fs::read_dir(root.join(&config.doc).join("rule"))
        .is_ok_and(|mut records| records.next().is_some());
    if !has_file && !has_records {
        return;
    }
    if let Ok(fresh) = rules_emit::render(root, config) {
        if let Ok(paths) = rules_emit::write(root, &fresh) {
            changed.extend(paths.into_iter().map(PathBuf::from));
        }
    }
}

/// Директивы агентов — если проект завёл `AGENTS.md`.
fn directives(root: &Path, config: &Config, changed: &mut Vec<PathBuf>) {
    if root.join("AGENTS.md").is_file() {
        refresh(
            root,
            "AGENTS.md",
            &crate::access::directives(config),
            changed,
        );
    }
}

/// Блоки Upgrade notes в `CHANGELOG.md` — если в нём есть размеченные блоки.
/// Выпуск записей без блока генератор не чинит (раздел — проза): файл остаётся
/// как был, и судит калитка.
fn changelog(root: &Path, config: &Config, changed: &mut Vec<PathBuf>) {
    if let Ok(Some(notes)) = changelog_emit::fresh(root, config) {
        refresh(root, changelog_emit::FILE, &notes.fresh, changed);
    }
}

/// Файлы проекта: `regen_command` запускается в корне, входят затронутые ею.
fn project_files(root: &Path, config: &Config, changed: &mut Vec<PathBuf>) {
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
        Ok(out) => eprintln!(
            "regen_command failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim_end()
        ),
        Err(error) => eprintln!("regen_command not started: {error}"),
    }
    let after = dirty(root);
    changed.extend(touched(&before, &after).into_iter().map(PathBuf::from));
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
