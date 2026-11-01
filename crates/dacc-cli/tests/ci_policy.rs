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

/// Инструменты калитки ставятся из выпущенного архива (решение 18): cargo-deny
/// по решению 13, cargo-nextest по решению 74 (работа w-gate-nextest). Версия и
/// сумма — две строки env, смена их — одним коммитом; сумма сверяется
/// `sha256sum --check --strict`; файл ложится в `$HOME/.cargo/bin`. Установка
/// стоит раньше всех шагов, что зовут инструмент: nextest нужен и независимым
/// тестам, потому что пробные проекты тестов крейта гоняют вложенную калитку.
#[test]
fn gate_tools_are_pinned_checksummed_and_installed_before_their_users() {
    let gate = workflows()
        .into_iter()
        .find(|(name, _)| name == "gate.yml")
        .expect("gate.yml есть")
        .1;
    let code: Vec<&str> = code_lines(&gate).collect();
    let first = |needle: &str| code.iter().position(|line| line.contains(needle));
    let mut problems = Vec::new();
    for (prefix, program, users) in [
        ("CARGO_DENY", "cargo-deny", &["-- gate"][..]),
        (
            "CARGO_NEXTEST",
            "cargo-nextest",
            &["cargo test --workspace", "-- gate"][..],
        ),
    ] {
        let value = |key: &str| {
            code.iter().find_map(|line| {
                let rest = line.trim_start().strip_prefix(key)?;
                rest.trim()
                    .strip_prefix(':')?
                    .trim()
                    .strip_prefix('"')?
                    .strip_suffix('"')
            })
        };
        match value(&format!("{prefix}_VERSION")) {
            Some(version)
                if !version.is_empty()
                    && version.chars().all(|c| c.is_ascii_digit() || c == '.') => {}
            other => problems.push(format!("{program}: версия не закреплена в env: {other:?}")),
        }
        match value(&format!("{prefix}_SHA256")) {
            Some(sum) if sum.len() == 64 && sum.chars().all(|c| c.is_ascii_hexdigit()) => {}
            other => problems.push(format!("{program}: сумма не закреплена в env: {other:?}")),
        }
        let checked = code.iter().any(|line| {
            line.contains(&format!("${prefix}_SHA256"))
                && line.contains("sha256sum --check --strict")
        });
        if !checked {
            problems.push(format!(
                "{program}: сумма архива не сверяется sha256sum --check --strict"
            ));
        }
        let target = format!("\"$HOME/.cargo/bin/{program}\"");
        let Some(installed) = code
            .iter()
            .position(|line| line.contains("install -m 0755") && line.contains(&target))
        else {
            problems.push(format!("{program}: не установлен в $HOME/.cargo/bin"));
            continue;
        };
        for user in users {
            match first(user) {
                Some(at) if installed < at => {}
                _ => problems.push(format!("{program}: установка не раньше шага `{user}`")),
            }
        }
    }
    assert!(
        problems.is_empty(),
        "инструменты калитки в CI:\n{}",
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
