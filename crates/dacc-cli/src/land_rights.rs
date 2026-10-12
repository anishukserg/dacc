//! Права профиля при приземлении работы (`work land`).
//!
//! Приземление — отдельное право профиля, не сводимое к авторству
//! (w-landing-right-enforced). Ослабление храповика — ещё одно право,
//! `loosen` (ADR-2026-061, работа w-loosen-right): коммит работы сравнивается
//! с первым родителем, и если он ослабляет ручки, приземляет его только
//! профиль с правом. Настройка `loosen_requires_signature` дополнительно
//! требует подписанного коммита (`git verify-commit`) — даже при праве.
//!
//! Права решают по дереву родителя приземляемого коммита
//! (l-admission-self-grant): профиль, выдавший право себе самим коммитом,
//! этим коммитом права не получает. `work land` берёт `commit^`, `work done` —
//! HEAD, родителя будущего коммита; у корневого коммита родителя нет, и он не
//! приземляется: доверять его собственному дереву нельзя. Что такое права в
//! силе, решает `admission::rights_in_force`: выдача права, не приземлённая
//! держателем права, в силе не считается.
//!
//! Профиль объявляет сам исполнитель (`DACC_EXECUTOR`): право не аттестует,
//! кто исполнил. Подпись — единственная часть проверки, которую профиль не
//! подделывает словом.

use crate::access::admission::{self, Admission};
use crate::code;
use crate::git::{self, Repo};
use crate::loosening;
use crate::work::{refused, short, usage, Refusal};

/// Сколько ручек называть в тексте отказа.
const NAMED: usize = 5;

/// Права на приземление коммита `commit` работы `id`; первый же отказ — итог.
/// Успех возвращает профиль, чьи права проверены: журнал называет его
/// исполнителем события (w-landing-executor). Профиль непуст — незаявленный
/// профиль права не получает.
pub(crate) fn check(repo: &Repo, id: &str, commit: &str) -> Result<String, Refusal> {
    let doc = repo.root.join(&repo.config.doc);
    let before = records_before(repo, commit)?;
    let landing = admission::right(&doc, before.clone(), "landing");
    if !landing.allowed {
        return Err(refused(
            code::LANDING_DENIED,
            format!(
                "work {id} is not landed without the landing right: profile {}: {}",
                profile(&landing),
                landing.reason
            ),
        ));
    }
    let knobs = loosening::commit_knobs(&repo.root, commit).map_err(|error| {
        usage(
            code::TREE_NOT_READ,
            format!(
                "the loosening of commit {} cannot be computed: {error}",
                short(commit)
            ),
        )
    })?;
    if knobs.is_empty() {
        return Ok(landing.profile);
    }
    let loosen = admission::right(&doc, before, "loosen");
    if !loosen.allowed {
        return Err(refused(
            code::LOOSEN_DENIED,
            format!(
                "work {id} loosens the ratchet and is not landed without the loosen right: profile {}: {} ({})",
                profile(&loosen),
                loosen.reason,
                named(&knobs)
            ),
        ));
    }
    if repo.config.loosen_requires_signature
        && !git::succeeds(&repo.root, &["verify-commit", commit])
    {
        return Err(refused(
            code::LOOSEN_UNSIGNED,
            format!(
                "work {id} loosens the ratchet ({}) and loosen_requires_signature is set: commit {} is not signed with a verifiable signature",
                named(&knobs),
                short(commit)
            ),
        ));
    }
    Ok(landing.profile)
}

/// Права в силе перед коммитом: у корневого коммита родителя нет, и он не
/// приземляется, остальные читают [`admission::rights_in_force`] на `commit^`.
fn records_before(repo: &Repo, commit: &str) -> Result<admission::Records, Refusal> {
    let parent = format!("{commit}^");
    let exists = format!("{parent}^{{commit}}");
    if !git::succeeds(&repo.root, &["rev-parse", "--verify", "-q", &exists]) {
        return Err(refused(
            code::ROOT_NOT_LANDED,
            format!(
                "commit {} has no parent: the rights in force before it cannot be read, and a root commit is not landed",
                short(commit)
            ),
        ));
    }
    admission::rights_in_force(repo, &parent)
}

/// Профиль для текста отказа: незаявленный называется `none`.
fn profile(admission: &Admission) -> String {
    if admission.profile.is_empty() {
        "none".to_owned()
    } else {
        admission.profile.clone()
    }
}

/// Первые ручки текстом: остальные считаются.
fn named(knobs: &[String]) -> String {
    let mut text = knobs
        .iter()
        .take(NAMED)
        .cloned()
        .collect::<Vec<_>>()
        .join("; ");
    if knobs.len() > NAMED {
        text.push_str(&format!("; and {} more", knobs.len() - NAMED));
    }
    text
}
