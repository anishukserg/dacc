//! Кэш доказательств и ярус записей (ADR-2026-077, работа w-gate-records-tier,
//! риск первый). Доказательство калитки привязано к хэшу дерева без журнала, и
//! хук идёт по нему короткой дорогой «дерево без журнала уже проверено».
//! Вердикт яруса записей — слабее обычного: он не гонял clippy и тесты крейтов,
//! не зависящих от реестра, и не гонял атаки. Поэтому доказательство яруса
//! лежит в отдельном файле (`dacc-proofs/records/<хэш>`), которого прежняя
//! версия инструмента не читает вовсе, и принимает его только ярус записей: ни
//! приземление, ни коммит с флагом `--commit-tier`, ни любой другой коммит
//! обычного яруса. Обычный файл после коммита записи не появляется.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use crate::common;

use common::tier::{
    attempt, chosen, detached_doc_files, hooked, install_hook, ordinary_proofs, records_proofs,
    workspace, LANDED, STARTED,
};
use common::{minimal_crate_files, TempRepo};
use std::fs;

/// Доказательство яруса записей, как его пишет хук.
const RECORDS: &str = "2026-10-10T10:00:00Z\nGATE OK (records tier: 3 of 3; checked: probe)\n{\"ok\":true,\"passed\":3,\"total\":3,\"tier\":\"records\",\"packages\":[\"probe\"]}\n";

/// Доказательство обычного яруса, как его пишет хук.
const ORDINARY: &str = "2026-10-10T10:00:00Z\nGATE OK (3 of 3; attacks 0)\n{\"ok\":true,\"passed\":3,\"total\":3,\"attacks\":0}\n";

/// Пробный крейт с крейтом документов вне рабочего пространства.
fn probe_with_doc() -> Vec<(&'static str, &'static str)> {
    minimal_crate_files()
        .into_iter()
        .chain(detached_doc_files())
        .chain([(".gitignore", "target/\n")])
        .collect()
}

/// Хэш дерева HEAD без журнала — через инструмент.
fn content_hash(repo: &TempRepo) -> String {
    let run = repo.tool(&["journal", "hash", "HEAD"]);
    assert_eq!(run.code, 0, "{}", run.output());
    run.stdout.trim().to_owned()
}

fn put_proof(repo: &TempRepo, text: &str) -> std::path::PathBuf {
    let proofs = repo.path(".git/dacc-proofs");
    fs::create_dir_all(&proofs).expect("каталог доказательств");
    let file = proofs.join(content_hash(repo));
    fs::write(&file, text).expect("доказательство записано");
    file
}

/// Доказательство яруса записей для дерева HEAD, как его пишет хук.
fn put_records_proof(repo: &TempRepo, text: &str) -> std::path::PathBuf {
    let proofs = repo.path(".git/dacc-proofs/records");
    fs::create_dir_all(&proofs).expect("каталог доказательств яруса записей");
    let file = proofs.join(content_hash(repo));
    fs::write(&file, text).expect("доказательство записано");
    file
}

fn stage_journal(repo: &TempRepo, text: &str) {
    repo.write("doc/journal.toml", text);
    repo.git(&["add", "-A"]);
}

fn reset(repo: &TempRepo) {
    repo.git(&["reset", "-q", "--hard", "HEAD"]);
}

#[test]
fn the_hook_keeps_the_proof_of_the_records_tier_apart_and_only_the_records_tier_takes_it() {
    let repo = workspace("tier-proof-order");
    repo.write(".gitignore", "target/\n");
    install_hook(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "база"]);

    // Коммит записи: настоящий git commit с хуком, один прогон яруса.
    repo.write("doc/work/w-1.rs", "// запись\n");
    repo.git(&["add", "-A"]);
    let (code, output) = attempt(&repo, &[]);
    assert_eq!(code, 0, "{output}");
    assert!(
        chosen(&output).starts_with("pre-commit: records tier"),
        "{}",
        chosen(&output)
    );
    assert!(output.contains("GATE OK (records tier: "), "{output}");
    assert_eq!(
        output.matches("pre-commit: records tier").count(),
        1,
        "{output}"
    );
    // Обычного файла нет: прежняя версия инструмента, читающая только его, не
    // видит доказательства яруса записей вовсе и не примет его за обычное.
    assert_eq!(ordinary_proofs(&repo), Vec::<std::path::PathBuf>::new());
    let kept = records_proofs(&repo);
    assert_eq!(kept.len(), 1, "{kept:?}");
    let proof = fs::read_to_string(&kept[0]).expect("доказательство читается");
    assert!(proof.contains("GATE OK (records tier: "), "{proof}");

    // Приземление с тем же деревом: журнал дописан событием landed. Доказательство
    // яруса записей не принято, хук идёт обычным ярусом.
    stage_journal(&repo, &format!("{STARTED}\n{LANDED}"));
    let (code, output) = attempt(&repo, &[]);
    assert_ne!(code, 0, "{output}");
    assert!(
        chosen(&output).starts_with("pre-commit: commit tier"),
        "{output}"
    );
    assert!(!output.contains("already checked"), "{output}");
    reset(&repo);

    // Коммит с флагом `--commit-tier` на том же дереве: то же самое.
    stage_journal(&repo, &format!("{STARTED}\n{LANDED}"));
    let (code, output) = attempt(&repo, &[("DACC_COMMIT_TIER", "1")]);
    assert_ne!(code, 0, "{output}");
    assert!(chosen(&output).contains("DACC_COMMIT_TIER"), "{output}");
    assert!(!output.contains("already checked"), "{output}");
    reset(&repo);

    // Контроль: коммит одного журнала без приземления — тоже ярус записей, и
    // доказательство того же дерева принято: прогон не повторяется.
    stage_journal(&repo, STARTED);
    let (code, output) = attempt(&repo, &[]);
    assert_eq!(code, 0, "{output}");
    assert!(output.contains("already checked"), "{output}");
    assert!(output.contains("journal only"), "{output}");
    assert_eq!(
        output.matches("pre-commit: records tier").count(),
        1,
        "{output}"
    );
}

#[test]
fn an_ordinary_proof_is_taken_by_every_tier_and_nothing_is_added_beside_it() {
    let base = probe_with_doc();
    let repo = hooked("tier-proof-ordinary", &base);
    let file = put_proof(&repo, ORDINARY);

    // Коммит записей принимает доказательство обычного яруса: он слабее.
    stage_journal(&repo, STARTED);
    let (code, output) = attempt(&repo, &[]);
    assert_eq!(code, 0, "{output}");
    assert!(output.contains("already checked"), "{output}");
    assert_eq!(fs::read_to_string(&file).expect("читается"), ORDINARY);
    assert_eq!(records_proofs(&repo), Vec::<std::path::PathBuf>::new());
}

#[test]
fn a_pass_of_the_commit_tier_writes_the_ordinary_proof_beside_the_records_one() {
    let base = probe_with_doc();
    let repo = hooked("tier-proof-upgrade", &base);
    let kept = put_records_proof(&repo, RECORDS);

    // Коммит с флагом не принимает доказательство яруса записей и проходит
    // обычный ярус по-настоящему.
    stage_journal(&repo, STARTED);
    let (code, output) = attempt(&repo, &[("DACC_COMMIT_TIER", "1")]);
    assert_eq!(code, 0, "{output}");
    assert!(!output.contains("already checked"), "{output}");
    assert!(
        output.contains("GATE OK (") && output.contains("attacks 0"),
        "{output}"
    );
    // После прохода обычного яруса появился обычный файл, а доказательство яруса
    // записей осталось как было.
    let ordinary = ordinary_proofs(&repo);
    assert_eq!(ordinary.len(), 1, "{ordinary:?}");
    let proof = fs::read_to_string(&ordinary[0]).expect("доказательство читается");
    assert!(proof.contains("attacks 0"), "{proof}");
    assert_eq!(fs::read_to_string(&kept).expect("читается"), RECORDS);
}
