//! Право loosen при приземлении (работа w-loosen-right, ADR-2026-061):
//! `work land` отказывает профилю без права loosen, если коммит работы
//! ослабляет храповик, и называет ручки; профиль с правом приземляет;
//! неослабляющая работа не требует права. Настройка
//! `loosen_requires_signature` требует подписанного коммита даже при праве.
//! Подпись — ssh-ключом, созданным в каталоге сценария: gpg-связки не нужны.
//! Профили DACC_EXECUTOR выдаются через `tool_env`, а не окружением теста.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 6 мест на 2026-12-15")]

use crate::common;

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
    for number in 1..=4 {
        repo.write(&format!("doc/work/w-00{number}.rs"), &work(number));
    }
    repo.write("doc/admission/a-plain.rs", &profile("a-plain", false));
    repo.write("doc/admission/a-loosener.rs", &profile("a-loosener", true));
    repo.write("doc/admission/a-other.rs", &profile("a-other", false));
    repo.write(
        "doc/admission/a-nolanding.rs",
        &profile("a-nolanding", false).replace("landing: true", "landing: false"),
    );
    repo.write("doc/journal/README.md", "журнал\n");
    repo.install_commit_msg_hook();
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

/// Коммит работы `work`, правящий файл правил качества: `clippy.toml` (работа w-rules-protection).
fn quality_commit(repo: &TempRepo, work: &str) {
    repo.write("clippy.toml", "too-many-lines-threshold = 200\n");
    repo.git(&["add", "clippy.toml"]);
    let trailers = format!("Dacc-Work: {work}\nDacc-Loosen: осознанное решение");
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): линты", "-m", &trailers]);
}

/// Коммит работы `work`, расширяющий права профиля `target` до loosen: запись
/// перезаписана с правом, трейлер `Dacc-Loosen` назван.
fn widening_commit(repo: &TempRepo, work: &str, target: &str) {
    repo.write(
        &format!("doc/admission/{target}.rs"),
        &profile(target, true),
    );
    repo.git(&["add", "-A"]);
    let trailers = format!("Dacc-Work: {work}\nDacc-Loosen: осознанное решение");
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): права", "-m", &trailers]);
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
fn a_quality_file_edit_needs_the_loosen_right_to_land() {
    let repo = repo("loosen-quality-denied");
    quality_commit(&repo, "w-002");
    let run = land(&repo, "w-002", "a-plain");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("loosen-denied"), "{}", run.output());
    assert!(
        run.stdout.contains("quality file changed: clippy.toml"),
        "{}",
        run.output()
    );
    let run = land(&repo, "w-002", "a-loosener");
    assert_eq!(run.code, 0, "{}", run.output());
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

/// Расширение прав профиля — ручка ослабления (w-admission-loosen): с
/// трейлером коммит проходит хук, но приземляет его только профиль с правом.
#[test]
fn a_profile_without_the_right_does_not_land_a_widened_admission() {
    let repo = repo("loosen-admission-denied");
    widening_commit(&repo, "w-002", "a-other");
    let run = land(&repo, "w-002", "a-plain");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("loosen-denied"), "{}", run.output());
    assert!(run.stdout.contains("a-plain"), "{}", run.output());
    assert!(
        run.stdout.contains("admission a-other: loosen"),
        "{}",
        run.output()
    );
}

#[test]
fn a_profile_with_the_right_lands_a_widened_admission() {
    let repo = repo("loosen-admission-allowed");
    widening_commit(&repo, "w-002", "a-other");
    let run = land(&repo, "w-002", "a-loosener");
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
}

/// Права решают по дереву родителя приземляемого коммита
/// (l-admission-self-grant): профиль, выдавший право себе коммитом, этим
/// коммитом права не получает.
#[test]
fn a_profile_does_not_land_its_own_self_grant() {
    let repo = repo("loosen-admission-self");
    widening_commit(&repo, "w-002", "a-plain");
    let run = land(&repo, "w-002", "a-plain");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("loosen-denied"), "{}", run.output());
    assert!(
        run.stdout.contains("admission a-plain: loosen"),
        "{}",
        run.output()
    );
}

/// То же для права приземления: профиль без него не приземляет коммит, который
/// выдаёт его ему самому.
#[test]
fn a_profile_does_not_land_a_self_granted_landing_right() {
    let repo = repo("loosen-admission-self-landing");
    repo.write(
        "doc/admission/a-nolanding.rs",
        &profile("a-nolanding", false),
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): себе право",
        "-m",
        "Dacc-Work: w-002\nDacc-Loosen: осознанное решение",
    ]);
    let run = land(&repo, "w-002", "a-nolanding");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("landing-denied"), "{}", run.output());
}

/// Корневой коммит родителя не имеет: права до него читать не из чего.
#[test]
fn a_root_commit_is_not_landed_for_lack_of_a_parent() {
    let repo = repo("loosen-admission-root");
    let root = repo.git(&["rev-list", "--max-parents=0", "HEAD"]);
    let run = repo.tool_env(
        &["work", "land", "w-001", "--commit", root.trim()],
        &[("DACC_EXECUTOR", "a-loosener")],
    );
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(run.stdout.contains("root-not-landed"), "{}", run.output());
}

/// Права в силе только после приземления выдавшего их коммита: профиль,
/// выдавший себе право (коммит A, не приземлён), не пользуется им в коммите B
/// (l-admission-self-grant).
#[test]
fn a_profile_does_not_use_an_unlanded_grant() {
    let repo = repo("loosen-unlanded-grant");
    widening_commit(&repo, "w-002", "a-plain");
    loosening_commit(&repo, "w-003", false);
    let run = land(&repo, "w-003", "a-plain");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("unlanded-grant"), "{}", run.output());
    assert!(run.stdout.contains("w-002"), "{}", run.output());
    assert!(
        run.stdout.contains("admission a-plain: loosen"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains("land w-002 with a profile holding loosen"),
        "{}",
        run.output()
    );
}

/// Выдача, приземлённая держателем права, действует: профиль, получивший
/// loosen приземлённым коммитом, приземляет ослабление сам.
#[test]
fn a_landed_grant_is_in_force() {
    let repo = repo("loosen-landed-grant");
    widening_commit(&repo, "w-002", "a-plain");
    let run = land(&repo, "w-002", "a-loosener");
    assert_eq!(run.code, 0, "{}", run.output());
    loosening_commit(&repo, "w-003", false);
    let run = land(&repo, "w-003", "a-plain");
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
}

/// dacc.toml с границей одобренных выдач прав на коммите `commit`.
fn cutoff_text(commit: &str) -> String {
    format!("doctest_floor = \"0\"\nadmission_approved_through = \"{commit}\"\n")
}

/// Коммит работы `work`, переносящий границу на `commit`; трейлер `Dacc-Loosen`
/// назван: перенос границы вперёд — ослабление.
fn cutoff_commit(repo: &TempRepo, work: &str, commit: &str) {
    repo.write("dacc.toml", &cutoff_text(commit));
    repo.git(&["add", "-A"]);
    let trailers = format!("Dacc-Work: {work}\nDacc-Loosen: осознанное решение");
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): граница",
        "-m",
        &trailers,
    ]);
}

/// Путь команды commit: хук проверяет индекс; `trailer` — трейлер причины.
fn tool_commit(repo: &TempRepo, trailer: Option<&str>) -> common::Run {
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let text = format!("[CHORE](cli): граница\n\nDacc-Work: w-001\n{extra}");
    let file = repo.outside("cutoff-message.txt", &text);
    repo.tool(&[
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
        "dacc.toml",
    ])
}

/// Граница одобренных выдач (admission_approved_through) одобряет старую
/// выдачу: после её приземления держателем права профиль пользуется правом.
#[test]
fn the_cutoff_approves_an_old_unlanded_grant() {
    let repo = repo("cutoff-approves");
    widening_commit(&repo, "w-002", "a-plain");
    let grant = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    cutoff_commit(&repo, "w-003", &grant);
    let run = land(&repo, "w-003", "a-loosener");
    assert_eq!(run.code, 0, "{}", run.output());
    loosening_commit(&repo, "w-004", false);
    let run = land(&repo, "w-004", "a-plain");
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Перенос границы вперёд без причины отвергается хуком.
#[test]
fn moving_the_cutoff_without_a_trailer_is_a_loosening() {
    let repo = repo("cutoff-loosening");
    let base = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    repo.write("dacc.toml", &cutoff_text(&base));
    let run = tool_commit(&repo, None);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains("admission_approved_through moved"), "{out}");
    let run = tool_commit(&repo, Some("Dacc-Loosen: осознанное решение"));
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Перенос границы назад — ужесточение; вперёд снова — ослабление.
#[test]
fn moving_the_cutoff_backward_is_a_tightening() {
    let repo = repo("cutoff-backward");
    let older = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    repo.write("src/lib.rs", &format!("{LIB}\n// правка\n"));
    repo.commit_work("[CHORE](cli): правка", "w-001");
    let newer = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    repo.write("dacc.toml", &cutoff_text(&newer));
    let run = tool_commit(&repo, Some("Dacc-Loosen: осознанное решение"));
    assert_eq!(run.code, 0, "{}", run.output());
    repo.write("dacc.toml", &cutoff_text(&older));
    let run = tool_commit(&repo, None);
    assert_eq!(run.code, 0, "{}", run.output());
    repo.write("dacc.toml", &cutoff_text(&newer));
    let run = tool_commit(&repo, None);
    assert_eq!(run.code, 4, "{}", run.output());
}

/// Перенос границы сам расширение: пока его коммит не приземлён, граница не
/// одобряет ничего, и профиль выданным себе правом не пользуется.
#[test]
fn an_unlanded_cutoff_move_does_not_approve() {
    let repo = repo("cutoff-unlanded");
    widening_commit(&repo, "w-002", "a-plain");
    let grant = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    cutoff_commit(&repo, "w-003", &grant);
    loosening_commit(&repo, "w-004", false);
    let run = land(&repo, "w-004", "a-plain");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("unlanded-grant"), "{}", run.output());
    assert!(run.stdout.contains("w-003"), "{}", run.output());
    assert!(
        run.stdout.contains("admission_approved_through"),
        "{}",
        run.output()
    );
}

/// Граница, которую не разрешить в коммит, — отказ со своим кодом, а не
/// «ничего не одобрено» и не «одобрено всё».
#[test]
fn an_unresolvable_cutoff_is_refused_with_its_own_code() {
    let repo = repo("cutoff-unresolved");
    cutoff_commit(&repo, "w-002", "deadbeef");
    let run = land(&repo, "w-002", "a-loosener");
    assert_eq!(run.code, 0, "{}", run.output());
    loosening_commit(&repo, "w-003", false);
    let run = land(&repo, "w-003", "a-loosener");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("approved-through-unresolved"),
        "{}",
        run.output()
    );
}

/// Репозиторий, чей Cargo.lock закрепляет dacc-work `pin`.
fn pinned(name: &str, pin: &str) -> TempRepo {
    let repo = repo(name);
    repo.write(
        "Cargo.lock",
        &format!("version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"{pin}\"\n\n[[package]]\nname = \"probe\"\nversion = \"0.1.0\"\n"),
    );
    repo.commit_work("[CHORE](cli): закрепление", "w-001");
    repo
}

/// Свежее приземление — новое решение инструмента, а не суд истории (работа w-loosening-knob-since):
/// правка файла правил качества, ручка 1.2, требует право loosen и при закреплении dacc-work ниже
/// 1.2.0 в дереве; закрепление ручки не снимает.
#[test]
fn a_fresh_land_judges_a_1_2_knob_whatever_the_lock_pins() {
    for pin in ["1.1.0", "1.2.0"] {
        let repo = pinned(&format!("loosen-fresh-pin-{pin}"), pin);
        quality_commit(&repo, "w-002");
        let run = land(&repo, "w-002", "a-plain");
        assert_eq!(run.code, 1, "pin {pin}: {}", run.output());
        assert!(
            run.stdout.contains("loosen-denied"),
            "pin {pin}: {}",
            run.output()
        );
        assert!(
            run.stdout.contains("quality file changed: clippy.toml"),
            "pin {pin}: {}",
            run.output()
        );
    }
}

/// Подпись ослабления свежее приземление требует так же: настройка `loosen_requires_signature` и
/// ручка 1.2 при закреплении ниже 1.2.0 — неподписанный коммит отказывает и профилю с правом.
#[test]
fn a_fresh_land_requires_the_signature_of_a_1_2_knob_whatever_the_lock_pins() {
    let repo = pinned("loosen-fresh-unsigned", "1.1.0");
    require_signature(&repo);
    quality_commit(&repo, "w-002");
    let run = land(&repo, "w-002", "a-loosener");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("loosen-unsigned"), "{}", run.output());
}
