//! Общие помощники сценариев перепорождения: план, базовый коммит, коммит с
//! основанием и репозиторий с записью правила.

#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 14 мест на 2026-12-15")]

use crate::common::{self, Run, TempRepo};

pub const SUBJECT: &str = "[FEAT](cli): правка";
pub const TRAILER: &str = "Dacc-Work: w-001";

/// План: таксономия, срез, работа w-001 и хуки commit-msg и pre-commit.
pub fn plan(repo: &TempRepo, hooked: bool) {
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(1,\n    title: NonEmptyStr::new(\"Первый срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    repo.write("doc/journal/README.md", "журнал\n");
    if hooked {
        for hook in ["commit-msg", "pre-commit"] {
            let call = if hook == "commit-msg" {
                format!("exec '{}' hook commit-msg \"$1\"", common::BIN)
            } else {
                format!("exec '{}' hook pre-commit", common::BIN)
            };
            repo.executable(&format!("hooks/{hook}"), &format!("#!/bin/sh\n{call}\n"));
        }
        repo.git(&["config", "core.hooksPath", "hooks"]);
    }
}

/// Базовый коммит без хуков: калитка судит только следующий коммит.
pub fn base(repo: &TempRepo) {
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "база"]);
}

/// Крейт `probe` с пустой настройкой калитки (команда проекта заменяет cargo
/// fmt, clippy и тесты, проба и атаки выполняются), планом и хуками; снимок
/// рабочего пространства свеж и закоммичен.
pub fn crate_repo(name: &str, config: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("dacc.toml", &format!("gate_command = \"true\"\n{config}"));
    plan(&repo, true);
    let emitted = repo.tool(&["emit", "workspace"]);
    assert_eq!(emitted.code, 0, "{}", emitted.output());
    base(&repo);
    repo
}

/// Новый член-сценарий: build.rs меняет строку снимка (`build=yes`).
pub fn make_snapshot_stale(repo: &TempRepo) {
    repo.write("build.rs", "fn main() {}\n");
}

/// Коммит `-m <тема> -m <трейлер> [флаги] -- <пути>`.
pub fn commit(repo: &TempRepo, flags: &[&str], paths: &[&str]) -> Run {
    let mut args = vec!["commit", "-m", SUBJECT, "-m", TRAILER];
    args.extend_from_slice(flags);
    args.push("--");
    args.extend_from_slice(paths);
    repo.tool(&args)
}

/// Файлы последнего коммита.
pub fn files_of_head(repo: &TempRepo) -> Vec<String> {
    repo.git(&["show", "--name-only", "--format=", "HEAD"])
        .lines()
        .map(str::to_owned)
        .collect()
}

pub fn assert_in_head(repo: &TempRepo, path: &str) {
    let files = files_of_head(repo);
    assert!(files.iter().any(|f| f == path), "{path} not in {files:?}");
}

pub fn head(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

/// Репозиторий с двумя членами, снимком, записью правила и свежими
/// проекциями; хуков нет — сценарий смотрит только состав коммита.
pub fn rules_repo(name: &str) -> TempRepo {
    rules_repo_with(name, &[BIG], false)
}

/// Файл с известным долгом в записи правила.
pub const BIG: &str = "crates/alpha/src/big.rs";

/// То же с заданным списком долгов; `hooked` ставит хук commit-msg, который
/// судит ослабление храповика по индексу.
pub fn rules_repo_with(name: &str, known: &[&str], hooked: bool) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha", "beta"] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(&format!("crates/{member}/src/lib.rs"), "//! Member.\n");
    }
    plan(&repo, false);
    repo.write(
        "doc/adr/adr-direct-plan.rs",
        "dacc_knowledge::adr!(status: DocStatus::Active,);",
    );
    repo.write(
        "doc/work/w-split-gate.rs",
        "dacc_work::work!(\"w-split-gate\", title: NonEmptyStr::new(\"x\"),);",
    );
    if hooked {
        repo.executable(
            "hooks/commit-msg",
            &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
        );
        repo.git(&["config", "core.hooksPath", "hooks"]);
    }
    repo.write("doc/rule/r-file-size.rs", &rule_record(500, known));
    repo.write("tracked.txt", "one\n");
    let emitted = repo.tool(&["emit", "workspace"]);
    assert_eq!(emitted.code, 0, "{}", emitted.output());
    let ruled = repo.tool(&["emit", "rules"]);
    assert_eq!(ruled.code, 0, "{}", ruled.output());
    base(&repo);
    repo
}

pub fn rule_record(limit: usize, known: &[&str]) -> String {
    let debts: String = known
        .iter()
        .map(|path| {
            format!(
                "        dacc_work::Known {{\n            path: \"{path}\",\n            \
                 measure: 1148,\n            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate),\n        \
                 }},\n"
            )
        })
        .collect();
    format!(
        "dacc_work::rule!(\"r-file-size\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::FileLines {{ limit: {limit}, test_limit: 1000 }},\n    \
         known: &[\n{debts}    ],\n);\n"
    )
}
