//! `emit all` перепорождает всё порождаемое (работа w-emit-all-regen): те же
//! генераторы, что у `commit` и `work done` (директивы, снимок рабочего
//! пространства, проекции правил, блоки CHANGELOG.md, затем `regen_command`), но
//! по явной просьбе человека сбой шага — отказ с именем шага. `--check` сверяет то
//! же теми же функциями, что шаги калитки, называет все устаревшие файлы разом и
//! не пишет ничего, а чужую команду `regen_command` не запускает.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(
    clippy::missing_assert_message,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::redundant_closure_for_method_calls,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]

mod common;
mod regen_support;

use common::json::parse;
use common::TempRepo;
use regen_support::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Четыре порождаемых файла DACC, которые проект этого сценария завёл.
const FOUR: [&str; 4] = [
    "AGENTS.md",
    "doc/workspace.tsv",
    "dacc.rules",
    "CHANGELOG.md",
];

/// CHANGELOG.md с размеченным блоком выпуска 1.0.0 и пунктами `items`.
fn changelog(items: &str) -> String {
    format!(
        "# Changelog\n\nВступление.\n\n<!-- dacc:upgrade-notes 1.0.0 -->\n{items}<!-- /dacc:upgrade-notes -->\n\nПосле блока.\n"
    )
}

/// Запись `upgrade!` выпуска 1.0.0.
fn upgrade(slug: &str, subject: &str, how: &str) -> String {
    format!(
        "use dacc_core::NonEmptyStr;\n\ndacc_work::upgrade!(\"{slug}\",\n    from: NonEmptyStr::new(\"0.0.1\"),\n    to: NonEmptyStr::new(\"1.0.0\"),\n    subject: NonEmptyStr::new(\"{subject}\"),\n    how: NonEmptyStr::new(\"{how}\"),\n);\n"
    )
}

/// Рабочее пространство из двух членов с правилом, снимком, проекциями,
/// `CHANGELOG.md` и `AGENTS.md` — все свежие и закоммиченные; `regen_command`
/// копирует `source.txt` в `generated.txt`.
fn project(name: &str) -> TempRepo {
    let repo = rules_repo(name);
    repo.write("dacc.toml", "regen_command = \"./gen.sh\"\n");
    repo.executable("gen.sh", "#!/bin/sh\ncp source.txt generated.txt\n");
    repo.write("source.txt", "one\n");
    repo.write("generated.txt", "one\n");
    repo.write(
        "doc/upgrade/u-1-0-0-a.rs",
        &upgrade("u-1-0-0-a", "release", "do it"),
    );
    repo.write("CHANGELOG.md", &changelog("- `release`: do it\n"));
    // AGENTS.md, которого у проекта ещё нет, создаёт сама команда.
    assert_eq!(repo.tool(&["emit", "all"]).code, 0);
    base(&repo);
    repo
}

/// Устарели директивы, снимок, проекции и CHANGELOG.md, и файл `regen_command`.
fn make_everything_stale(repo: &TempRepo) {
    repo.write("AGENTS.md", "# Agent directives\n\nустарело\n");
    repo.write("crates/alpha/build.rs", "fn main() {}\n");
    repo.write("doc/rule/r-file-size.rs", &rule_record(600, &[BIG]));
    repo.write(
        "doc/upgrade/u-1-0-0-b.rs",
        &upgrade("u-1-0-0-b", "added", "later"),
    );
    repo.write("source.txt", "two\n");
}

/// Все файлы рабочего дерева, кроме `.git`, с содержимым.
fn tree_files(repo: &TempRepo) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).expect("каталог") {
            let path = entry.expect("запись каталога").path();
            if path.file_name().is_some_and(|name| name == ".git") {
                continue;
            }
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let relative = path.strip_prefix(root).expect("внутри дерева");
                out.insert(
                    relative.to_string_lossy().into_owned(),
                    fs::read(&path).expect("файл"),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(&repo.root, &repo.root, &mut out);
    out
}

fn read(repo: &TempRepo, relative: &str) -> String {
    fs::read_to_string(repo.path(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

/// `emit all` обновляет всё устаревшее и называет каждый изменённый файл и число
/// неизменённых; после неё `status` не называет ничего устаревшим, `--check`
/// проходит, а повторный запуск ничего не меняет.
#[test]
fn emit_all_refreshes_everything_and_status_is_clean() {
    let repo = project("emit-all-everything");
    make_everything_stale(&repo);
    let run = repo.tool(&["emit", "all"]);
    assert_eq!(run.code, 0, "{}", run.output());
    for path in FOUR.iter().chain(&["generated.txt"]) {
        assert!(
            run.stdout.contains(&format!("regenerated: {path}\n")),
            "{path}: {}",
            run.output()
        );
    }
    assert!(
        run.stdout.contains("emit all: 5 changed, 2 unchanged\n"),
        "{}",
        run.output()
    );
    assert_eq!(read(&repo, "generated.txt"), "two\n");
    assert!(read(&repo, "CHANGELOG.md").contains("- `added`: later\n"));

    let status = repo.tool(&["status"]);
    assert!(status.stdout.contains("stale: none"), "{}", status.output());
    let check = repo.tool(&["emit", "all", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());

    let again = repo.tool(&["emit", "all"]);
    assert_eq!(again.code, 0, "{}", again.output());
    assert!(
        again.stdout.contains("emit all: 0 changed, 6 unchanged\n"),
        "{}",
        again.output()
    );
    assert!(!again.stdout.contains("regenerated:"), "{}", again.output());
}

/// Машинный исход называет каждый изменённый файл в `changed`, а текстовых строк
/// в потоке нет: последняя строка — исход.
#[test]
fn the_json_outcome_names_every_changed_file() {
    let repo = project("emit-all-json");
    make_everything_stale(&repo);
    let run = repo.tool(&["emit", "all", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let json = parse(run.stdout.lines().last().unwrap_or(""));
    assert_eq!(json.get("command").text(), "emit all");
    assert_eq!(json.get("verdict").text(), "OK");
    let changed: Vec<&str> = json
        .get("changed")
        .list()
        .iter()
        .map(|p| p.text())
        .collect();
    for path in FOUR.iter().chain(&["generated.txt"]) {
        assert!(changed.contains(path), "{path} not in {changed:?}");
    }
    assert!(!run.stdout.contains("regenerated:"), "{}", run.output());
}

/// `--check` называет все четыре устаревших файла разом, кодом первого из них,
/// и не пишет ничего: снимок файлов равен, `regen_command` не запускалась.
#[test]
fn check_names_every_stale_file_at_once_and_writes_nothing() {
    let repo = project("emit-all-check-all");
    make_everything_stale(&repo);
    let before = tree_files(&repo);
    let check = repo.tool(&["emit", "all", "--check"]);
    assert_eq!(check.code, 1, "{}", check.output());
    for path in FOUR {
        assert!(check.output().contains(path), "{path}: {}", check.output());
    }
    assert!(
        check.stdout.contains("directives-stale"),
        "{}",
        check.output()
    );
    assert_eq!(tree_files(&repo), before, "--check изменил дерево");
    assert_eq!(read(&repo, "generated.txt"), "one\n");
}

/// Первая строка успеха `--check` сама говорит, что свежо всё порождаемое, и
/// ответ называет, что `regen_command` не запускалась.
#[test]
fn a_fresh_check_says_so_in_the_first_line_and_names_regen_command() {
    let repo = project("emit-all-check-fresh");
    let check = repo.tool(&["emit", "all", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
    assert_eq!(
        check.stdout.lines().next(),
        Some(
            "emit all --check: fresh: AGENTS.md, doc/workspace.tsv, rule projections, CHANGELOG.md"
        ),
        "{}",
        check.output()
    );
    assert!(
        check.stdout.contains("regen_command is not run by --check"),
        "{}",
        check.output()
    );
}

/// Чужая команда может писать файлы, а `--check` не пишет ничего: команда,
/// оставляющая след на диске, следа не оставляет; `emit all` её запускает.
#[test]
fn check_never_runs_regen_command_but_emit_all_does() {
    let repo = TempRepo::new("emit-all-check-trace");
    plan(&repo, false);
    repo.write("dacc.toml", "regen_command = \"./trace.sh\"\n");
    repo.executable("trace.sh", "#!/bin/sh\necho ran > ran.marker\n");
    assert_eq!(repo.tool(&["emit", "all"]).code, 0);
    fs::remove_file(repo.path("ran.marker")).expect("след первого запуска");
    base(&repo);

    let check = repo.tool(&["emit", "all", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
    assert!(
        !repo.path("ran.marker").exists(),
        "--check запустила команду"
    );

    let run = repo.tool(&["emit", "all"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(repo.path("ran.marker").exists());
    assert!(
        run.stdout.contains("regenerated: ran.marker\n"),
        "{}",
        run.output()
    );
}

/// Сбой `regen_command` в явной команде — отказ: шаг и причина названы, код
/// `regen-failed`, а записанное до сбоя остаётся и названо.
#[test]
fn a_failing_regen_command_refuses_and_keeps_what_was_written() {
    let repo = project("emit-all-command-fails");
    repo.executable("gen.sh", "#!/bin/sh\necho boom >&2\nexit 3\n");
    repo.write("AGENTS.md", "# Agent directives\n\nустарело\n");
    let run = repo.tool(&["emit", "all"]);
    assert_eq!(run.code, 1, "{}", run.output());
    for word in [
        "regen_command",
        "exit status: 3",
        "boom",
        "[regen-failed]",
        "fix:",
    ] {
        assert!(run.stdout.contains(word), "{word}: {}", run.output());
    }
    assert!(
        run.stdout.contains("regenerated: AGENTS.md\n"),
        "{}",
        run.output()
    );
    assert!(read(&repo, "AGENTS.md").contains("cargo dacc map"));
    assert!(!run.stdout.contains(" changed, "), "{}", run.output());

    repo.write("AGENTS.md", "# Agent directives\n\nустарело\n");
    let json = repo.tool(&["emit", "all", "--format", "json"]);
    assert_eq!(json.code, 1, "{}", json.output());
    let outcome = parse(json.stdout.lines().last().unwrap_or(""));
    assert_eq!(outcome.get("verdict").text(), "REFUSED");
    assert_eq!(outcome.get("code").text(), "regen-failed");
    let changed: Vec<&str> = outcome
        .get("changed")
        .list()
        .iter()
        .map(|p| p.text())
        .collect();
    assert!(changed.contains(&"AGENTS.md"), "{changed:?}");
}

/// Сбой генератора — тоже отказ с именем шага, а остальные файлы обновлены:
/// CHANGELOG.md с незакрытой меткой не разбирается, директивы и снимок свежи.
#[test]
fn a_failing_generator_refuses_naming_the_step_and_the_rest_is_written() {
    let repo = project("emit-all-generator-fails");
    repo.write(
        "CHANGELOG.md",
        "# Changelog\n\n<!-- dacc:upgrade-notes 1.0.0 -->\nнезакрыт\n",
    );
    repo.write("AGENTS.md", "# Agent directives\n\nустарело\n");
    repo.write("crates/alpha/build.rs", "fn main() {}\n");
    let run = repo.tool(&["emit", "all"]);
    assert_eq!(run.code, 1, "{}", run.output());
    for word in ["changelog", "never closed", "[regen-failed]"] {
        assert!(run.stdout.contains(word), "{word}: {}", run.output());
    }
    for path in ["AGENTS.md", "doc/workspace.tsv"] {
        assert!(
            run.stdout.contains(&format!("regenerated: {path}\n")),
            "{path}: {}",
            run.output()
        );
    }
    assert!(read(&repo, "AGENTS.md").contains("cargo dacc map"));
    assert!(read(&repo, "doc/workspace.tsv").contains("build=yes"));
}

/// Файлы, которых проект не завёл, не создаются, и ответ называет каждый:
/// `AGENTS.md`, как и прежде, создаётся.
#[test]
fn files_the_project_never_had_are_not_created_and_the_answer_names_them() {
    let repo = TempRepo::new("emit-all-absent");
    plan(&repo, false);
    repo.write("tracked.txt", "one\n");
    base(&repo);
    let run = repo.tool(&["emit", "all"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(repo.path("AGENTS.md").is_file());
    for path in ["doc/workspace.tsv", "dacc.rules", "CHANGELOG.md"] {
        assert!(!repo.path(path).exists(), "{path} создан");
    }
    for line in [
        "regenerated: AGENTS.md\n",
        "emit all: 1 changed, 0 unchanged\n",
        "not created: doc/workspace.tsv — the project has none; cargo dacc emit workspace creates it\n",
        "not created: dacc.rules — the project has neither it nor rule records; cargo dacc emit rules creates it\n",
        "not generated: CHANGELOG.md — no marked upgrade-notes block in it; the blocks are written by hand\n",
    ] {
        assert!(run.stdout.contains(line), "{line}: {}", run.output());
    }
    let check = repo.tool(&["emit", "all", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
    assert_eq!(
        check.stdout.lines().next(),
        Some("emit all --check: fresh: AGENTS.md"),
        "{}",
        check.output()
    );
    assert!(
        check
            .stdout
            .contains("not checked: doc/workspace.tsv, rule projections, CHANGELOG.md"),
        "{}",
        check.output()
    );
}

/// `commit` при сбое `regen_command` ведёт себя как прежде: не отказывает сам,
/// пишет причину в stderr и берёт в коммит то, что успели перепорождить.
#[test]
fn commit_ignores_a_failing_regen_command_as_before() {
    let repo = crate_repo(
        "emit-all-commit-command-fails",
        "doctest_floor = \"0\"\nregen_command = \"./fail.sh\"\n",
    );
    repo.executable("fail.sh", "#!/bin/sh\necho boom >&2\nexit 3\n");
    make_snapshot_stale(&repo);
    let run = commit(&repo, &[], &["build.rs"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stderr
            .contains("regen_command failed (exit status: 3): boom"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("regenerated: doc/workspace.tsv"),
        "{}",
        run.output()
    );
    assert_in_head(&repo, "doc/workspace.tsv");
}

/// `commit` при сбое генератора ведёт себя как прежде: сам не отказывает, другие
/// генераторы работают, а негодный блок CHANGELOG.md судит калитка.
#[test]
fn commit_leaves_a_generator_failure_to_the_gate_as_before() {
    let repo = crate_repo("emit-all-commit-generator-fails", "doctest_floor = \"0\"\n");
    repo.write(
        "CHANGELOG.md",
        "# Changelog\n\n<!-- dacc:upgrade-notes 1.0.0 -->\nнезакрыт\n",
    );
    base(&repo);
    make_snapshot_stale(&repo);
    let before = head(&repo);
    let run = commit(&repo, &[], &["build.rs"]);
    assert_eq!(run.code, 4, "{}", run.output());
    assert!(run.stdout.contains("changelog-block"), "{}", run.output());
    assert!(!run.output().contains("regen-failed"), "{}", run.output());
    assert!(
        run.stdout.contains("regenerated: doc/workspace.tsv"),
        "{}",
        run.output()
    );
    assert_eq!(head(&repo), before);
}
