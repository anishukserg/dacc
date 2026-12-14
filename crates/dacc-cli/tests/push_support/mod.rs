//! Подставки проверки до push: удалённый репозиторий без сети и запуск
//! `push-check` по вершине, как если бы git отправлял её на известную удалённую
//! вершину (работа w-push-check).
#![allow(dead_code)]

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
