//! DACC читает git как данные: настройка пользователя, которая меняет форму вывода
//! (`log.showSignature` добавляет в вывод строки проверки подписи), не должна менять
//! то, что инструмент разбирает. Подпись не требует ключа: заголовок `gpgsig` дописан
//! в коммит вручную, а проверку подписи исполняет заглушка из `gpg.program`.

mod common;

use common::TempRepo;

/// Коммит с заголовком `gpgsig`: подпись в нём ненастоящая, git узнаёт подписанный
/// коммит по заголовку.
fn sign_head(repo: &TempRepo) {
    let raw = repo.git(&["cat-file", "commit", "HEAD"]);
    let (header, message) = raw.split_once("\n\n").expect("заголовок и сообщение");
    let signed = format!(
        "{header}\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n iQEzBAABCAAdFiEEfakefakefakefakefakefakefakefakefakeFAKE\n =ABCD\n -----END PGP SIGNATURE-----\n\n{message}"
    );
    let file = repo.outside("signed-commit.txt", &signed);
    let sha = repo
        .git(&[
            "hash-object",
            "-t",
            "commit",
            "-w",
            file.to_str().expect("путь"),
        ])
        .trim()
        .to_owned();
    repo.git(&["reset", "-q", "--hard", &sha]);
}

/// Заглушка проверки подписи: печатает свою строку так, как печатает gpg, и
/// отвечает отказом.
fn stub_gpg(repo: &TempRepo) {
    repo.executable(
        "stub-gpg",
        "#!/bin/sh\necho 'gpg: stub-report' >&2\nexit 1\n",
    );
    let path = repo.path("stub-gpg");
    repo.git(&["config", "gpg.program", path.to_str().expect("путь")]);
}

/// `log.showSignature = true` вклеивает отчёт проверки подписи перед текстом
/// сообщения подписанного коммита: тема коммита становилась бы строкой gpg, и
/// проверка основания отказывала бы честному коммиту.
#[test]
fn a_signature_report_does_not_enter_a_commit_message() {
    let repo = TempRepo::new("git-data-signature");
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n",
    );
    repo.write("doc/work/w-001.rs", "work\n");
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-001",
    ]);
    let base = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    repo.write("a.txt", "a\n");
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[FEAT](cli): первый",
        "-m",
        "Dacc-Work: w-001",
    ]);
    sign_head(&repo);
    stub_gpg(&repo);
    repo.git(&["config", "log.showSignature", "true"]);
    let shown = repo.git(&["log", "-1", "--format=%s"]);
    assert!(shown.starts_with("gpg: stub-report"), "контроль: {shown}");

    let run = repo.tool(&["msg-check", "--range", &format!("{base}..HEAD")]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "MSG-CHECK OK (1)", "{}", run.output());
}
