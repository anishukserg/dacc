//! Политика workflow-файлов (работы w-ci-hardening и w-ci-removal, решения 18
//! и 83): CI на GitHub нет, остался pages.yml — доставка сайта. Его задания не
//! глушат сбои, а действия и внешние инструменты закреплены. Тест читает
//! workflow-файлы репозитория как текст: правило держится исполнителем, а не
//! памятью ревью.
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use std::fs;
use std::path::{Path, PathBuf};

/// Файлы workflow каталога: GitHub читает и `.yml`, и `.yaml`, политика — оба.
fn workflow_paths(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .expect("каталог .github/workflows")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext == "yml" || ext == "yaml")
        })
        .collect();
    files.sort();
    files
}

fn workflows() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let files = workflow_paths(&dir);
    assert!(!files.is_empty(), "ни одного workflow — проверять нечего");
    files
        .into_iter()
        .map(|path| {
            let name = path
                .file_name()
                .expect("у workflow есть имя файла")
                .to_string_lossy()
                .into_owned();
            (name, fs::read_to_string(&path).expect("workflow читается"))
        })
        .collect()
}

/// Читатель видит `x.yaml` так же, как `x.yml`: иначе workflow с таким
/// расширением прошёл бы мимо всех политик ниже.
#[test]
fn workflow_reader_sees_yaml_and_yml() {
    let dir = std::env::temp_dir().join(format!("dacc-ci-policy-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("временный каталог");
    for name in ["a.yml", "b.yaml", "c.txt"] {
        fs::write(dir.join(name), "name: x\n").expect("файл записан");
    }
    let names: Vec<String> = workflow_paths(&dir)
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    fs::remove_dir_all(&dir).expect("каталог убран");
    assert_eq!(names, ["a.yml", "b.yaml"]);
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
    assert!(
        problems.is_empty(),
        "политика workflow нарушена:\n{}",
        problems.join("\n")
    );
}

/// Проверки не живут в workflow (решение 83): остался только pages.yml, доставка
/// сайта; список проверочных шагов один — шаги калитки.
#[test]
fn only_the_site_delivery_workflow_remains() {
    let names: Vec<String> = workflows().into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        ["pages.yml"],
        "workflow с проверками снят решением 83"
    );
}

/// Покрытие считается своими силами (работы w-coverage-badge и w-ci-removal): ни
/// загрузчика codecov, ни секрета внешнего сервиса в исполняемых строках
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
        "внешний сервис покрытия в workflow:\n{}",
        problems.join("\n")
    );
}
