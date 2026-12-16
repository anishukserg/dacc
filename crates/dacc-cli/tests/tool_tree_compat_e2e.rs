//! Инструмент новее дерева на настоящем проекте (ADR-2026-076, работа w-tool-tree-compat):
//! образец `examples/frozen-registry` — реестр прежней формы, которому больше всех предстоит
//! быть старше инструмента, — копируется во временный проект вне рабочего пространства DACC.
//! Крейты DACC подменены путевой заменой `[patch.crates-io]`, как в `init_e2e`, сеть не нужна;
//! закрепление `dacc-work` в `Cargo.lock` — версия этих крейтов, то есть версия инструмента.
//! Версию инструмента подменяет `DACC_TEST_TOOL_VERSION` (только в отладочной сборке, а тесты
//! запускают отладочный бинарь): инструмент на минор новее закрепления.
//!
//! Закреплённая сборка здесь настоящая: `cargo build --locked` реестра читает `workspace.tsv`,
//! `dacc.rules` и `dacc.allow` (`dacc-scan`, `check_crate!`), и это команда проекта в калитке
//! (`gate_command`). Порождённые файлы проекта выглядят так, как их оставил бы выпуск
//! закрепления: каждый отличается от того, что породил бы инструмент (строка комментария,
//! другой заголовок), но закреплённой сборкой читается. Инструмент новее дерева обязан их
//! не тронуть, и тест сравнивает содержимое до и после.
//!
//! Что в образце заменено: журнал `journal.toml` образца хранит выдуманные коммиты, а записи
//! `level` требуют приземлённой работы; калитка отказала бы им в любом дереве, и копия их не
//! несёт. Журнал растёт из работ, которые приземляет сам тест.
//!
//! Чего тест не доказывает: что форма порождённого файла изменилась между выпусками (это
//! проверено порчей генератора, см. отчёт работы), и сборку на других тулчейнах.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 10 мест на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 7 мест на 2026-12-15")]

mod common;
mod init_support;

use common::frozen::REGISTRY;
use common::{Run, TempRepo};
use init_support::*;
use std::collections::BTreeMap;
use std::fs;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Порождаемые файлы проекта и то, что с ними делает «выпуск закрепления».
const GENERATED: [&str; 5] = [
    "AGENTS.md",
    "examples/frozen-registry/workspace.tsv",
    "dacc.rules",
    "examples/frozen-registry/dacc.allow",
    "CHANGELOG.md",
];

/// Реестр проекта и путь записей работы в нём.
const REGISTRY_DIR: &str = "examples/frozen-registry";

/// Блок CHANGELOG.md: пустой, чтобы порождение его заполнило.
const CHANGELOG: &str =
    "# Changelog\n\n## 1.1.0\n\n<!-- dacc:upgrade-notes 1.1.0 -->\n<!-- /dacc:upgrade-notes -->\n";

/// Строка, которую читатели порождённых файлов пропускают и которой нет в выводе генератора.
const KEPT: &str = "# kept by the pinned release\n";

/// Версия инструмента на минор новее закрепления.
fn newer() -> String {
    let (major, minor, _) = dacc_version();
    format!("{major}.{}.0", minor + 1)
}

/// Версия инструмента старше закрепления в пределах major: дерево новее инструмента.
fn older() -> String {
    format!("{}.0.0", dacc_version().0)
}

/// Другой major.
fn other_major() -> String {
    format!("{}.0.0", dacc_version().0 + 1)
}

fn dacc_version() -> (u64, u64, u64) {
    let mut parts = VERSION
        .split('.')
        .map(|part| part.parse::<u64>().expect("число"));
    (
        parts.next().expect("major"),
        parts.next().expect("minor"),
        parts.next().expect("patch"),
    )
}

fn ok(run: &Run, what: &str) {
    assert_eq!(run.code, 0, "{what}:\n{}", run.output());
}

/// Строки вывода, начинающиеся с `prefix`.
fn lines_with<'a>(run: &'a Run, prefix: &str) -> Vec<&'a str> {
    run.stdout
        .lines()
        .filter(|line| line.starts_with(prefix))
        .collect()
}

/// Проект: образец как реестр, `Cargo.lock` с версией крейтов DACC, хуки, порождённые файлы
/// «выпуска закрепления» и один коммит.
fn project(name: &str) -> (TempRepo, String) {
    let repo = TempRepo::outside_the_workspace(name);
    let registry = repo.path(REGISTRY_DIR);
    REGISTRY.copy(&registry);
    fs::remove_file(registry.join("journal.toml")).expect("журнал образца");
    fs::remove_dir_all(registry.join("level")).expect("записи level образца");
    repo.write(
        "Cargo.toml",
        &format!("{}{}", REGISTRY.root_manifest(), patch_table()),
    );
    // Команда проекта в калитке — настоящая сборка закреплённого реестра. Образец не несёт
    // атак, пол ноль.
    repo.write(
        "dacc.toml",
        &format!("doc = \"{REGISTRY_DIR}\"\ndoctest_floor = \"0\"\ngate_command = \"cargo build --locked --offline\"\n"),
    );
    repo.write(".gitignore", "/target\n");
    repo.write("CHANGELOG.md", CHANGELOG);
    for file in ["rust-toolchain.toml", "deny.toml"] {
        fs::copy(repo_root().join(file), repo.path(file)).expect("файл проекта");
    }
    let path = path_with_tool(&repo);
    let lock = shell(&repo, "cargo generate-lockfile --offline", &path);
    ok(&lock, "cargo generate-lockfile");
    assert_eq!(
        locked_dacc_work(&repo).as_deref(),
        Some(VERSION),
        "закрепление — версия крейтов DACC"
    );
    ok(&shell(&repo, "cargo dacc emit all", &path), "emit all");
    ok(
        &shell(&repo, "cargo dacc hooks install", &path),
        "hooks install",
    );
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "the project"]);

    // Файлы, какими их оставил выпуск закрепления: инструмент выпуска закрепления
    // перепорождает каждый, а закреплённая сборка читает.
    let agents = fs::read_to_string(repo.path("AGENTS.md")).expect("AGENTS.md");
    repo.write(
        "AGENTS.md",
        &agents.replacen(
            "# Agent directives",
            "# Agent directives (the pinned release)",
            1,
        ),
    );
    for file in [
        "examples/frozen-registry/workspace.tsv",
        "dacc.rules",
        "examples/frozen-registry/dacc.allow",
    ] {
        let text = fs::read_to_string(repo.path(file)).expect("порождённый файл");
        repo.write(file, &format!("{text}{KEPT}"));
    }
    let notes = fs::read_to_string(repo.path("CHANGELOG.md")).expect("CHANGELOG.md");
    assert!(notes.contains("Образец записей"), "{notes}");
    repo.write(
        "CHANGELOG.md",
        &notes.replacen("Образец записей", "Sample of records", 1),
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "the files of the pinned release",
    ]);
    (repo, path)
}

/// Содержимое порождаемых файлов проекта.
fn generated(repo: &TempRepo) -> BTreeMap<&'static str, String> {
    GENERATED
        .iter()
        .map(|file| (*file, read(repo, file)))
        .collect()
}

/// Настоящая сборка закреплённого реестра.
fn build(repo: &TempRepo, path: &str, what: &str) {
    ok(
        &shell(repo, "cargo build --locked --offline", path),
        &format!("cargo build ({what})"),
    );
}

/// Новая работа радиуса local в образце.
fn new_work(repo: &TempRepo, path: &str, slug: &str) -> String {
    let created = shell(
        repo,
        &format!("cargo dacc work new {slug} --slice s-frozen-open --title Probe --outcome 'The probe lands.' --taxon core --radius local --origin decision --adr adr-2026-001"),
        path,
    );
    ok(&created, &format!("work new {slug}"));
    format!("{REGISTRY_DIR}/work/{slug}.rs {REGISTRY_DIR}/work-new.tsv")
}

/// Контроль: под инструментом закрепления те же файлы устарели, и это видно.
fn control_shows_stale(repo: &TempRepo, path: &str) {
    let control = shell(repo, "cargo dacc status", path);
    ok(&control, "status под инструментом закрепления");
    assert!(
        control
            .stdout
            .contains("AGENTS.md is stale: cargo dacc emit all"),
        "{}",
        control.output()
    );
    assert!(
        control
            .stdout
            .contains("examples/frozen-registry/workspace.tsv is stale"),
        "{}",
        control.output()
    );
}

/// Шаг 1. status: файлы не названы устаревшими, `emit` не советуется, строка называет обе версии.
fn status_leaves_files_to_the_pin(repo: &TempRepo, path: &str, with_tool: &str, tool: &str) {
    let status = shell(repo, &format!("{with_tool}cargo dacc status"), path);
    ok(&status, "status");
    assert_eq!(status.verdict(), "STATUS OK (clean)", "{}", status.output());
    assert!(status.stdout.contains("stale: none"), "{}", status.output());
    assert!(!status.stdout.contains("emit"), "{}", status.output());
    let line = lines_with(&status, "generated:");
    assert_eq!(line.len(), 1, "{}", status.output());
    assert!(
        line.first().is_some_and(|text| {
            text.contains(&format!("pinned version {VERSION}"))
                && text.contains(&format!("the tool is {tool}"))
        }),
        "{}",
        line.join("\n")
    );
}

/// Шаг 2. gate: проходит; шаги свежести названы незапущенными с причиной.
fn gate_passes_with_fresh_steps_not_run(repo: &TempRepo, path: &str, with_tool: &str) {
    let gate = shell(repo, &format!("{with_tool}cargo dacc gate"), path);
    ok(&gate, "gate");
    assert!(gate.verdict().starts_with("GATE OK ("), "{}", gate.output());
    for step in ["directives", "workspace", "rules projections", "changelog"] {
        let line = lines_with(&gate, &format!("{step}:"));
        assert_eq!(line.len(), 1, "{step}: {}", gate.output());
        assert!(
            line.first().is_some_and(|text| {
                text.contains(&format!("pinned version {VERSION}")) && text.contains("step not run")
            }),
            "{}",
            line.join("\n")
        );
        assert!(gate.verdict().contains(step), "{step}: {}", gate.output());
    }
    assert!(!gate.output().contains("stale"), "{}", gate.output());
}

/// Шаг 3. work done: приземление работы; перепорождения нет, названо одной строкой.
fn work_done_does_not_regenerate(repo: &TempRepo, path: &str, with_tool: &str) {
    let paths = new_work(repo, path, "w-compat-first");
    let done = shell(
        repo,
        &format!("{with_tool}DACC_EXECUTOR=a-frozen-human cargo dacc work done w-compat-first -m '[CHORE](core): the first probe work' -- {paths}"),
        path,
    );
    ok(&done, "work done");
    assert!(
        done.verdict().starts_with("COMMIT OK "),
        "{}",
        done.output()
    );
    assert_eq!(
        lines_with(&done, "not regenerated:").len(),
        1,
        "{}",
        done.output()
    );
    assert!(
        lines_with(&done, "regenerated:").is_empty(),
        "{}",
        done.output()
    );
    let landed = repo.git(&["show", "--name-only", "--format=", "HEAD"]);
    for file in GENERATED {
        assert!(
            !landed.lines().any(|path| path == file),
            "{file} в коммите:\n{landed}"
        );
    }
}

/// Шаг 4. commit: обычный коммит через хук проходит калитку той же версии.
fn commit_passes_the_gate(repo: &TempRepo, path: &str, with_tool: &str) {
    repo.write("NOTES.md", "notes\n");
    let commit = shell(
        repo,
        &format!("{with_tool}cargo dacc commit -m '[CHORE](core): notes' -m 'Dacc-Work: w-compat-first' -- NOTES.md"),
        path,
    );
    ok(&commit, "commit");
    assert!(
        commit.verdict().starts_with("COMMIT OK "),
        "{}",
        commit.output()
    );
    assert_eq!(
        lines_with(&commit, "not regenerated:").len(),
        1,
        "{}",
        commit.output()
    );
    assert_eq!(
        repo.git(&["show", "--name-only", "--format=", "HEAD"])
            .trim(),
        "NOTES.md",
        "в коммит попал не только NOTES.md"
    );
}

/// Шаг 5. emit: все виды отказывают новым кодом, `--check` не судит и отвечает успехом.
fn emit_refuses_by_pin(repo: &TempRepo, path: &str, with_tool: &str) {
    for kind in ["all", "workspace", "rules", "changelog"] {
        let refused = shell(repo, &format!("{with_tool}cargo dacc emit {kind}"), path);
        assert_eq!(refused.code, 1, "emit {kind}: {}", refused.output());
        assert!(
            refused.verdict().ends_with("[generated-by-pin]"),
            "{}",
            refused.output()
        );
        let check = shell(
            repo,
            &format!("{with_tool}cargo dacc emit {kind} --check"),
            path,
        );
        ok(&check, &format!("emit {kind} --check"));
        assert!(check.stdout.contains("not judged"), "{}", check.output());
    }
}

/// Шаг 6. Закреплённая сборка по-прежнему собирает реестр, порождённые файлы не изменились ни
/// на байт и рабочее дерево чисто. Сборка идёт первой: если бы инструмент переписал файл в
/// форме, которой закреплённая сборка не читает, отказала бы она, и отказ был бы настоящим.
fn pinned_build_and_files_unchanged(
    repo: &TempRepo,
    path: &str,
    before: &BTreeMap<&'static str, String>,
) {
    build(repo, path, "после команд инструмента новее дерева");
    assert_eq!(&generated(repo), before, "порождённые файлы изменились");
    assert_eq!(
        repo.git(&["status", "--porcelain"]),
        "",
        "рабочее дерево не чисто"
    );
    let state = shell(repo, "cargo dacc work state w-compat-first", path);
    assert!(state.stdout.contains("landed"), "{}", state.output());
}

/// Шаг 7. Без подмены версии всё как прежде: файлы устарели, `emit all` их порождает, калитка
/// судит их свежесть и проходит.
fn without_override_emit_all_regenerates(
    repo: &TempRepo,
    path: &str,
    before: &BTreeMap<&'static str, String>,
) {
    let drifted = shell(repo, "cargo dacc status", path);
    assert!(
        drifted.stdout.contains("AGENTS.md is stale"),
        "{}",
        drifted.output()
    );
    assert!(
        drifted.stdout.contains("next: cargo dacc emit"),
        "{}",
        drifted.output()
    );
    let refused = shell(repo, "cargo dacc gate", path);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.verdict().contains("directives-stale"),
        "{}",
        refused.output()
    );
    ok(&shell(repo, "cargo dacc emit all", path), "emit all");
    assert_ne!(&generated(repo), before, "emit all не породил файлы заново");
    let fresh = shell(repo, "cargo dacc gate", path);
    ok(&fresh, "gate после emit all");
    assert!(
        fresh.verdict().starts_with("GATE OK ("),
        "{}",
        fresh.output()
    );
    assert!(
        !fresh.verdict().contains("directives"),
        "шаг directives судит: {}",
        fresh.output()
    );
    build(repo, path, "после emit all");
}

/// Шаг 8. Дерево, с которым инструмент работать не умеет: инструмент старше дерева и другой
/// major отказывают калитке и `work done` кодом tool-version-drift.
fn unsupported_tools_refuse(repo: &TempRepo, path: &str) {
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "the files of the tool"]);
    let paths = new_work(repo, path, "w-compat-second");
    for tool in [older(), other_major()] {
        let with = format!("DACC_TEST_TOOL_VERSION={tool} ");
        let gate = shell(repo, &format!("{with}cargo dacc gate"), path);
        assert_eq!(gate.code, 2, "tool {tool}: {}", gate.output());
        assert!(
            gate.verdict().ends_with("[tool-version-drift]"),
            "{}",
            gate.output()
        );
        assert!(
            gate.output().contains(&format!("the tool runs {tool}")),
            "{}",
            gate.output()
        );
        let done = shell(
            repo,
            &format!("{with}DACC_EXECUTOR=a-frozen-human cargo dacc work done w-compat-second -m '[CHORE](core): the second probe work' -- {paths}"),
            path,
        );
        assert_eq!(done.code, 1, "tool {tool}: {}", done.output());
        assert!(
            // Код отказа, а не слово в тексте: полный ярус, дошедший до сверки, ответил бы
            // `full-tier-failed` с тем же текстом внутри.
            done.verdict().ends_with("[tool-version-drift]"),
            "{}",
            done.output()
        );
        let state = shell(repo, "cargo dacc work state w-compat-second", path);
        assert!(!state.stdout.contains("landed"), "{}", state.output());
    }
}

#[test]
fn a_tool_newer_than_the_tree_works_and_leaves_the_generated_files_to_the_pin() {
    let (repo, path) = project("tool-tree-compat");
    let tool = newer();
    let with_tool = format!("DACC_TEST_TOOL_VERSION={tool} ");
    let before = generated(&repo);

    // Образец собирается закреплённой сборкой, а порождённые файлы читаются ею: комментарий и
    // заголовок прежнего выпуска ей не мешают.
    build(&repo, &path, "до всего");
    control_shows_stale(&repo, &path);
    status_leaves_files_to_the_pin(&repo, &path, &with_tool, &tool);
    gate_passes_with_fresh_steps_not_run(&repo, &path, &with_tool);
    work_done_does_not_regenerate(&repo, &path, &with_tool);
    commit_passes_the_gate(&repo, &path, &with_tool);
    emit_refuses_by_pin(&repo, &path, &with_tool);
    pinned_build_and_files_unchanged(&repo, &path, &before);
    without_override_emit_all_regenerates(&repo, &path, &before);
    unsupported_tools_refuse(&repo, &path);
}
