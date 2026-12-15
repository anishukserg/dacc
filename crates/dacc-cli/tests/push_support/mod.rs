//! Подставки проверки до push: удалённый репозиторий без сети и запуск
//! `push-check` по вершине, как если бы git отправлял её на известную удалённую
//! вершину (работа w-push-check).
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 14 мест на 2026-12-15")]

use crate::common::{Run, TempRepo};

/// Нулевой идентификатор: удалённой вершины нет.
pub const ZERO: &str = "0000000000000000000000000000000000000000";

/// В репозитории настроен удалённый `origin` (пути на диске, до него никто не
/// ходит) и его ветка стоит на `remote_tip`. Нулевой id и id, которого нет в
/// репозитории, ветки не трогают: удалённая вершина неизвестна, а другие ссылки
/// удалённого остаются, как были.
pub fn remote_at(repo: &TempRepo, remote_tip: &str) {
    if repo.git_code(&["remote", "get-url", "origin"]) != 0 {
        repo.git(&["remote", "add", "origin", "/nonexistent/origin.git"]);
    }
    if remote_tip != ZERO
        && repo.git_code(&["cat-file", "-e", &format!("{remote_tip}^{{commit}}")]) == 0
    {
        repo.git(&["update-ref", "refs/remotes/origin/master", remote_tip]);
    }
}

/// Забывает ветку удалённого: у репозитория нет известной удалённой вершины.
pub fn forget_remote(repo: &TempRepo) {
    repo.git_code(&["update-ref", "-d", "refs/remotes/origin/master"]);
}

/// `push-check origin --tip <tip>` при удалённой вершине `remote_tip`; прежние
/// вердикты забыты, каждый вызов судит диапазон заново.
pub fn check(repo: &TempRepo, tip: &str, remote_tip: &str) -> Run {
    let _ = std::fs::remove_file(repo.path(".git/dacc-push-verdicts"));
    check_keeping(repo, tip, remote_tip)
}

/// То же, но с вердиктами прежних вызовов: судятся коммиты без вердикта.
pub fn check_keeping(repo: &TempRepo, tip: &str, remote_tip: &str) -> Run {
    remote_at(repo, remote_tip);
    repo.tool(&["push-check", "origin", "--tip", tip])
}

/// Коммит всех изменений с сообщением, которое проходит проверку основания:
/// дерево получает таксономию и работу `w-001` (если их нет), тема — `subject`
/// в форме `[CHORE](cli): …`. Возвращает хэш коммита.
pub fn commit(repo: &TempRepo, subject: &str) -> String {
    if !repo.path("doc/taxonomy.rs").exists() {
        repo.write(
            "doc/taxonomy.rs",
            "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n",
        );
        repo.write("doc/work/w-001.rs", "work\n");
    }
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        &format!("[CHORE](cli): {subject}"),
        "-m",
        "Dacc-Work: w-001",
    ]);
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

/// Хук `.githooks/pre-push` на sh и git без cargo.
pub const HOOK: &str = include_str!("../../../../.githooks/pre-push");

/// Версия инструмента тестов — она же в корневом Cargo.toml дерева с хуком.
pub const TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Корневой Cargo.toml с версией инструмента и хук в `.githooks/pre-push`.
pub fn install_hook(repo: &TempRepo, version: &str) {
    repo.write(
        "Cargo.toml",
        &format!("[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"{version}\"\nedition = \"2021\"\n"),
    );
    repo.executable(".githooks/pre-push", HOOK);
}

/// Строки стандартного ввода хука: `<ссылка> <локальный> <ссылка> <удалённый>`.
pub fn lines(refs: &[(&str, &str, &str)]) -> String {
    refs.iter()
        .map(|(reference, local, remote)| format!("{reference} {local} {reference} {remote}\n"))
        .collect()
}

/// Хук в обоих видах — подкоманда `hook pre-push` и sh — на один и тот же ввод
/// и те же аргументы: `first` — имя удалённого или адрес, `url` — адрес.
pub fn both(
    repo: &TempRepo,
    first: &str,
    url: &str,
    refs: &[(&str, &str, &str)],
) -> [(&'static str, Run); 2] {
    both_input(repo, first, url, &lines(refs))
}

/// То же на готовый ввод: ссылки локальная и удалённая могут различаться.
pub fn both_input(
    repo: &TempRepo,
    first: &str,
    url: &str,
    input: &str,
) -> [(&'static str, Run); 2] {
    [
        (
            "rust",
            repo.tool_with_input(&["hook", "pre-push", first, url], input),
        ),
        (
            "sh",
            repo.system_program("sh", &[".githooks/pre-push", first, url], input),
        ),
    ]
}

/// Заголовок файла вердиктов для списка внешних имён репозитория сейчас.
pub fn names_header(repo: &TempRepo) -> String {
    let list = repo.path(".git/info/dacc-external-names");
    let nonempty = std::fs::metadata(&list).is_ok_and(|meta| meta.len() > 0);
    let hash = if nonempty {
        repo.git(&["hash-object", "--no-filters", &list.to_string_lossy()])
            .trim()
            .to_owned()
    } else {
        "none".to_owned()
    };
    format!("# names {hash}")
}

/// Файл вердиктов, как его пишет `push-check`: заголовок и строки. Подставка
/// теста, не инструмент.
pub fn seed_verdicts(repo: &TempRepo, version: &str, commits: &[&str], tips: &[&str]) {
    let mut text = format!("{}\n", names_header(repo));
    for sha in commits {
        text.push_str(&format!("{sha} {version}\n"));
    }
    for sha in tips {
        text.push_str(&format!("{sha} {version} tip\n"));
    }
    std::fs::write(repo.path(".git/dacc-push-verdicts"), text).expect("вердикты записаны");
}
