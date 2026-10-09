//! Право loosen при приземлении (работа w-loosen-right, ADR-2026-061):
//! `work land` отказывает профилю без права loosen, если коммит работы
//! ослабляет храповик, и называет ручки; профиль с правом приземляет;
//! неослабляющая работа не требует права. Настройка
//! `loosen_requires_signature` требует подписанного коммита даже при праве.
//! Подпись — ssh-ключом, созданным в каталоге сценария: gpg-связки не нужны.
//! Профили DACC_EXECUTOR выдаются через `tool_env`, а не окружением теста.

mod common;

use common::TempRepo;

const LIB: &str = "//! Probe crate for the full gate.\n";

/// Работа с числовым номером `number` в срезе s-001.
fn work(number: u32) -> String {
    format!(
        "dacc_work::work!({number},\n    title: NonEmptyStr::new(\"Работа {number}\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n"
    )
}

/// Запись профиля допуска: право приземления есть, право loosen — по флагу.
fn profile(id: &str, loosen: bool) -> String {
    format!(
        "dacc_work::admission!(\"{id}\",\n    identity: Identity::Human {{ name: NonEmptyStr::new(\"человек\") }},\n    rights: Rights {{ authorship: true, landing: true, irreversible: true, loosen: {loosen} }},\n);\n"
    )
}

/// Репозиторий с крейтом `probe`, тремя работами и двумя профилями: без права
/// loosen и с ним. База коммитится с трейлером первой работы.
fn repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(1,\n    title: NonEmptyStr::new(\"Первый срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
    for number in 1..=3 {
        repo.write(&format!("doc/work/w-00{number}.rs"), &work(number));
    }
    repo.write("doc/admission/a-plain.rs", &profile("a-plain", false));
    repo.write("doc/admission/a-loosener.rs", &profile("a-loosener", true));
    repo.write("doc/journal/README.md", "журнал\n");
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("src/lib.rs", LIB);
    repo.commit_work("[CHORE](cli): база", "w-001");
    repo
}

/// Коммит работы `work`, ослабляющий храповик: в список исключений дописана
/// строка известного долга. `signed` — коммит подписан.
fn loosening_commit(repo: &TempRepo, work: &str, signed: bool) {
    repo.write("dacc.allow", "r-file-size\tsrc/big.rs\t600\tw-001\n");
    repo.git(&["add", "dacc.allow"]);
    let trailers = format!("Dacc-Work: {work}\nDacc-Loosen: осознанное решение");
    let mut args = vec!["commit", "-q"];
    if signed {
        args.push("-S");
    }
    args.extend(["-m", "[CHORE](cli): долг", "-m", &trailers]);
    repo.git(&args);
}

/// Настройка требует подпись. Файл остаётся в рабочем дереве, вне коммита
/// работы: настройка читается из рабочего дерева, а не из коммита.
fn require_signature(repo: &TempRepo) {
    repo.write(
        "dacc.toml",
        "doctest_floor = \"0\"\nloosen_requires_signature = \"true\"\n",
    );
}

/// Приземление работы профилем `profile`.
fn land(repo: &TempRepo, work: &str, profile: &str) -> common::Run {
    repo.tool_env(&["work", "land", work], &[("DACC_EXECUTOR", profile)])
}

#[test]
fn a_profile_without_the_right_does_not_land_a_loosening_work() {
    let repo = repo("loosen-denied");
    loosening_commit(&repo, "w-002", false);
    let run = land(&repo, "w-002", "a-plain");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("loosen-denied"), "{}", run.output());
    assert!(run.stdout.contains("a-plain"), "{}", run.output());
    assert!(run.stdout.contains("src/big.rs"), "{}", run.output());
}

#[test]
fn a_profile_with_the_right_lands_a_loosening_work() {
    let repo = repo("loosen-allowed");
    loosening_commit(&repo, "w-002", false);
    let run = land(&repo, "w-002", "a-loosener");
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
}

#[test]
fn a_work_that_does_not_loosen_lands_without_the_right() {
    let repo = repo("loosen-none");
    repo.write(
        "src/lib.rs",
        &format!("{LIB}\n/// Значение.\npub fn value() -> u32 {{\n    1\n}}\n"),
    );
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let run = land(&repo, "w-002", "a-plain");
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
}

#[test]
fn the_signature_is_required_by_the_setting_even_with_the_right() {
    let repo = repo("loosen-unsigned");
    require_signature(&repo);
    loosening_commit(&repo, "w-002", false);
    let run = land(&repo, "w-002", "a-loosener");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("loosen-unsigned"), "{}", run.output());
}

#[test]
fn a_signed_loosening_commit_lands_under_the_setting() {
    let repo = repo("loosen-signed");
    require_signature(&repo);
    let key = repo.beside("signing-key");
    let key_path = key.to_str().expect("путь в UTF-8");
    let keygen = common::clean("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-f", key_path])
        .status()
        .expect("ssh-keygen не запустился");
    assert!(keygen.success(), "ключ не создан");
    let public = std::fs::read_to_string(format!("{key_path}.pub")).expect("открытый ключ");
    let signers = repo.outside("allowed-signers", &format!("selftest@localhost {public}"));
    repo.git(&["config", "gpg.format", "ssh"]);
    repo.git(&["config", "user.signingkey", key_path]);
    repo.git(&[
        "config",
        "gpg.ssh.allowedSignersFile",
        signers.to_str().expect("путь в UTF-8"),
    ]);
    loosening_commit(&repo, "w-002", true);
    let run = land(&repo, "w-002", "a-loosener");
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
}
