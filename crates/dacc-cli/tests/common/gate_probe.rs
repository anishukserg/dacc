//! Пробные крейты для сценариев шага тестов калитки (решение 74, работа
//! w-gate-nextest): общие помощники файлов `gate_nextest*.rs`.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 6 мест на 2026-12-15")]

use super::json::{parse, Json};
use super::{minimal_crate_files, Run, TempRepo};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Проходящий тест и падающий.
pub const TWO: &str =
    "#[test]\nfn fine() {}\n\n#[test]\nfn boom() {\n    panic!(\"must be seen\");\n}\n";

/// Пробный крейт для сценария на настоящем `cargo-nextest`: без него сценарий
/// отказывает одной строкой с именем инструмента (`require_tool`).
pub fn probe_real(name: &str, manifest: &str, files: &[(&str, &str)], nextest: &str) -> TempRepo {
    super::tools::require_tool("cargo-nextest");
    probe(name, manifest, files, nextest)
}

/// Пробный крейт: файлы `files` поверх минимального, настройка nextest, если
/// она не пуста. `manifest` дописывается к `Cargo.toml`.
pub fn probe(name: &str, manifest: &str, files: &[(&str, &str)], nextest: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in minimal_crate_files() {
        if path == "Cargo.toml" {
            repo.write(path, &format!("{text}{manifest}"));
        } else {
            repo.write(path, text);
        }
    }
    for (path, text) in files {
        repo.write(path, text);
    }
    if !nextest.is_empty() {
        repo.write(".config/nextest.toml", nextest);
    }
    repo
}

/// Файл в рабочем дереве с временем изменения в начале эпохи: запись старше любого окна чистки
/// (работа w-build-dir-sweep).
pub fn ancient(repo: &TempRepo, relative: &str) {
    repo.write(relative, "x");
    fs::File::open(repo.path(relative))
        .and_then(|file| file.set_modified(std::time::UNIX_EPOCH))
        .expect("время не выставлено");
}

/// Слова отказов сверки целей `harness = false`, что стоит до запуска nextest (работа
/// w-nextest-harness-silent): отказ тестов их не несёт.
const TARGET_CHECK_WORDS: [&str; 3] = [
    "harness_false_targets",
    "harness = false",
    "workspace is unreadable",
];

/// Калитка отказала на шаге тестов самим nextest: вердикт не от сверки целей `harness = false`.
/// Отказ сверки этот помощник не принимает: тест, что ждёт его, зовёт
/// [`refused_by_the_target_check`].
pub fn refused_at_the_test_step(run: &Run) {
    refused_at_the_step(run);
    for word in TARGET_CHECK_WORDS {
        assert!(
            !run.verdict().contains(word),
            "отказ сверки целей, не тестов ({word}): {}",
            run.output()
        );
    }
}

/// Калитка отказала на шаге тестов сверкой целей `harness = false` до запуска nextest.
pub fn refused_by_the_target_check(run: &Run) {
    refused_at_the_step(run);
    assert!(
        TARGET_CHECK_WORDS
            .iter()
            .any(|word| run.verdict().contains(word)),
        "{}",
        run.output()
    );
}

fn refused_at_the_step(run: &Run) {
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: cargo nextest run --all-targets"),
        "{}",
        run.output()
    );
}

/// Пробный крейт на настоящем `cargo-nextest` с `dacc.toml` из `config` (пол атак — нуль, как у
/// пробы): общий вид дерева сценариев `gate_nextest_targets` и `gate_tests_floor`.
pub fn probe_with_config(
    name: &str,
    manifest: &str,
    files: &[(&str, &str)],
    config: &str,
) -> TempRepo {
    let repo = probe_real(name, manifest, files, "");
    repo.write("dacc.toml", &format!("doctest_floor = \"0\"\n{config}"));
    repo
}

/// Подставной `cargo-nextest` отвечает на `--version`, как установленный.
pub const FAKE_NEXTEST: &str = "#!/bin/sh\necho 'cargo-nextest 0.0.0'\n";

/// Подставной `cargo` для калитки: `text` с ответом на `cargo metadata` перед ним. Шаг тестов
/// читает метаданные рабочего пространства (цели `harness = false`, работа
/// w-nextest-harness-silent) и отказывает, когда `cargo metadata` ответил не JSON.
pub fn fake_cargo(path: &Path, text: &str) {
    let body = text.strip_prefix("#!/bin/sh\n").unwrap_or(text);
    script(
        path,
        &format!(
            "#!/bin/sh\nif [ \"$1\" = metadata ]; then\n    echo '{{\"packages\":[]}}'\n    exit 0\nfi\n{body}"
        ),
    );
}

pub fn script(path: &Path, text: &str) {
    fs::write(path, text).expect("скрипт подмены");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("права подмены");
}

/// Подставной `cargo`: пишет аргументы запуска `nextest` в `CALL_LOG` и отказывает на нём.
const FAKE_CARGO_LOGGING_NEXTEST: &str = "#!/bin/sh\nif [ \"$1\" = nextest ]; then\n    printf '%s\\n' \"$*\" >> \"$CALL_LOG\"\n    exit 1\nfi\nexit 0\n";

/// Слова строки запуска `nextest` после пути манифеста: охват и флаги шага.
pub fn words_after_manifest(line: &str) -> Vec<String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let at = words
        .iter()
        .position(|word| *word == "--manifest-path")
        .expect("манифест назван");
    words
        .iter()
        .skip(at)
        .skip(2)
        .map(|word| (*word).to_owned())
        .collect()
}

/// Слова `cargo nextest run`, которые видит подставной `cargo` на калитке с аргументами `args`
/// над пробой с настройкой `config` (`dacc.toml`); калитка отказывает на шаге тестов.
pub fn gate_nextest_words(name: &str, config: &str, args: &[&str]) -> Vec<String> {
    let repo = probe(name, "", &[], "");
    repo.write("dacc.toml", config);
    let bin = repo.beside("bin");
    fs::create_dir_all(&bin).expect("каталог подмены");
    fake_cargo(&bin.join("cargo"), FAKE_CARGO_LOGGING_NEXTEST);
    script(&bin.join("cargo-nextest"), FAKE_NEXTEST);
    let calls = repo.outside("calls.log", "");
    let path = repo.path_with(&bin);
    let log = calls.display().to_string();
    let run = repo.tool_env(args, &[("PATH", &path), ("CALL_LOG", &log)]);
    refused_at_the_test_step(&run);
    let calls = fs::read_to_string(&calls).expect("журнал запусков");
    words_after_manifest(calls.lines().next().expect("nextest не запускался"))
}

/// Машинный вердикт прогона: строка JSON калитки.
pub fn json_verdict(run: &Run) -> Json {
    let line = run
        .stdout
        .lines()
        .find(|line| line.starts_with("{\"ok\""))
        .expect("в выводе нет строки вердикта");
    parse(line)
}
