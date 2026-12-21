//! Отказ настройки несёт свой код и исправление (работа w-config-refusal-code,
//! решение 64): неизвестный или переименованный ключ `dacc.toml` отвергается
//! кодом `config-key`, а не `repo-not-discovered`, и строка `fix:` ведёт к
//! правке файла, а не «внутрь репозитория git».

use crate::common;

use common::TempRepo;

/// Репозиторий git с одним файлом настройки.
fn repo_with_config(name: &str, text: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("dacc.toml", text);
    repo
}

/// Переименованный ключ: код `config-key`, исправление называет новый ключ.
#[test]
fn a_renamed_config_key_is_refused_with_config_key_and_names_the_new_key() {
    let repo = repo_with_config("config-code-renamed", "wip_limit = \"2\"\n");
    let run = repo.tool(&["work", "state", "--format", "json"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.stdout.contains("\"code\":\"config-key\""),
        "{}",
        run.output()
    );
    assert!(
        !run.stdout.contains("repo-not-discovered"),
        "{}",
        run.output()
    );
    let fix = run
        .stdout
        .split("\"fix\":\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("в ответе есть fix");
    assert!(fix.contains("verification_capacity"), "{fix}");
    assert!(!fix.contains("git repository"), "{fix}");
}

/// Неизвестный ключ: тот же код, исправление отсылает к файлу настройки.
#[test]
fn an_unknown_config_key_is_refused_with_config_key() {
    let repo = repo_with_config("config-code-unknown", "docs = \"registry\"\n");
    let run = repo.tool(&["work", "state"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(run.verdict().contains("[config-key]"), "{}", run.output());
    assert!(run.stderr.contains("fix:") || run.stdout.contains("fix:"));
    assert!(!run.output().contains("git repository"), "{}", run.output());
    assert!(run.output().contains("dacc.toml"), "{}", run.output());
}
