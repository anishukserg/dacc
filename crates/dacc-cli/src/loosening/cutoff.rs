//! Граница одобренных выдач прав — `admission_approved_through` в `dacc.toml`
//! (ADR-2026-061, работа w-admission-loosen). Выдача прав в коммите, который
//! равен границе или предок её, считается одобренной без приземления: так
//! проект принимает историю, прожитую до правила. Сама граница — не лазейка:
//! её добавление или перенос не к предку прежней — ручка ослабления, а коммит с
//! переносом сам требует приземления (`grants`).

use crate::config::Config;
use crate::git;
use std::path::Path;

/// Ключ границы в `dacc.toml`; ручка названа им.
pub(crate) const KEY: &str = "admission_approved_through";

/// Полный хэш коммита, на который указывает значение; `None` — не разрешается.
pub(crate) fn resolve(dir: &Path, value: &str) -> Option<String> {
    git::read(
        dir,
        &[
            "rev-parse",
            "--verify",
            "-q",
            &format!("{value}^{{commit}}"),
        ],
    )
}

/// Настройки двух сторон перехода `parent` → `commit` для ручек границ (`knobs` и
/// `review_through::knobs`). Настройка, которую нынешний разбор не принимает (ключ,
/// переименованный позже), ключа не задаёт. Нечитаемая прежняя сторона читается как «ключей
/// нет»: перенос границы на значение — ручка, и коммит после нечитаемого не прячет её.
/// Нечитаемая новая сторона ручки не даёт (`None`): ключ из неё не в силе, а следующий
/// читаемый коммит судится против неё как против «ключей нет». Так границу не провести мимо
/// приземления ни коммитом, который ломает разбор, ни коммитом, который его чинит.
pub(super) fn sides(dir: &Path, parent: &str, commit: &str) -> Option<(Config, Config)> {
    let new = Config::read_tree(dir, commit).ok()?;
    let old = Config::read_tree(dir, parent).unwrap_or_default();
    Some((old, new))
}

/// Ручка переноса границы одобренных выдач между двумя настройками.
pub(super) fn knobs(dir: &Path, old: &Config, new: &Config) -> Vec<String> {
    moved(
        dir,
        KEY,
        old.admission_approved_through.as_deref(),
        new.admission_approved_through.as_deref(),
    )
}

/// Ручка переноса границы-ключа `key` с `was` на `now`. Добавление и перенос вперёд
/// (не к предку прежней) ослабляют, перенос назад и снятие границы — нет.
/// Значение, которое не разрешить, не доказывает, что оно назад, — ручка. Так
/// считают обе границы: одобренных выдач и привязки ревью (`review_through`).
pub(super) fn moved(dir: &Path, key: &str, was: Option<&str>, now: Option<&str>) -> Vec<String> {
    let Some(now) = now else {
        return Vec::new();
    };
    if was == Some(now) {
        return Vec::new();
    }
    let backward = was
        .and_then(|was| Some((resolve(dir, was)?, resolve(dir, now)?)))
        .is_some_and(|(was, now)| git::succeeds(dir, &["merge-base", "--is-ancestor", &now, &was]));
    if backward {
        return Vec::new();
    }
    vec![format!("{key} moved ({} → {now})", was.unwrap_or("none"))]
}
