//! Права профиля при приземлении работы (`work land`).
//!
//! Приземление — отдельное право профиля, не сводимое к авторству
//! (w-landing-right-enforced). Ослабление храповика — ещё одно право,
//! `loosen` (ADR-2026-061, работа w-loosen-right): коммит работы сравнивается
//! с первым родителем, и если он ослабляет ручки, приземляет его только
//! профиль с правом. Настройка `loosen_requires_signature` дополнительно
//! требует подписанного коммита (`git verify-commit`) — даже при праве.
//!
//! Ослабляют не только приземляемый коммит, но и коммиты работы до него
//! (ADR-2026-079): приземляемый коммит `work done` без путей несёт один журнал.
//! Ручки — объединение по приземляемому коммиту и по каждому коммиту работы
//! ([`crate::work_range::with_merges`]: достижимые из родителя, с трейлером
//! `Dacc-Work: <работа>`, слияния с ним тоже), каждый против своего первого родителя, а
//! слияние — против каждого; право loosen требуется, если объединение не пусто. Подпись
//! стоит на коммите, который ослабляет: неподписанный ослабляющий коммит работы отказывает
//! так же, как приземляемый. Границы: чужой коммит без трейлера работы не судится, а
//! начальное приземление (ниже) судит ослабление только приземляемого коммита: выдачи,
//! которые оно утверждает, лежат в коммитах до него.
//!
//! Слияние (приземляемое `work land --commit <слияние>` или среди коммитов работы)
//! сравнивается с автоматическим слиянием своих родителей, а не с одним из них: его ручки — всё,
//! чем его дерево шире опорного, по каждой ручке перечня (`loosening::commit_knobs`,
//! `loosening::reference`, работа w-merge-loosening); выдачи прав и перенос границы среди них те
//! же, по которым приземление слияния одобряет выдачу (`unlanded_grant`). Правка при
//! разрешении слияния — ослабление, как правка обычного коммита, и без права loosen слияние
//! не приземлить. Слияния работы судятся здесь и покрываются приземлением той же работы
//! (`work_range::covers`): судимое и одобренное — один набор.
//!
//! Права решают по дереву родителя приземляемого коммита
//! (l-admission-self-grant): профиль, выдавший право себе самим коммитом,
//! этим коммитом права не получает. `work land` берёт `commit^`, `work done` —
//! HEAD, родителя будущего коммита; у корневого коммита родителя нет, и он не
//! приземляется: доверять его собственному дереву нельзя. Что такое права в
//! силе, решает `admission::rights_in_force`: выдача права, не приземлённая
//! держателем права, в силе не считается. Выдачи и перенос границы коммитов самой работы
//! (находка 7 ревью v-grant-landed-by-work) судит это же приземление (`loosening_commits`):
//! права читает `landings::rights_for_landing` без них. Они не отказывают приземление как
//! неприземлённые и не служат исполнителю правом: права и граница читаются так, как если бы коммитов
//! работы не было в истории (принцип `landings::rights_for_landing`: что внесла работа, не
//! считается, что сделали другие работы, остаётся). Без этого ритуал решения 79 не приземлил бы
//! перенос границы своей работы (родитель приземления уже несёт его неприземлённым), а профиль
//! без loosen, выдавший себе право ранним коммитом работы, приземлил бы её.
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

use crate::access::admission::Admission;
use crate::access::bootstrap;
use crate::code;
use crate::git::{self, Repo};
use crate::landings::Rights;
use crate::loosening::{self, Judgement};
use crate::message_rules::work_line;
use crate::render::head_and_count;
use crate::work::{refused, short, usage, Refusal};
use std::path::Path;

/// Начало шага калитки, который перепроверяет приземление из журнала теми же
/// проверками (работа w-gate-landing-recheck): по нему видно, что отказ нашла
/// калитка, и подсказка исправления говорит о журнале, а не о профиле команды.
pub(crate) const RECHECK_STEP: &str = "journal landing recheck";

/// Сколько ручек называть в тексте отказа.
const NAMED: usize = 5;

/// Итог проверки прав: профиль, чьи права проверены (журнал называет его
/// исполнителем события, w-landing-executor), и признак начального приземления.
pub(crate) struct Landing {
    pub(crate) executor: String,
    pub(crate) bootstrap: bool,
}

/// Права на приземление коммита `commit` работы `id`; первый же отказ — итог. Свежее приземление
/// (`work land`, `work done`) — новое решение инструмента: ручки судятся все, какое бы закрепление
/// ни стояло в дереве ([`Judgement::Fresh`]).
/// Профиль непуст — незаявленный профиль права не получает.
///
/// Права берутся из дерева родителя. Если так приземлить нельзя из-за самих прав
/// (нет права, неприземлённая выдача) и начальное приземление применимо (ключа
/// границы не было в истории, коммит его вводит), права читаются из дерева
/// коммита; отказ по родителю остаётся итогом, если и там права не хватает.
pub(crate) fn check(repo: &Repo, id: &str, commit: &str) -> Result<Landing, Refusal> {
    let profile = crate::executor::profile(&repo.root.join(&repo.config.doc));
    check_as(repo, id, commit, profile.as_deref(), Judgement::Fresh)
}

/// То же для исполнителя `profile`: профиль, записанный в событии журнала,
/// а не объявленный процессом. Так калитка перепроверяет приземление теми же
/// проверками, что команда (работа w-gate-landing-recheck), но по закреплению дерева каждого коммита:
/// `judgement` = [`Judgement::History`] не судит ручками, введёнными позже закрепления
/// (работа w-loosening-knob-since).
pub(crate) fn check_as(
    repo: &Repo,
    id: &str,
    commit: &str,
    profile: Option<&str>,
    judgement: Judgement,
) -> Result<Landing, Refusal> {
    let parent = parent_of(repo, commit)?;
    let normal =
        crate::landings::rights_for_landing(repo, commit, id, profile).and_then(|before| {
            verify(
                repo,
                id,
                commit,
                profile,
                &before,
                Judged {
                    work_commits: true,
                    judgement,
                },
            )
        });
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
    match verify(
        repo,
        id,
        commit,
        profile,
        &Rights::single(own),
        Judged {
            work_commits: false,
            judgement,
        },
    ) {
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

/// Что судит приземление: коммиты работы до приземляемого (начальное приземление их не судит) и чьим
/// решением ([`Judgement`]): `work land` и `work done` судят свежо, перепроверка журнала в калитке — по
/// закреплению дерева.
#[derive(Clone, Copy)]
struct Judged {
    work_commits: bool,
    judgement: Judgement,
}

/// Проверка прав профиля по записям `before`: приземление, а для ослабляющего
/// коммита — loosen и подпись, если настройка её требует. `judged` — судить ли и
/// коммиты работы до приземляемого (начальное приземление их не судит: выдачи,
/// которые оно утверждает, лежат именно там) и чьим решением.
fn verify(
    repo: &Repo,
    id: &str,
    commit: &str,
    executor: Option<&str>,
    before: &Rights,
    judged: Judged,
) -> Result<String, Refusal> {
    let landing = before.right(executor, "landing");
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
    let loosening = loosening_commits(repo, id, commit, judged)?;
    if loosening.is_empty() {
        return Ok(landing.profile);
    }
    let mut knobs: Vec<String> = Vec::new();
    for knob in loosening.iter().flat_map(|(_, knobs)| knobs) {
        if !knobs.contains(knob) {
            knobs.push(knob.clone());
        }
    }
    let loosen = before.right(executor, "loosen");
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
    // Подпись стоит на коммите, который ослабляет: приземляемый или более ранний коммит работы.
    for (at, knobs) in &loosening {
        if repo.config.loosen_requires_signature
            && !git::succeeds(&repo.root, &["verify-commit", at])
        {
            return Err(refused(
                code::LOOSEN_UNSIGNED,
                format!(
                    "work {id} loosens the ratchet ({}) and loosen_requires_signature is set: commit {} is not signed with a verifiable signature",
                    named(knobs),
                    short(at)
                ),
            ));
        }
    }
    Ok(landing.profile)
}

/// Коммиты, ослабляющие храповик, с их ручками: приземляемый коммит и коммиты
/// работы до него ([`crate::work_range`]), каждый против своего родителя. Ритуал
/// «содержимое закоммичено, `work done` без путей» оставляет приземляемому коммиту
/// журнал, и ослабление лежит в коммите содержимого (ADR-2026-079).
fn loosening_commits(
    repo: &Repo,
    id: &str,
    commit: &str,
    judged: Judged,
) -> Result<Vec<(String, Vec<String>)>, Refusal> {
    let mut found = Vec::new();
    let earlier = if judged.work_commits {
        crate::work_range::with_merges(repo, commit, id)
    } else {
        Vec::new()
    };
    for at in std::iter::once(commit.to_owned()).chain(earlier) {
        let knobs =
            loosening::commit_knobs(&repo.root, &at, judged.judgement).map_err(|error| {
                usage(
                    code::TREE_NOT_READ,
                    format!(
                        "the loosening of commit {} cannot be computed: {error}",
                        short(&at)
                    ),
                )
            })?;
        if !knobs.is_empty() {
            found.push((at, knobs));
        }
    }
    Ok(found)
}

/// Коммит приземляется своей работой: он в истории одной из вершин `tips`
/// (`work land` — HEAD; калитка добавляет `MERGE_HEAD` идущего слияния) и несёт
/// трейлер `Dacc-Work: <id>`. Без этой привязки приземление называло бы любой
/// коммит, где требуемой проверки нет.
pub(crate) fn commit_belongs(
    root: &Path,
    id: &str,
    commit: &str,
    tips: &[&str],
) -> Result<(), Refusal> {
    if !tips
        .iter()
        .any(|tip| git::succeeds(root, &["merge-base", "--is-ancestor", commit, tip]))
    {
        return Err(refused(
            code::COMMIT_NOT_ANCESTOR,
            format!("commit {} is not in the history of HEAD", short(commit)),
        ));
    }
    let trailer = work_line(id);
    let body = git::read(root, &["log", "-1", "--format=%B", commit]).unwrap_or_default();
    if !body.lines().any(|line| line == trailer) {
        return Err(refused(
            code::COMMIT_NOT_BASED,
            format!(
                "commit {} is not based on work {id}: it has no `{trailer}` trailer",
                short(commit)
            ),
        ));
    }
    Ok(())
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
    head_and_count(knobs, NAMED, "; ")
}
