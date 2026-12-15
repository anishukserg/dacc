//! Помощники сценариев яруса записей (ADR-2026-077, работа
//! w-gate-records-tier): репозиторий с хуком pre-commit, попытка коммита с
//! выводом хука и пробное рабочее пространство, где реестр — член.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 7 мест на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 23 места на 2026-12-15")]

use super::{clean, minimal_crate_files, TempRepo, BIN, PROBE_RUST};
use std::fs;
use std::os::unix::fs::PermissionsExt;

/// Событие started в записи журнала.
pub const STARTED: &str =
    "[[events]]\nevent = \"started\"\nwork = \"w-001\"\nat = \"2026-10-10T10:00:00Z\"\n";

/// Событие landed работы w-001 в записи журнала.
pub const LANDED: &str = "[[events]]\nevent = \"landed\"\nwork = \"w-001\"\nat = \"2026-10-10T10:00:00Z\"\ncommit = \"self\"\ntree = \"0000000000000000000000000000000000000000\"\n";

/// Хук pre-commit лежит рядом с репозиторием, а не в нём: файл хука в дереве
/// был бы путём коммита вне яруса записей.
pub fn install_hook(repo: &TempRepo) {
    let hooks = repo.beside("hooks");
    fs::create_dir_all(&hooks).expect("каталог хуков");
    let hook = hooks.join("pre-commit");
    fs::write(&hook, format!("#!/bin/sh\nexec '{BIN}' hook pre-commit\n")).expect("хук записан");
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("права хука");
    repo.git(&[
        "config",
        "core.hooksPath",
        hooks.to_str().expect("путь в UTF-8"),
    ]);
}

/// Репозиторий без коммитов, с хуком pre-commit.
pub fn hooked_empty(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    install_hook(&repo);
    repo
}

/// Репозиторий с хуком pre-commit; файлы `base` закоммичены, база — мимо хука.
pub fn hooked(name: &str, base: &[(&str, &str)]) -> TempRepo {
    let repo = hooked_empty(name);
    for (path, text) in base {
        repo.write(path, text);
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "база"]);
    repo
}

/// Попытка коммита индекса: код возврата git и весь вывод хука.
pub fn attempt(repo: &TempRepo, env: &[(&str, &str)]) -> (i32, String) {
    let output = clean("git")
        .envs(env.iter().copied())
        .current_dir(&repo.root)
        .args(["commit", "-q", "-m", "попытка"])
        .output()
        .expect("git не запустился");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    (output.status.code().unwrap_or(-1), text)
}

/// Ярус, который выбрал хук: строка `pre-commit: <ярус> tier — …` вывода.
pub fn chosen(output: &str) -> &str {
    output
        .lines()
        .find(|line| {
            line.starts_with("pre-commit: records tier")
                || line.starts_with("pre-commit: commit tier")
        })
        .unwrap_or("no tier line")
}

/// Правка рабочего дерева `apply`, затем попытка коммита всего индекса; дерево
/// возвращается к HEAD, чтобы следующий сценарий начинался с той же базы.
pub fn try_change(repo: &TempRepo, apply: impl FnOnce(&TempRepo)) -> String {
    try_change_env(repo, &[], apply)
}

/// То же с переменными окружения коммита.
pub fn try_change_env(
    repo: &TempRepo,
    env: &[(&str, &str)],
    apply: impl FnOnce(&TempRepo),
) -> String {
    apply(repo);
    repo.git(&["add", "-A"]);
    let (code, output) = attempt(repo, env);
    assert_ne!(
        code, 0,
        "the gate of the probe has no Cargo.toml and must refuse:\n{output}"
    );
    repo.git(&["reset", "-q", "--hard", "HEAD"]);
    repo.git(&["clean", "-fdq"]);
    output
}

/// Удаление идёт командой git: оно сразу в индексе.
pub fn remove(repo: &TempRepo, path: &str) {
    repo.git(&["rm", "-q", "-f", path]);
}

/// Переименование командой git; каталог назначения создаётся.
pub fn rename(repo: &TempRepo, from: &str, to: &str) {
    let target = repo.path(to);
    fs::create_dir_all(target.parent().expect("у пути есть каталог")).expect("каталог назначения");
    repo.git(&["mv", from, to]);
}

/// Пробное рабочее пространство: реестр `doc` (пакет `reg`) — член; `app`
/// зависит от него обычной зависимостью, `devapp` — dev-зависимостью, `other`
/// не зависит. Тесты всех четырёх проходят, `Cargo.lock` порождён cargo.
pub fn workspace(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"doc\", \"app\", \"devapp\", \"other\"]\n",
    );
    repo.write(
        "rust-toolchain.toml",
        &format!("[toolchain]\nchannel = \"{PROBE_RUST}\"\n"),
    );
    let manifest = |name: &str, deps: &str| {
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"{PROBE_RUST}\"\nlicense = \"MIT\"\n{deps}"
        )
    };
    repo.write(
        "doc/Cargo.toml",
        &format!("{}\n[lib]\npath = \"lib.rs\"\n", manifest("reg", "")),
    );
    repo.write("doc/lib.rs", REG);
    repo.write(
        "app/Cargo.toml",
        &manifest("app", "\n[dependencies]\nreg = { path = \"../doc\" }\n"),
    );
    repo.write("app/src/lib.rs", APP);
    repo.write("app/tests/doubled.rs", APP_TEST);
    repo.write(
        "devapp/Cargo.toml",
        &manifest(
            "devapp",
            "\n[dev-dependencies]\nreg = { path = \"../doc\" }\n",
        ),
    );
    repo.write(
        "devapp/src/lib.rs",
        "//! Dev-only consumer of the registry.\n",
    );
    repo.write("devapp/tests/value.rs", DEVAPP_TEST);
    repo.write("other/Cargo.toml", &manifest("other", ""));
    repo.write("other/src/lib.rs", "//! Independent member.\n");
    repo.write("other/tests/fine.rs", OTHER_TEST);
    repo.write("dacc.toml", "doctest_floor = \"0\"\n");
    let lock = clean("cargo")
        .current_dir(&repo.root)
        .args(["generate-lockfile", "--offline"])
        .output()
        .expect("cargo не запустился");
    assert!(
        lock.status.success(),
        "{}",
        String::from_utf8_lossy(&lock.stderr)
    );
    repo
}

/// Реестр пробного пространства.
pub const REG: &str = "//! Registry probe.\n\n/// Значение.\npub fn value() -> u32 {\n    1\n}\n";

/// Зависимый крейт: обычная зависимость от реестра.
pub const APP: &str =
    "//! Consumer of the registry.\n\n/// Удвоенное значение.\npub fn doubled() -> u32 {\n    reg::value() * 2\n}\n";

pub const APP_TEST: &str =
    "#[test]\nfn doubled_is_two() {\n    assert_eq!(app::doubled(), 2);\n}\n";

pub const DEVAPP_TEST: &str = "#[test]\nfn value_is_one() {\n    assert_eq!(reg::value(), 1);\n}\n";

pub const OTHER_TEST: &str = "#[test]\nfn fine() {}\n";

/// Тест, который падает.
pub const FAILING_TEST: &str = "#[test]\nfn broken() {\n    panic!(\"must be seen\");\n}\n";

/// Код, на который clippy с `-D warnings` отказывает (`needless_return`).
pub const CLIPPY_FAIL: &str =
    "//! Probe.\n\n/// Значение.\npub fn value() -> u32 {\n    return 1;\n}\n";

/// Пробный крейт из одного пакета на `minimal_crate_files` — для сценариев,
/// где реестр не член рабочего пространства: `doc` держит собственное
/// рабочее пространство.
pub fn detached_registry(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write(
        "doc/Cargo.toml",
        &format!(
            "[package]\nname = \"detached\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"{PROBE_RUST}\"\nlicense = \"MIT\"\n\n[lib]\npath = \"lib.rs\"\n\n[workspace]\n"
        ),
    );
    repo.write("doc/lib.rs", "//! Detached registry.\n");
    repo.write("tests/broken.rs", FAILING_TEST);
    repo
}

/// Файлы крейта документов вне рабочего пространства: журнал сворачивает его
/// сборка, а хук проверяет её у коммита одного журнала.
pub fn detached_doc_files() -> [(&'static str, &'static str); 3] {
    [
        (
            "doc/Cargo.toml",
            "[package]\nname = \"docprobe\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"lib.rs\"\n\n[workspace]\n",
        ),
        ("doc/lib.rs", "//! Doc probe.\n"),
        (
            "doc/Cargo.lock",
            "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"docprobe\"\nversion = \"0.1.0\"\n",
        ),
    ]
}

/// Файлы обычных доказательств репозитория: прямо в `dacc-proofs`. Их читает
/// всякая версия инструмента, в том числе та, что про ярус записей не знает.
pub fn ordinary_proofs(repo: &TempRepo) -> Vec<std::path::PathBuf> {
    files_in(&repo.path(".git/dacc-proofs"))
}

/// Файлы доказательств яруса записей: подкаталог `dacc-proofs/records`, которого
/// старая версия не читает.
pub fn records_proofs(repo: &TempRepo) -> Vec<std::path::PathBuf> {
    files_in(&repo.path(".git/dacc-proofs/records"))
}

fn files_in(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files: Vec<std::path::PathBuf> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.is_file())
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
}

/// Рабочее пространство яруса тестов коммита (ADR-2026-084): ключ `commit_test_profile = "fast"`,
/// профиль `fast` без бинаря `boom` (в нём падающий тест) и без теста `left_out` бинаря `pair`;
/// закоммичено мимо хуков, как в `records_tier_gate`. `Some(false)` у `with_key` — без ключа.
pub fn tiered_workspace(name: &str, with_key: bool) -> TempRepo {
    let repo = workspace(name);
    repo.write("other/tests/boom.rs", FAILING_TEST);
    repo.write(
        "other/tests/pair.rs",
        "#[test]\nfn kept() {}\n\n#[test]\nfn left_out() {}\n",
    );
    repo.write(
        ".config/nextest.toml",
        "[profile.fast]\ndefault-filter = 'not (binary_id(=other::boom) | test(left_out))'\n",
    );
    if with_key {
        let config = fs::read_to_string(repo.path("dacc.toml")).expect("dacc.toml");
        repo.write(
            "dacc.toml",
            &format!("{config}commit_test_profile = \"fast\"\n"),
        );
    }
    repo.write(".gitignore", "target/\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "база"]);
    repo
}
