//! Красный прогон на родителе и автопоиск RedBefore (работа w-executor-config,
//! ADR-2026-063).
//!
//! `run_on_parent` выгружает дерево родителя, накладывает тестовые файлы
//! коммита и исполняет в нём `cargo test` один раз для всех названных тестов.
//! `detect` ищет доказательство сам, когда `--red-before` не назван: кандидаты —
//! настоящие тесты (правила proof.rs) в тестовых файлах, которые коммит добавил
//! или у которых изменилось тело функции; доказательством становятся те, что на
//! родителе падают.
//!
//! Какой коммит. Доказательство снимается с одного коммита, когда вне каталога
//! реестра меняет файлы один коммит — приземляемый или единственный коммит
//! содержимого работы с трейлером `Dacc-Work: <работа>` (ADR-2026-079: коммит
//! приземления может нести один журнал): красный прогон на родителе этого коммита
//! с его тестовыми файлами, зелёный — полный ярус калитки на приземляемом дереве.
//! Коммитов содержимого несколько — доказательство по всему диапазону работы
//! ([`crate::red_range`]). Нет ни одного — отказ `red-before-none-found`, он
//! называет правило.

use crate::code;
use crate::proof::{
    carries_tests, fn_is_a_test, is_test_file, short, split_inline, strip_qualifiers, RedFail,
};
use crate::{gate, git, hooks, layout};
use std::fs;
use std::path::Path;
use std::process::Stdio;

/// Каталог выгрузки родителя в каталоге git и каталог сборки красного прогона.
const RED_TREE: &str = "dacc-red-tree";
const RED_TARGET: &str = "target/gate-red";

/// Итог одного прогона на родителе.
pub(crate) struct ParentRun {
    pub(crate) parent: String,
    pub(crate) stdout: String,
    pub(crate) success: bool,
}

fn not_run(reason: String) -> RedFail {
    (code::RED_BEFORE_NOT_RUN, reason)
}

/// Родитель коммита.
pub(crate) fn parent_of(repo: &git::Repo, commit: &str) -> Result<String, RedFail> {
    let parent = format!("{commit}^");
    git::read(&repo.root, &["rev-parse", "--verify", "--quiet", &parent]).ok_or_else(|| {
        not_run(format!(
            "commit {} has no parent to run the RedBefore test on",
            short(commit)
        ))
    })
}

/// `cargo test` с фильтрами `names` на родителе с тестовыми файлами коммита.
/// Родитель без манифеста красный прогон не отличает от сломанного дерева.
pub(crate) fn run_on_parent(
    repo: &git::Repo,
    commit: &str,
    parent: &str,
    names: &[&str],
) -> Result<ParentRun, RedFail> {
    run_tree(repo, parent, &[], names, |tree| {
        overlay_tests(&repo.root, parent, commit, tree)
    })
}

/// `cargo test` `target` (например, `--test <bin>`) с фильтрами `names` на дереве
/// ревизии `rev`, которое `prepare` дополняет после выгрузки (тестовые файлы поверх). Дерево без манифеста красный
/// прогон не отличает от сломанного.
pub(crate) fn run_tree(
    repo: &git::Repo,
    rev: &str,
    target: &[&str],
    names: &[&str],
    prepare: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<ParentRun, RedFail> {
    let root = &repo.root;
    if !git::succeeds(
        root,
        &["cat-file", "-e", &format!("{rev}:{}", layout::MANIFEST)],
    ) {
        return Err(not_run(format!(
            "commit {} has no {}: a red run cannot be told from a tree that does not build at all",
            short(rev),
            layout::MANIFEST
        )));
    }
    // Замок выгрузки — от выгрузки дерева до его удаления (работа
    // w-gate-export-lock): параллельный процесс в этом каталоге git не подменит
    // файлы, на которых идёт прогон.
    let export = gate::ExportLock::acquire(repo)
        .map_err(|problem| not_run(format!("the tree is not prepared: {problem}")))?;
    let tree = repo.git_dir.join(RED_TREE);
    let prepared = hooks::export_commit(repo, rev, &tree, &export).and_then(|()| prepare(&tree));
    prepared.map_err(|problem| not_run(format!("the tree is not prepared: {problem}")))?;
    let output = gate::cargo_command(&tree, &root.join(RED_TARGET))
        .args(["test", "--locked", "--offline", "--no-fail-fast"])
        .args(target)
        .arg("--")
        .args(names)
        .stdin(Stdio::null())
        .output();
    let _ = fs::remove_dir_all(&tree);
    drop(export);
    let output = output.map_err(|error| not_run(format!("cargo test did not start: {error}")))?;
    Ok(ParentRun {
        parent: rev.to_owned(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        success: output.status.success(),
    })
}

/// Тестовые файлы, добавленные (`A`) или изменённые (`M`) коммитом.
pub(crate) fn changed_test_files(
    root: &Path,
    parent: &str,
    commit: &str,
) -> Result<Vec<(String, String)>, String> {
    let changed = git::command(root)
        .args(["diff-tree", "-r", "--no-renames", "--name-status", "-z"])
        .args(["--diff-filter=AM", parent, commit])
        .output()
        .map_err(|error| error.to_string())?;
    let listing = String::from_utf8_lossy(&changed.stdout).into_owned();
    let mut fields = listing.split('\0');
    let mut files = Vec::new();
    while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
        if is_test_file(path) {
            files.push((status.to_owned(), path.to_owned()));
        }
    }
    Ok(files)
}

/// Дерево родителя получает поверх себя тестовые файлы, которые коммит добавил,
/// и изменённые тестовые файлы, несущие тесты: красный тест исполняется без
/// починки, но со своим файлом. Изменённый вспомогательный модуль без тестов
/// не накладывается — в нём может лежать сама починка (работа
/// w-red-before-support).
fn overlay_tests(root: &Path, parent: &str, commit: &str, tree: &Path) -> Result<(), String> {
    for (status, path) in changed_test_files(root, parent, commit)? {
        let blob = git::command(root)
            .args(["cat-file", "blob", &format!("{commit}:{path}")])
            .output()
            .map_err(|error| error.to_string())?;
        if !blob.status.success() {
            return Err(format!("{path} is not read from the commit"));
        }
        if status == "M" && !carries_tests(&String::from_utf8_lossy(&blob.stdout)) {
            continue;
        }
        let target = tree.join(&path);
        if let Some(dir) = target.parent() {
            fs::create_dir_all(dir).map_err(|error| error.to_string())?;
        }
        fs::write(&target, &blob.stdout).map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Статус теста в выводе libtest: прошёл, упал. Строка `test <путь> ... ok` —
/// путь равен имени или кончается на `::имя`; чужое имя, частью которого стало
/// искомое, не считается.
pub(crate) fn status(name: &str, stdout: &str) -> (bool, bool) {
    let (mut passed, mut failed) = (false, false);
    let tail = format!("::{name}");
    for line in stdout.lines() {
        let Some((path, state)) = line
            .strip_prefix("test ")
            .and_then(|l| l.rsplit_once(" ... "))
        else {
            continue;
        };
        if path != name && !path.ends_with(&tail) {
            continue;
        }
        passed |= state.starts_with("ok");
        failed |= state.starts_with("FAILED");
    }
    (passed, failed)
}

/// Тест-кандидат: предмет `<bin>::<fn>`, имя функции и файл, где он объявлен.
pub(crate) struct Candidate {
    pub(crate) subject: String,
    pub(crate) name: String,
    pub(crate) path: String,
}

/// Имя бинаря тестов по пути файла: `tests/<bin>.rs` и `tests/<bin>/…` дают
/// `<bin>`, прочие тестовые файлы — своё имя без `.rs`.
pub(crate) fn bin_of(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    let stem = |part: &str| part.strip_suffix(".rs").unwrap_or(part).to_owned();
    match parts.iter().position(|part| *part == "tests") {
        Some(at) if at + 1 < parts.len() => stem(parts[at + 1]),
        _ => stem(parts.last().copied().unwrap_or(path)),
    }
}

/// Функции текста: имя и её блок — строки от объявления до закрывающей скобки
/// с тем же отступом (rustfmt держит этот вид).
fn blocks(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let (_, rest) = split_inline(line);
        let Some(declared) = strip_qualifiers(rest).strip_prefix("fn ") else {
            continue;
        };
        let name: String = declared
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if name.is_empty() {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let single = line.trim_end().ends_with('}');
        let end = if single {
            index
        } else {
            (index + 1..lines.len())
                .find(|&at| {
                    let next = lines[at];
                    next.len() - next.trim_start().len() == indent
                        && next.trim_start().starts_with('}')
                })
                .unwrap_or(lines.len() - 1)
        };
        found.push((name, lines[index..=end].join("\n")));
    }
    found
}

/// Кандидаты коммита: тесты тестовых файлов, добавленные или с изменённым телом.
pub(crate) fn candidates(
    root: &Path,
    parent: &str,
    commit: &str,
) -> Result<Vec<Candidate>, String> {
    let mut found: Vec<Candidate> = Vec::new();
    for (status, path) in changed_test_files(root, parent, commit)? {
        let Some(now) = git::read(root, &["show", &format!("{commit}:{path}")]) else {
            return Err(format!("{path} is not read from the commit"));
        };
        let before = if status == "M" {
            git::read(root, &["show", &format!("{parent}:{path}")]).unwrap_or_default()
        } else {
            String::new()
        };
        let old = blocks(&before);
        for (name, block) in blocks(&now) {
            let unchanged = old.iter().any(|(n, b)| *n == name && *b == block);
            let subject = format!("{}::{name}", bin_of(&path));
            if unchanged || !fn_is_a_test(&now, &name) || found.iter().any(|c| c.subject == subject)
            {
                continue;
            }
            found.push(Candidate {
                subject,
                name,
                path: path.clone(),
            });
        }
    }
    Ok(found)
}

/// Предметы кандидатов через запятую.
pub(crate) fn subjects(found: &[Candidate]) -> String {
    let all: Vec<&str> = found.iter().map(|c| c.subject.as_str()).collect();
    all.join(", ")
}

/// Предметы RedBefore, найденные без указания: кандидатов, красных на родителе,
/// в порядке файлов коммита. Один прогон для всех. Сборка, упавшая целиком (на
/// родителе нет API, которого ждут тесты), красит всех кандидатов — как и при
/// названном тесте. Нет ни одного красного — отказ `red-before-none-found`.
pub(crate) fn detect(repo: &git::Repo, commit: &str, work: &str) -> Result<Vec<String>, RedFail> {
    let parent = parent_of(repo, commit)?;
    let found = candidates(&repo.root, &parent, commit)
        .map_err(|problem| not_run(format!("candidate tests are not read: {problem}")))?;
    let none = |why: String| (code::RED_BEFORE_NONE_FOUND, why);
    if found.is_empty() {
        return Err(none(format!(
            "commit {} adds or changes no test in a test file: there is no test to show red on the parent (the proof is taken from the landing commit or, when it carries no test file, from the nearest earlier commit with the trailer `Dacc-Work: {work}` that adds or changes test files)",
            short(commit)
        )));
    }
    let names: Vec<&str> = found.iter().map(|c| c.name.as_str()).collect();
    let run = run_on_parent(repo, commit, &parent, &names)?;
    let built = run.stdout.lines().any(|line| line.starts_with("running "));
    let red: Vec<String> = found
        .iter()
        .filter(|c| !(built || run.success) || status(&c.name, &run.stdout).1)
        .map(|c| c.subject.clone())
        .collect();
    if red.is_empty() {
        return Err(none(format!(
            "none of the {} tests added or changed by commit {} fails on its parent {}: {}",
            found.len(),
            short(commit),
            short(&run.parent),
            subjects(&found)
        )));
    }
    Ok(red)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bin_follows_the_test_file_path() {
        assert_eq!(bin_of("tests/probe.rs"), "probe");
        assert_eq!(bin_of("crates/x/tests/common/mod.rs"), "common");
        assert_eq!(bin_of("src/a_tests.rs"), "a_tests");
    }

    #[test]
    fn a_block_ends_at_the_closing_brace_of_its_indent() {
        let text = "#[test]\nfn a() {\n    if x {\n        y();\n    }\n}\n\n    #[test]\n    fn b() { z() }\n";
        let found = blocks(text);
        assert_eq!(found[0].0, "a");
        assert_eq!(found[0].1, "fn a() {\n    if x {\n        y();\n    }\n}");
        assert_eq!(found[1].0, "b");
        assert_eq!(found[1].1, "    fn b() { z() }");
    }

    #[test]
    fn only_the_named_test_has_a_status() {
        let out = "test m::probe ... FAILED\ntest probe_two ... ok\n";
        assert_eq!(status("probe", out), (false, true));
        assert_eq!(status("probe_two", out), (true, false));
        assert_eq!(status("other", out), (false, false));
    }
}
