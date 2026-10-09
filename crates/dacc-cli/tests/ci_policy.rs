//! Политика CI (работа w-ci-hardening, решение 18): CI проверяет изменение
//! независимо от кода калитки в проверяемом дереве, информационные задания не
//! глушат сбои, а внешние инструменты закреплены. Тест читает workflow-файлы
//! репозитория как текст: правило держится исполнителем, а не памятью ревью.

use std::fs;
use std::path::{Path, PathBuf};

fn workflows() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("каталог .github/workflows")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yml"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "ни одного workflow — проверять нечего");
    files
        .into_iter()
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, fs::read_to_string(&path).expect("workflow читается"))
        })
        .collect()
}

/// Строки без комментариев YAML: правило касается исполняемого, а не прозы.
fn code_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim_end)
        .filter(|line| !line.trim_start().starts_with('#'))
}

#[test]
fn ci_workflows_neither_trust_nor_silence_themselves() {
    let mut problems = Vec::new();
    for (name, text) in workflows() {
        for line in code_lines(&text) {
            let body = line.trim_start();
            if let Some(action) = body
                .strip_prefix("uses:")
                .or_else(|| body.strip_prefix("- uses:"))
            {
                let reference = action.trim().split('#').next().unwrap_or("").trim();
                let pin = reference.rsplit('@').next().unwrap_or("");
                if pin.len() != 40 || !pin.chars().all(|c| c.is_ascii_hexdigit()) {
                    problems.push(format!("{name}: действие не закреплено хэшем: {reference}"));
                }
            }
            if body.contains("|| true") {
                problems.push(format!("{name}: сбой заглушён: {body}"));
            }
            if body.contains("cargo install") && !body.contains("--version") {
                problems.push(format!("{name}: инструмент без версии: {body}"));
            }
            if body.contains("/latest/") {
                problems.push(format!("{name}: загрузка без закреплённой версии: {body}"));
            }
        }
        // Права уровня workflow — только чтение: запись выдаётся работе,
        // которой она нужна, а не всем работам файла.
        let mut top = false;
        for line in text.lines() {
            if line.starts_with("permissions:") {
                top = true;
                continue;
            }
            if top {
                if !line.starts_with(' ') {
                    top = false;
                } else if line.contains("write") {
                    problems.push(format!("{name}: право записи на уровне workflow: {line}"));
                }
            }
        }
    }
    let gate = workflows()
        .into_iter()
        .find(|(name, _)| name == "gate.yml")
        .expect("gate.yml есть")
        .1;
    let independent = gate.find("cargo test --workspace");
    let tool = gate.find("-- gate");
    match (independent, tool) {
        (Some(test), Some(tool)) if test < tool => {}
        _ => problems.push(
            "gate.yml: нет cargo test --workspace до калитки — изменение судит калитка своего же дерева"
                .to_owned(),
        ),
    }
    assert!(
        problems.is_empty(),
        "политика CI нарушена:\n{}",
        problems.join("\n")
    );
}

/// Покрытие считается и публикуется своими силами (работа w-coverage-badge):
/// ни загрузчика codecov, ни секрета внешнего сервиса в исполняемых строках
/// workflow нет.
#[test]
fn ci_workflows_do_not_depend_on_codecov() {
    let mut problems = Vec::new();
    for (name, text) in workflows() {
        for line in code_lines(&text) {
            if line.to_ascii_lowercase().contains("codecov") {
                problems.push(format!("{name}: ссылка на codecov: {}", line.trim()));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "внешний сервис покрытия в CI:\n{}",
        problems.join("\n")
    );
}
