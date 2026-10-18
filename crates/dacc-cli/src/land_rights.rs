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
//! Единственное исключение — начальное приземление (w-admission-bootstrap,
//! `admission::bootstrap`): проект, у которого ключа `admission_approved_through`
//! не было ни в одном коммите, приземляет работу, вводящую этот ключ, правами из
//! её собственного дерева. Без него проект, перешедший с версии до правила, не
//! приземлил бы ничего.
//!
//! Профиль объявляет сам исполнитель (`DACC_EXECUTOR`): право не аттестует,
//! кто исполнил. Подпись — единственная часть проверки, которую профиль не
//! подделывает словом.

use crate::access::admission::{self, Admission};
use crate::access::bootstrap;
use crate::code;
use crate::git::{self, Repo};
use crate::loosening;
use crate::work::{refused, short, usage, Refusal};

/// Сколько ручек называть в тексте отказа.
const NAMED: usize = 5;

/// Итог проверки прав: профиль, чьи права проверены (журнал называет его
/// исполнителем события, w-landing-executor), и признак начального приземления.
pub(crate) struct Landing {
    pub(crate) executor: String,
    pub(crate) bootstrap: bool,
}

/// Права на приземление коммита `commit` работы `id`; первый же отказ — итог.
/// Профиль непуст — незаявленный профиль права не получает.
///
/// Права берутся из дерева родителя. Если так приземлить нельзя из-за самих прав
/// (нет права, неприземлённая выдача) и начальное приземление применимо (ключа
/// границы не было в истории, коммит его вводит), права читаются из дерева
/// коммита; отказ по родителю остаётся итогом, если и там права не хватает.
pub(crate) fn check(repo: &Repo, id: &str, commit: &str) -> Result<Landing, Refusal> {
    let parent = parent_of(repo, commit)?;
    let normal = admission::rights_in_force(repo, &parent)
        .and_then(|before| verify(repo, id, commit, before));
    let refusal = match normal {
        Ok(executor) => {
            return Ok(Landing {
                executor,
                bootstrap: false,
            })
        }
        Err(refusal) if opens_bootstrap(refusal.code()) => refusal,
        Err(refusal) => return Err(refusal),
    };
    let Some(own) = bootstrap::records(repo, commit, &parent)? else {
        return Err(refusal);
    };
    match verify(repo, id, commit, own) {
        Ok(executor) => Ok(Landing {
            executor,
            bootstrap: true,
        }),
        // Подпись нужна и начальному приземлению: её отказ называет причину.
        Err(unsigned) if unsigned.code() == code::LOOSEN_UNSIGNED => Err(unsigned),
        Err(_) => Err(refusal),
    }
}

/// Отказ по самим правам: единственные, которые начальное приземление способно
/// снять. Остальные (корень, дерево не читается) от прав не зависят.
fn opens_bootstrap(refusal: &str) -> bool {
    [
        code::UNLANDED_GRANT,
        code::LANDING_DENIED,
        code::LOOSEN_DENIED,
    ]
    .contains(&refusal)
}

/// Проверка прав профиля по записям `before`: приземление, а для ослабляющего
/// коммита — loosen и подпись, если настройка её требует.
fn verify(
    repo: &Repo,
    id: &str,
    commit: &str,
    before: admission::Records,
) -> Result<String, Refusal> {
    let doc = repo.root.join(&repo.config.doc);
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

/// Ревизия родителя: у корневого коммита родителя нет, и он не приземляется,
/// права до него читать не из чего.
fn parent_of(repo: &Repo, commit: &str) -> Result<String, Refusal> {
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
    Ok(parent)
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
