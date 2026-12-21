//! Коммиты работы (ADR-2026-079, работа w-review-binding-durable). Ритуал «содержимое
//! закоммичено, проверка называет его коммит, `work done` без путей» разносит
//! содержимое работы и коммит приземления: приземляемый коммит несёт один журнал.
//! Проверки, что судили только его, — право loosen и подпись ослабления
//! ([`crate::land_rights`]), RedBefore ([`crate::red_range`]), пустая работа —
//! судят коммиты работы.
//!
//! Коммиты работы — достижимые из родителя приземляемого (`<приземляемый>^`) без
//! слияний ([`commits`]; со слияниями — [`with_merges`], их приземление судит по ручкам
//! и покрывает), чьё сообщение несёт строку `Dacc-Work: <работа>`, и сам приземляемый
//! коммит. Не вся разность «основа..приземление»: между коммитами работы лежат
//! чужие — плановые, записи проверок, коммиты других работ, — и их изменения этой
//! работой не судятся. Это и граница: чужой коммит, без которого содержимое работы
//! не собирается, правилами работы не виден.

use crate::config::Config;
use crate::git::{self, Repo};
use crate::message_rules::{work_line, WORK_TRAILER};
use std::path::Path;

/// Коммиты работы `id` до приземляемого `landing` (его самого в списке нет), от
/// новых к старым. Нет родителя — пусто.
pub(crate) fn commits(repo: &Repo, landing: &str, id: &str) -> Vec<String> {
    listing(repo, landing, id, false)
}

/// Коммиты работы `id`, которые приземление `landing` судит по ручкам ослабления и покрывает:
/// [`commits`] и слияния с трейлером работы, достижимые из родителя приземления (находка 14 ревью
/// v-grant-landed-by-work). Слияние внутри работы при разрешении ослабляет, как всякий её коммит: его
/// судят теми же ручками против автоматического слияния родителей (`loosening::commit_knobs`), и
/// приземление, которое его судило, его покрывает ([`covers`]), в том числе при пересмотре границы
/// привязки ревью (`gate::journal_through`). Диапазон проверки тестов ([`crate::red_range`]) слияний
/// по-прежнему не берёт.
pub(crate) fn with_merges(repo: &Repo, landing: &str, id: &str) -> Vec<String> {
    listing(repo, landing, id, true)
}

fn listing(repo: &Repo, landing: &str, id: &str, merges: bool) -> Vec<String> {
    let trailer = format!("^{}$", work_line(id));
    let from = format!("{landing}^");
    let mut args = vec!["rev-list", "--topo-order"];
    if !merges {
        args.push("--no-merges");
    }
    args.extend(["--grep", &trailer, &from]);
    git::read(&repo.root, &args)
        .map(|list| list.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Работа коммита по его трейлеру `Dacc-Work`; `None` — трейлера нет или он пуст.
pub(crate) fn trailer_work(root: &Path, commit: &str) -> Option<String> {
    let body = git::read(root, &["log", "-1", "--format=%B", commit])?;
    body.lines().find_map(|line| {
        line.strip_prefix(WORK_TRAILER)
            .map(|work| work.trim().to_owned())
            .filter(|work| !work.is_empty())
    })
}

/// Приземление `landing` работы `work` покрывает коммит `commit`: это сам приземляемый коммит либо
/// коммит работы среди [`with_merges`] до него. Слияния с трейлером работы покрыты тем же набором,
/// который приземление судит по ручкам (`land_rights`, `loosening::commit_knobs`): судимое и
/// покрытое — один набор для выдач прав, переноса границы одобренных выдач и границы привязки ревью
/// (находка 2 ревью v-merge-loosening). `own` — работа трейлера `commit` (первого: сообщение с двумя
/// трейлерами принадлежит работе первого, а поиск в [`with_merges`] находит оба); `None` отключает
/// покрытие коммитами работы, и остаётся один приземляемый. Приземление без путей несёт один журнал,
/// и покрытие коммитами работы делает его равноправным приземлению с путями (ADR-2026-079). Судило ли
/// приземление эти коммиты, решает вызывающий: покрытие говорит о достижимости, а не о праве.
pub(crate) fn covers(
    repo: &Repo,
    landing: &str,
    work: &str,
    commit: &str,
    own: Option<&str>,
) -> bool {
    landing == commit
        || (own == Some(work)
            && with_merges(repo, landing, work)
                .iter()
                .any(|earlier| earlier == commit))
}

/// Пути коммита против его первого родителя: статус git (`A`, `M`, `D`) и путь.
/// У корневого коммита сравнивать не с чем — пусто.
pub(crate) fn changes(repo: &Repo, commit: &str) -> Vec<(String, String)> {
    let parent = format!("{commit}^");
    let exists = format!("{parent}^{{commit}}");
    if !git::succeeds(&repo.root, &["rev-parse", "--verify", "-q", &exists]) {
        return Vec::new();
    }
    let args = [
        "diff-tree",
        "-r",
        "--no-renames",
        "--name-status",
        "-z",
        &parent,
        commit,
    ];
    let listing = git::read(&repo.root, &args).unwrap_or_default();
    let mut fields = listing.split('\0');
    let mut found = Vec::new();
    while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
        found.push((status.to_owned(), path.to_owned()));
    }
    found
}

/// Коммит меняет файл вне каталога реестра: код, тесты, настройка.
pub(crate) fn outside_registry(repo: &Repo, commit: &str) -> bool {
    let registry = format!("{}/", repo.config.doc.trim_end_matches('/'));
    changes(repo, commit)
        .iter()
        .any(|(_, path)| !path.starts_with(&registry))
}

/// У работы есть содержимое: какой-то её коммит (или приземляемый) меняет путь,
/// кроме служебных ритуала (журнал, записи плана, замер трения) и записей
/// проверок. Работа без содержимого — одна регистрация — `work done` без путей не
/// приземляется.
pub(crate) fn has_content(repo: &Repo, landing: &str, id: &str) -> bool {
    let config: &Config = &repo.config;
    let reviews = format!("{}/review/", config.doc);
    std::iter::once(landing.to_owned())
        .chain(commits(repo, landing, id))
        .flat_map(|commit| changes(repo, &commit))
        .any(|(_, path)| {
            !crate::metrics::history::is_service(&path, config) && !path.starts_with(&reviews)
        })
}
