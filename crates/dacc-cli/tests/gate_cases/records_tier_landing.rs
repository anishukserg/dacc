//! Коммит записи, затем приземление с тем же деревом (ADR-2026-077, работа
//! w-gate-records-tier, риск первый): приземление проходит настоящий полный
//! ярус, а не доказательство яруса записей. Работа может состоять из одних
//! записей реестра; её коммит идёт ярусом записей и оставляет доказательство в
//! отдельном файле яруса, а `work land` на том же содержании обязан гонять
//! полную калитку (атаки, сборку на минимальной версии, зависимости) и записать
//! обычное доказательство, по которому хук проверит коммит приземления.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;
use crate::done_support;
use crate::work_support;

use common::tier::{ordinary_proofs, records_proofs};
use done_support::*;
use std::fs;
use work_support::commit_base;

/// Крейт документов — член рабочего пространства: реестр, который ярус записей
/// проверяет сборкой.
fn registry_member(repo: &common::TempRepo) {
    repo.write(
        "Cargo.toml",
        &fs::read_to_string(repo.path("Cargo.toml"))
            .expect("Cargo.toml читается")
            .replace("[workspace]\n", "[workspace]\nmembers = [\"doc\"]\n"),
    );
    repo.write(
        "doc/Cargo.toml",
        &format!(
            "[package]\nname = \"docprobe\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"{}\"\nlicense = \"MIT\"\n\n[lib]\npath = \"lib.rs\"\n",
            common::PROBE_RUST
        ),
    );
    repo.write("doc/lib.rs", "//! Doc probe.\n");
    let lock = common::clean("cargo")
        .current_dir(&repo.root)
        .args(["generate-lockfile", "--offline"])
        .output()
        .expect("cargo не запустился");
    assert!(
        lock.status.success(),
        "{}",
        String::from_utf8_lossy(&lock.stderr)
    );
    repo.write(".gitignore", "target/\n");
    commit_base(repo, "[CHORE](cli): реестр в рабочем пространстве", "w-001");
}

#[test]
fn a_records_commit_does_not_stand_in_for_the_full_tier_of_the_landing() {
    let repo = done_repo("tier-landing");
    registry_member(&repo);
    repo.executable(
        "hooks/pre-commit",
        &format!("#!/bin/sh\nexec '{}' hook pre-commit\n", common::BIN),
    );

    // Коммит записи работы w-002 идёт ярусом записей: доказательство лежит в
    // файле яруса, обычного нет.
    repo.write("doc/adr/adr-001.rs", "// решение\n");
    repo.git(&["add", "doc/adr/adr-001.rs"]);
    let output = common::clean("git")
        .current_dir(&repo.root)
        .args([
            "commit",
            "-q",
            "-m",
            "[PLAN](cli): решение",
            "-m",
            "Dacc-Work: w-002",
        ])
        .output()
        .expect("git не запустился");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "{text}");
    assert!(text.contains("GATE OK (records tier: "), "{text}");
    assert_eq!(ordinary_proofs(&repo), Vec::<std::path::PathBuf>::new());
    assert_eq!(records_proofs(&repo).len(), 1);

    // Приземление того же коммита: настоящий полный ярус на его дереве, и
    // коммит приземления идёт по доказательству этого прогона, а не по доказательству яруса записей.
    let before = commits(&repo);
    let run = repo.tool(&["work", "land", "w-002", "--commit", "HEAD"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(commits(&repo), before + 1, "{}", run.output());
    assert!(
        run.output()
            .contains(&format!("on {} — ", common::PROBE_RUST)),
        "the landing did not run the full tier (no minimum-version verdict):\n{}",
        run.output()
    );
    assert!(
        run.output().contains("already checked"),
        "the hook of the landing commit ran its tier again instead of taking the proof of the full tier:\n{}",
        run.output()
    );
    assert!(journal_at_head(&repo).contains("event = \"landed\""));
    // После приземления есть обычное доказательство, записанное полным ярусом.
    let ordinary = ordinary_proofs(&repo);
    assert_eq!(ordinary.len(), 1, "{ordinary:?}");
    let proof = fs::read_to_string(&ordinary[0]).expect("доказательство читается");
    assert!(
        proof.contains(&format!("on {} — ", common::PROBE_RUST)),
        "{proof}"
    );
}
