//! Порождённое порождается само (ADR-2026-063, работа w-derived-autoemit):
//! `commit` и `work done` перепорождают устаревшие AGENTS.md, снимок
//! рабочего пространства, проекции правил и файлы команды проекта
//! (`regen_command`), включают изменённые в коммит и называют их строкой
//! `regenerated: <путь>`. Пол атак поднимается до числа прошедших, если это
//! единственный отказ. Калитка остаётся строгим судьёй: `--no-regen` возвращает
//! прежний отказ с исправлением.

mod common;
mod done_support;
mod regen_support;
mod work_support;

use common::TempRepo;
use regen_support::*;

/// Атака на элементе: у крейтового doctest нет имени элемента, и калитка его
/// не считает.
fn attacks(count: u8) -> String {
    (1..=count)
        .map(|n| {
            format!(
                "/// ```compile_fail,E0308\n/// let _: u8 = \"x\";\n/// ```\npub struct A{n};\n\n"
            )
        })
        .collect()
}

/// Крейт `probe` с пустой настройкой калитки (команда проекта заменяет cargo
/// fmt, clippy и тесты, проба и атаки выполняются), планом и хуками; снимок
/// рабочего пространства свеж и закоммичен.
fn crate_repo(name: &str, config: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("dacc.toml", &format!("gate_command = \"true\"\n{config}"));
    plan(&repo, true);
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    base(&repo);
    repo
}

/// Новый член-сценарий: build.rs меняет строку снимка (`build=yes`).
fn make_snapshot_stale(repo: &TempRepo) {
    repo.write("build.rs", "fn main() {}\n");
}

/// (a) Коммит, после которого снимок устарел, проходит без ручного `emit`:
/// свежий снимок входит в коммит, вывод называет его.
#[test]
fn commit_regenerates_a_stale_workspace_snapshot() {
    let repo = crate_repo("autoemit-workspace", "doctest_floor = \"0\"\n");
    make_snapshot_stale(&repo);
    let run = commit(&repo, &[], &["build.rs"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("regenerated: doc/workspace.tsv"),
        "{}",
        run.output()
    );
    assert_in_head(&repo, "doc/workspace.tsv");
    assert_in_head(&repo, "build.rs");
    let check = repo.tool(&["emit", "workspace", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
}

/// (d) `--no-regen`: прежний отказ калитки с кодом и исправлением.
#[test]
fn no_regen_keeps_the_gate_refusal_with_the_fix() {
    let repo = crate_repo("autoemit-no-regen", "doctest_floor = \"0\"\n");
    make_snapshot_stale(&repo);
    let before = head(&repo);
    let run = commit(&repo, &["--no-regen"], &["build.rs"]);
    assert_eq!(run.code, 4, "{}", run.output());
    assert!(run.stdout.contains("workspace-stale"), "{}", run.output());
    assert!(
        run.stdout.contains("fix: cargo dacc emit workspace"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("regenerated:"), "{}", run.output());
    assert_eq!(head(&repo), before);
}

/// (b) Устаревшие проекции правил входят в коммит записи правила.
#[test]
fn commit_regenerates_stale_rule_projections() {
    let repo = rules_repo("autoemit-rules");
    repo.write("doc/rule/r-file-size.rs", &rule_record(600, &[BIG]));
    let run = commit(&repo, &[], &["doc/rule/r-file-size.rs"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("regenerated: dacc.rules"),
        "{}",
        run.output()
    );
    assert_in_head(&repo, "dacc.rules");
    let check = repo.tool(&["emit", "rules", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
}

/// (b) Устаревший AGENTS.md входит в коммит любого изменения.
#[test]
fn commit_regenerates_a_stale_agents_file() {
    let repo = rules_repo("autoemit-agents");
    repo.write("AGENTS.md", "# Agent directives\n\nустарело\n");
    repo.git(&["add", "AGENTS.md"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "устаревший"]);
    repo.write("tracked.txt", "two\n");
    let run = commit(&repo, &[], &["tracked.txt"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("regenerated: AGENTS.md"),
        "{}",
        run.output()
    );
    assert_in_head(&repo, "AGENTS.md");
    let check = repo.tool(&["emit", "all", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
}

/// Проект, не заводивший порождаемые файлы, их не получает.
#[test]
fn absent_artifacts_are_never_created() {
    let repo = TempRepo::new("autoemit-absent");
    plan(&repo, false);
    repo.write("tracked.txt", "one\n");
    base(&repo);
    repo.write("tracked.txt", "two\n");
    let run = commit(&repo, &[], &["tracked.txt"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!run.stdout.contains("regenerated:"), "{}", run.output());
    for path in ["AGENTS.md", "doc/workspace.tsv", "dacc.rules"] {
        assert!(!repo.path(path).exists(), "{path} created");
    }
    assert_eq!(files_of_head(&repo), ["tracked.txt"]);
}

/// (c) `work done` делает то же: порождённый снимок входит в коммит работы,
/// и полный ярус калитки на его дереве проходит.
#[test]
fn work_done_regenerates_a_stale_workspace_snapshot() {
    let repo = done_support::done_repo("autoemit-done");
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "снимок"]);
    done_support::feature(&repo);
    make_snapshot_stale(&repo);
    let run = done_support::done(
        &repo,
        "w-002",
        &[
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
            "build.rs",
        ],
    );
    work_support::assert_ok(&run);
    assert!(
        run.stdout.contains("regenerated: doc/workspace.tsv"),
        "{}",
        run.output()
    );
    assert_in_head(&repo, "doc/workspace.tsv");
    assert_in_head(&repo, "doc/journal.toml");
}

/// (c) `work done --no-regen` оставляет прежний отказ полного яруса.
#[test]
fn work_done_no_regen_refuses_on_the_stale_snapshot() {
    let repo = done_support::done_repo("autoemit-done-no-regen");
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "снимок"]);
    done_support::feature(&repo);
    make_snapshot_stale(&repo);
    let before = head(&repo);
    let run = done_support::done(
        &repo,
        "w-002",
        &[
            "-m",
            "[FEAT](cli): значение",
            "--no-regen",
            "--",
            "src/lib.rs",
            "tests/value.rs",
            "build.rs",
        ],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("workspace"), "{}", run.output());
    assert_eq!(head(&repo), before);
}

/// Пол атак ниже числа прошедших и единственный отказ калитки поднимается, а
/// `dacc.toml` входит в коммит.
#[test]
fn commit_raises_the_exact_floor_to_the_passed_attacks() {
    let repo = TempRepo::new("autoemit-floor-up");
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("src/lib.rs", &attacks(3));
    repo.write(
        "dacc.toml",
        "gate_command = \"true\"\ndoctest_floor = \"3\"\n",
    );
    plan(&repo, true);
    base(&repo);
    repo.write("src/lib.rs", &attacks(4));
    let run = commit(&repo, &[], &["src/lib.rs"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("regenerated: dacc.toml"),
        "{}",
        run.output()
    );
    assert_in_head(&repo, "dacc.toml");
    let config = repo.git(&["show", "HEAD:dacc.toml"]);
    assert!(config.contains("doctest_floor = \"4\""), "{config}");
    assert!(config.contains("gate_command"), "{config}");
}

/// Число прошедших атак ниже пола остаётся отказом: ослабление — не
/// автоматика.
#[test]
fn a_count_below_the_floor_stays_a_refusal() {
    let repo = TempRepo::new("autoemit-floor-down");
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("src/lib.rs", &attacks(3));
    repo.write(
        "dacc.toml",
        "gate_command = \"true\"\ndoctest_floor = \"3\"\n",
    );
    plan(&repo, true);
    base(&repo);
    repo.write("src/lib.rs", &attacks(2));
    let before = head(&repo);
    let run = commit(&repo, &[], &["src/lib.rs"]);
    assert_eq!(run.code, 4, "{}", run.output());
    assert!(
        run.stdout.contains("attacks passed 2 at floor 3"),
        "{}",
        run.output()
    );
    assert_eq!(head(&repo), before);
    assert!(repo
        .git(&["show", "HEAD:dacc.toml"])
        .contains("doctest_floor = \"3\""));
    assert!(std::fs::read_to_string(repo.path("dacc.toml"))
        .expect("dacc.toml")
        .contains("doctest_floor = \"3\""));
}

/// Команда проекта `regen_command` перепорождает его файлы: в коммит входят
/// только те, которых она коснулась, а не чужие правки рабочего дерева.
#[test]
fn regen_command_files_join_the_commit_but_foreign_edits_do_not() {
    let repo = TempRepo::new("autoemit-regen-command");
    plan(&repo, false);
    repo.write("dacc.toml", "regen_command = \"./gen.sh\"\n");
    repo.executable("gen.sh", "#!/bin/sh\ncp source.txt generated.txt\n");
    repo.write("source.txt", "one\n");
    repo.write("generated.txt", "one\n");
    repo.write("foreign.txt", "one\n");
    base(&repo);
    repo.write("source.txt", "two\n");
    repo.write("foreign.txt", "two\n");
    repo.write("untracked.txt", "новый\n");
    let run = commit(&repo, &[], &["source.txt"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("regenerated: generated.txt"),
        "{}",
        run.output()
    );
    let mut files = files_of_head(&repo);
    files.sort();
    assert_eq!(files, ["generated.txt", "source.txt"]);
    assert_eq!(repo.git(&["show", "HEAD:generated.txt"]), "two\n");
}

/// `work done`: пол атак ниже числа прошедших на полном ярусе поднимается, а
/// `dacc.toml` входит в тот же коммит работы.
#[test]
fn work_done_raises_the_exact_floor() {
    let repo = done_support::done_repo("autoemit-done-floor");
    done_support::feature(&repo);
    repo.write(
        "src/lib.rs",
        &format!("{}\n{}\n", done_support::LIB_AFTER, attacks(1).trim_end()),
    );
    let before = head(&repo);
    let run = done_support::done(
        &repo,
        "w-002",
        &[
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
    );
    work_support::assert_ok(&run);
    assert_ne!(head(&repo), before);
    assert!(
        run.stdout.contains("regenerated: dacc.toml"),
        "{}",
        run.output()
    );
    assert_in_head(&repo, "dacc.toml");
    let config = repo.git(&["show", "HEAD:dacc.toml"]);
    assert!(config.contains("doctest_floor = \"1\""), "{config}");
}

/// Дефект w-done-regen-retry: посадке нужны и перепорождённый файл, и подъём
/// пола. Первая попытка перепорождает CHANGELOG.md и падает на полу; повтор не
/// видит файла (он уже свеж) и без помощи отдавал дереву будущего коммита
/// старый CHANGELOG.md, то есть отказ `changelog-stale`. Теперь файлы первой
/// попытки входят в пути повтора: посадка проходит с первого вызова, хотя в
/// путях нет ни CHANGELOG.md, ни dacc.toml.
#[test]
fn work_done_retry_keeps_the_files_regenerated_by_the_first_attempt() {
    let repo = done_support::changelog_repo("autoemit-done-floor-changelog");
    done_support::feature(&repo);
    repo.write(
        "src/lib.rs",
        &format!("{}\n{}\n", done_support::LIB_AFTER, attacks(1).trim_end()),
    );
    repo.write(
        "doc/upgrade/u-1-0-0-b.rs",
        &done_support::upgrade_record("u-1-0-0-b", "added", "later"),
    );
    let before = head(&repo);
    let run = done_support::done(
        &repo,
        "w-002",
        &[
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
            "doc/upgrade/u-1-0-0-b.rs",
        ],
    );
    work_support::assert_ok(&run);
    assert_ne!(head(&repo), before);
    for file in ["CHANGELOG.md", "dacc.toml"] {
        assert_eq!(
            run.stdout.matches(&format!("regenerated: {file}")).count(),
            1,
            "{}",
            run.output()
        );
        assert_in_head(&repo, file);
    }
    let changelog = repo.git(&["show", "HEAD:CHANGELOG.md"]);
    assert!(changelog.contains("- `added`: later\n"), "{changelog}");
    let config = repo.git(&["show", "HEAD:dacc.toml"]);
    assert!(config.contains("doctest_floor = \"1\""), "{config}");
    let check = repo.tool(&["emit", "changelog", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
}

/// То же для файлов команды проекта: повтор не видит, что `regen_command`
/// коснулась файла, потому что тот уже свеж, и без помощи терял его.
#[test]
fn work_done_retry_keeps_the_files_touched_by_regen_command() {
    let repo = done_support::done_repo("autoemit-done-floor-command");
    repo.write(
        "dacc.toml",
        "doctest_floor = \"0\"\nregen_command = \"./gen.sh\"\n",
    );
    repo.executable("gen.sh", "#!/bin/sh\ncp source.txt generated.txt\n");
    repo.write("source.txt", "one\n");
    repo.write("generated.txt", "one\n");
    done_support::fold_into_root(&repo);
    done_support::feature(&repo);
    repo.write(
        "src/lib.rs",
        &format!("{}\n{}\n", done_support::LIB_AFTER, attacks(1).trim_end()),
    );
    repo.write("source.txt", "two\n");
    let before = head(&repo);
    let run = done_support::done(
        &repo,
        "w-002",
        &[
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
            "source.txt",
        ],
    );
    work_support::assert_ok(&run);
    assert_ne!(head(&repo), before);
    for file in ["generated.txt", "dacc.toml"] {
        assert_in_head(&repo, file);
    }
    assert_eq!(repo.git(&["show", "HEAD:generated.txt"]), "two\n");
    let config = repo.git(&["show", "HEAD:dacc.toml"]);
    assert!(config.contains("doctest_floor = \"1\""), "{config}");
}

/// Первый вызов `work done` отказан по постороннему поводу (падает тест), но
/// успел перепорождить CHANGELOG.md. Повод устранён, второй вызов с теми же
/// путями получает `changelog-stale`: файл свеж в дереве, но в путях его нет, а
/// команда не добавляет в коммит то, что ей не назвали. Совет называет это:
/// перепорождённый файл надо назвать в путях, и третий вызов с ним проходит.
#[test]
fn work_done_advice_names_the_regenerated_file_for_the_retry() {
    let repo = done_support::changelog_repo("autoemit-done-advice");
    done_support::feature(&repo);
    repo.write(
        "tests/value.rs",
        &done_support::VALUE_TEST.replace("probe::value(), 1", "probe::value(), 2"),
    );
    repo.write(
        "doc/upgrade/u-1-0-0-b.rs",
        &done_support::upgrade_record("u-1-0-0-b", "added", "later"),
    );
    let before = head(&repo);
    let journal = done_support::journal_at_head(&repo);
    let paths = ["src/lib.rs", "tests/value.rs", "doc/upgrade/u-1-0-0-b.rs"];
    let call = |named: &[&str]| {
        let mut args = vec!["-m", "[FEAT](cli): значение", "--"];
        args.extend_from_slice(named);
        done_support::done(&repo, "w-002", &args)
    };

    let failed = call(&paths);
    done_support::assert_refused_untouched(&repo, &failed, &before, &journal);
    assert!(
        failed.stdout.contains("regenerated: CHANGELOG.md"),
        "{}",
        failed.output()
    );
    assert!(
        !failed.stdout.contains("changelog-stale"),
        "{}",
        failed.output()
    );

    done_support::feature(&repo);
    let stale = call(&paths);
    done_support::assert_refused_untouched(&repo, &stale, &before, &journal);
    assert!(
        stale.stdout.contains("changelog-stale"),
        "{}",
        stale.output()
    );
    assert!(
        stale.stdout.contains(
            "fix: cargo dacc emit changelog, and name the regenerated file among the commit paths\n"
        ),
        "{}",
        stale.output()
    );

    let mut named = paths.to_vec();
    named.push("CHANGELOG.md");
    let run = call(&named);
    work_support::assert_ok(&run);
    assert_ne!(head(&repo), before);
    assert_in_head(&repo, "CHANGELOG.md");
    let changelog = repo.git(&["show", "HEAD:CHANGELOG.md"]);
    assert!(changelog.contains("- `added`: later\n"), "{changelog}");
}
