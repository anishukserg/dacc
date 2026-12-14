//! Политика зависимостей вершины для проверки до push (решение 13): cargo-deny
//! по свежей базе уязвимостей на выгруженном дереве вершины. Свежая база — сеть
//! на чтение, поэтому шаг принадлежит `push-check`, а не хуку pre-push.

use crate::{gate, git, layout};
use std::fs;
use std::process::Stdio;

/// Строк cargo-deny, которые проверка показывает при отказе.
const DENY_LINES: usize = 20;

/// Зависимости вершины `sha`: проверяется то, что публикуется, а не рабочее
/// дерево. `Ok(Some(..))` — шаг не нужен и сказано почему, `Ok(None)` — прошёл,
/// `Err` — строки отказа.
pub(super) fn dependencies(repo: &git::Repo, sha: &str) -> Result<Option<String>, Vec<String>> {
    let short =
        git::read(&repo.root, &["rev-parse", "--short", sha]).unwrap_or_else(|| sha.to_owned());
    let in_commit =
        |path: &str| git::succeeds(&repo.root, &["cat-file", "-e", &format!("{sha}:{path}")]);
    if !in_commit(layout::MANIFEST) {
        return Ok(Some(format!(
            "no Cargo.toml in {short} — dependencies were not checked"
        )));
    }
    if !in_commit(layout::DENY_POLICY) {
        return Err(vec![format!(
            "no deny.toml in {short} — no dependency policy is set (decision 13)"
        )]);
    }
    if !gate::installed("cargo-deny") {
        return Err(vec![
            "cargo-deny is not installed — cargo install cargo-deny --locked".to_owned(),
        ]);
    }
    // Замок выгрузки держится до конца проверки: cargo-deny читает выгруженное
    // дерево (работа w-gate-export-lock).
    let export = gate::ExportLock::acquire(repo)
        .map_err(|problem| vec![format!("tree {short} not exported: {problem}")])?;
    let tree = repo.git_dir.join(layout::PUSH_TREE);
    crate::hooks::export_commit(repo, sha, &tree, &export)
        .map_err(|problem| vec![format!("tree {short} not exported: {problem}")])?;
    let log = repo.git_dir.join(layout::PUSH_DENY_LOG);
    let mut deny = gate::cargo_command(&tree, &repo.root.join(layout::GATE_TARGET));
    deny.args([
        "deny",
        "--manifest-path",
        layout::MANIFEST,
        "--config",
        layout::DENY_POLICY,
        "--locked",
        "check",
    ]);
    let passed = fs::File::create(&log)
        .and_then(|out| Ok((out.try_clone()?, out)))
        .and_then(|(err, out)| deny.stdin(Stdio::null()).stdout(out).stderr(err).status())
        .is_ok_and(|status| status.success());
    if passed {
        return Ok(None);
    }
    let text = gate::read_lossy(&log);
    let mut lines: Vec<String> = text
        .lines()
        .filter(|line| line.starts_with("error") || line.starts_with("bug"))
        .take(DENY_LINES)
        .map(str::to_owned)
        .collect();
    lines.extend(text.lines().last().map(str::to_owned));
    lines.push(format!(
        "dependencies of {short} did not pass cargo-deny, full output: {}",
        log.display()
    ));
    Err(lines)
}
