//! Допуск исполнителя (срез s-executor-admission): профиль из записи
//! каталога `admission/` сверяется с радиусом места из активных работ.
//! Идентичность объявляет сам исполнитель: запись не аттестует, кто
//! действительно исполнил, — допуск сверяет права, а не подпись.

use super::bootstrap;
use super::form::{json_string, quoted_strings, xml_string};
use super::Work;
use crate::code;
use crate::config::Config;
use crate::git::{self, Repo};
use crate::loosening;
use crate::record;
use crate::rights;
use crate::work::{refused, short, usage, Refusal};
use std::path::Path;

/// Записи профилей: slug и текст записи.
pub(crate) type Records = Vec<(String, String)>;

/// Права в силе в коммите `at` (l-admission-self-grant): записи каталога
/// `admission/` в дереве `at`, при условии что каждое расширение прав в
/// истории `at` приземлено. Это единственный источник прав для всех проверок —
/// приземления, выдачи работы, отмены журнала и допуска места; рабочее дерево
/// прав не решает.
///
/// Расширение прав в коммите X считается одобренным, если X — корневой коммит
/// или не младше коммита, впервые внёсшего событие журнала в историю (до журнала
/// приземлять было нечем: это начало истории), либо журнал в `at` содержит
/// приземление, покрывающее X (`loosening::unlanded_grant`): событие называет X
/// (`commit = <хэш>`), это приземление `commit = "self"`, внесённое самим X, либо X —
/// коммит работы, приземлённой держателем loosen, с путями или без (трейлер `Dacc-Work`,
/// достижим из родителя приземления; ритуал решения 79 кладёт выдачу в более ранний
/// коммит работы, а `work land` называет хэшем один коммит). Приземление, которое права не
/// судило (начальное, из истории, без исполнителя, от профиля без loosen), покрывает только
/// названный коммит. Слияние вносит выдачу, лишь если расширяет права против каждого
/// родителя; слияние с трейлером работы до приземления судит и покрывает приземление самой
/// работы, иное — `work land --commit <слияние>` держателем loosen. Приземление работы читает
/// права и границу так, как если бы коммитов работы не было в истории
/// (`landings::rights_for_landing`). Настройка, которую нынешний разбор не принимает, границы не
/// задаёт: «границы нет» не одобряет ничего. Иначе отказ
/// `unlanded-grant` называет коммит, его работу и ручку: профиль не пользуется
/// правом, которое не одобрил никто с правом, хотя бы коммит с ним уже в истории.
///
/// Модель угроз. Профиль исполнителя объявлен (`DACC_EXECUTOR`, `git config
/// dacc.executor`), а не аттестован: любой может назваться чужим профилем. Защита
/// не криптографическая. Она в том, что каждое расширение прав названо (трейлер
/// `Dacc-Loosen`) и одобрено приземлением от профиля, у которого право записано
/// на момент приземления, а след остаётся в журнале. Подпись коммита
/// (`loosen_requires_signature`) — единственная часть, которую слово не подделывает.
///
/// `at` — ревизия, дерево которой читается: для приземления коммита это его
/// родитель, для остальных проверок — `HEAD`. Нет такой ревизии — нет и записей.
pub(crate) fn rights_in_force(repo: &Repo, at: &str) -> Result<Records, Refusal> {
    let profile = crate::executor::profile(&repo.root.join(&repo.config.doc));
    rights_in_force_for(repo, at, profile.as_deref())
}

/// Права в силе для исполнителя `profile`, а не для объявленного процессом:
/// калитка перепроверяет приземление, записанное в журнале, и исполнитель там —
/// поле события (работа w-gate-landing-recheck). Выдачи прав чужих профилей
/// ему не мешают так же, как в [`rights_in_force`].
pub(crate) fn rights_in_force_for(
    repo: &Repo,
    at: &str,
    profile: Option<&str>,
) -> Result<Records, Refusal> {
    rights_checked(repo, at, &[], profile, &[])
}

/// Права в силе в `at` без суда над коммитами `skip`: приземление работы не судит выдачи и
/// перенос границы её собственных коммитов как неприземлённые, их судит оно само
/// (`landings::rights_for_landing`). Остальные неприземлённые выдачи отказывают, как везде.
/// `before` — ревизии, в которых граница читается ещё: родители коммитов работы, переносивших
/// её. Коммит одобрен границей, только если он предок границы в `at` и каждой из этих границ:
/// перенос работы вперёд ничего не одобряет для её приземления, а ужесточение границы другими
/// после него остаётся. Граница, которой нет или которая не разрешается, ничего не одобряет.
pub(crate) fn rights_checked(
    repo: &Repo,
    at: &str,
    before: &[String],
    profile: Option<&str>,
    skip: &[String],
) -> Result<Records, Refusal> {
    let root = repo.root.as_path();
    let exists = format!("{at}^{{commit}}");
    if !git::succeeds(root, &["rev-parse", "--verify", "-q", &exists]) {
        return Ok(Vec::new());
    }
    let mut cutoffs = vec![approved_through(repo, at)?];
    for revision in before {
        cutoffs.push(approved_through(repo, revision).unwrap_or(None));
    }
    match loosening::unlanded_grant(repo, at, &cutoffs, profile, skip) {
        Ok(None) => {}
        Ok(Some(grant)) => {
            // Ключа нет ни в дереве, ни в истории и loosen не выдан никому: выдачу приземлять
            // некому, и начальное приземление ещё возможно. Причина говорит об этом, и совет
            // отличает его от приземления профилем с loosen. Ключ, снятый после того, как был,
            // начального приземления не открывает, а держатель loosen приземлит выдачу сам:
            // в обоих случаях причина молчит.
            let unset = if cutoffs.iter().all(Option::is_none)
                && bootstrap::open(root, at).unwrap_or(false)
                && !tree_records(repo, at)
                    .iter()
                    .any(|(_, text)| rights::holds(text, "loosen"))
            {
                format!("; {}", crate::hint::NO_BOUNDARY)
            } else {
                String::new()
            };
            let landed = if grant.work_landed {
                format!("; work {} {}", grant.work, crate::hint::WORK_LANDED)
            } else {
                String::new()
            };
            return Err(refused(
                code::UNLANDED_GRANT,
                format!(
                    "unlanded grant: {} {} of work {} widens {}: the rights it grants are not in force until a profile holding the right lands it{landed}{unset}",
                    if grant.merge { "merge commit" } else { "commit" },
                    short(&grant.commit),
                    grant.work,
                    grant.knob
                ),
            ));
        }
        Err(error) => {
            return Err(usage(
                code::TREE_NOT_READ,
                format!("the rights in force at {at} cannot be computed: {error}"),
            ));
        }
    }
    Ok(tree_records(repo, at))
}

/// Записи каталога `admission/` в дереве `at`, без проверки одобрения выдач.
/// Права в силе — [`rights_in_force`]; прямое чтение дерева нужно только
/// начальному приземлению, где права берутся из дерева самого коммита
/// (`bootstrap`).
pub(crate) fn tree_records(repo: &Repo, at: &str) -> Records {
    dir_records(repo, at, "admission")
}

/// Записи каталога `<doc>/<dir>/` в дереве `at`: slug и текст, по возрастанию slug.
pub(crate) fn dir_records(repo: &Repo, at: &str, dir: &str) -> Records {
    let root = repo.root.as_path();
    let prefix = format!("{}/{dir}/", repo.config.doc);
    let listing = git::read(root, &["ls-tree", "--name-only", at, "--", &prefix]);
    let mut records: Records = listing
        .unwrap_or_default()
        .lines()
        .filter_map(|path| {
            let slug = path.strip_prefix(&prefix)?.strip_suffix(".rs")?;
            let text = git::read(root, &["show", &format!("{at}:{path}")])?;
            Some((slug.to_owned(), text))
        })
        .collect();
    records.sort();
    records
}

/// Вердикт допуска: профиль, идентичность, требуемое право, разрешение и
/// причина — с причиной и в отказе.
pub(crate) struct Admission {
    pub(crate) declared: bool,
    pub(crate) profile: String,
    pub(crate) identity: String,
    pub(crate) required: &'static str,
    pub(crate) allowed: bool,
    pub(crate) reason: String,
}

/// Отказ допуска, когда права в силе не вычислить: причина в тексте вердикта.
pub(super) fn denied(reason: &str) -> Admission {
    Admission {
        declared: false,
        profile: String::new(),
        identity: String::new(),
        required: "authorship",
        allowed: false,
        reason: reason.to_owned(),
    }
}

/// Допуск выдачи работы (гипотеза H3, решение 52): радиус самой работы
/// сверяется с правами профиля тем же вердиктом, что и место в where.
/// Незаявленный профиль допуска не получает — допуск не берётся пожеланием.
pub(crate) fn handout(doc: &Path, records: Records, radius: Option<&str>) -> Admission {
    let work = Work {
        id: String::new(),
        title: String::new(),
        slice: None,
        taxon: None,
        radius: radius.map(str::to_owned),
        state: "planned".to_owned(),
    };
    let mut admission = verdict(doc, records, &[work]);
    if !admission.declared {
        admission.required = required_right(radius);
    }
    admission
}

/// Право, которого требует радиус: постоянные и необратимые изменения —
/// право необратимого исполнения.
fn required_right(radius: Option<&str>) -> &'static str {
    match radius {
        Some("persistent" | "irreversible") => "irreversible execution",
        _ => "authorship",
    }
}

/// Граница одобренных выдач из `dacc.toml` дерева `at`, разрешённая в полный
/// хэш; `None` — границы нет. Значение, которое не разрешается в коммит, —
/// отказ со своим кодом: не «ничего не одобрено» и не «одобрено всё». Настройка, которую
/// нынешний разбор не принимает (ключ, переименованный позже), границы не задаёт: «границы
/// нет» не одобряет ничего, это строгое чтение, и оно оставляет приземлимым коммит, который
/// такую настройку чинит.
fn approved_through(repo: &Repo, at: &str) -> Result<Option<String>, Refusal> {
    let root = repo.root.as_path();
    let Some(value) = Config::read_tree(root, at)
        .ok()
        .and_then(|config| config.admission_approved_through)
    else {
        return Ok(None);
    };
    loosening::resolve_cutoff(root, &value)
        .map(Some)
        .ok_or_else(|| {
            refused(
                code::APPROVED_THROUGH_UNRESOLVED,
                format!(
                    "admission_approved_through = {value} in dacc.toml at {at} names no commit of this repository"
                ),
            )
        })
}

/// Граница одобренных выдач в дереве `at` как полный хэш; `None` — границы нет или она не
/// разрешается: так её читают права ([`rights_checked`] читает границы переносов работы), и
/// «границы нет» не одобряет ничего.
pub(crate) fn boundary_at(repo: &Repo, at: &str) -> Option<String> {
    approved_through(repo, at).unwrap_or(None)
}

/// Допуск по праву записи профиля исполнителя (работы w-loosen-right,
/// w-landing-right-enforced): право `name` в `rights` — `landing` или `loosen`.
/// Незаявленный профиль не получает ни одного. Записи — права в силе
/// ([`rights_in_force`]), не рабочее дерево (l-admission-self-grant).
pub(crate) fn right(doc: &Path, records: Records, name: &'static str) -> Admission {
    right_for(crate::executor::profile(doc), records, name)
}

/// То же право для названного профиля (`None` — не объявлен): калитка судит
/// исполнителя события журнала, а не окружение своего процесса.
pub(crate) fn right_for(
    profile: Option<String>,
    records: Records,
    name: &'static str,
) -> Admission {
    let Some(profile) = profile else {
        return Admission {
            declared: false,
            profile: String::new(),
            identity: String::new(),
            required: name,
            allowed: false,
            reason: "no executor profile declared: set git config dacc.executor <profile> (or DACC_EXECUTOR) to an admission record"
                .to_owned(),
        };
    };
    let mut record_text = None;
    for (id, text) in records {
        if id == profile {
            record_text = Some(text);
        }
    }
    let Some(text) = record_text else {
        let reason = format!("no admission record for the declared profile {profile}");
        return Admission {
            declared: false,
            profile,
            identity: String::new(),
            required: name,
            allowed: false,
            reason,
        };
    };
    let identity_text = record::field_text(&text, "identity").unwrap_or_default();
    let names = quoted_strings(&identity_text);
    let identity = if identity_text.contains("Identity::Agent") {
        format!(
            "agent {} ({})",
            names.first().map_or("?", String::as_str),
            names.get(1).map_or("?", String::as_str)
        )
    } else {
        format!("human {}", names.first().map_or("?", String::as_str))
    };
    let held = rights::holds(&text, name);
    Admission {
        declared: true,
        profile,
        identity,
        required: name,
        allowed: held,
        reason: if held {
            format!("the profile holds the {name} right")
        } else {
            format!("the profile does not hold the {name} right")
        },
    }
}

/// Допуск исполнителя к месту: радиус места — максимум радиуса активных
/// работ, право берётся из профиля. Место без активных работ радиуса не
/// требует; незаявленный профиль допуска не получает — допуск не берётся
/// пожеланием.
pub(super) fn verdict(doc: &Path, records: Records, works: &[Work]) -> Admission {
    let Some(profile) = crate::executor::profile(doc) else {
        return Admission {
            declared: false,
            profile: String::new(),
            identity: String::new(),
            required: "authorship",
            allowed: false,
            reason: "no executor profile declared: set git config dacc.executor <profile> (or DACC_EXECUTOR) to an admission record"
                .to_owned(),
        };
    };
    let mut record_text = None;
    for (id, text) in records {
        if id == profile {
            record_text = Some(text);
        }
    }
    let Some(text) = record_text else {
        let reason = format!("no admission record for the declared profile {profile}");
        return Admission {
            declared: false,
            profile,
            identity: String::new(),
            required: "authorship",
            allowed: false,
            reason,
        };
    };
    let identity_text = record::field_text(&text, "identity").unwrap_or_default();
    let names = quoted_strings(&identity_text);
    let identity = if identity_text.contains("Identity::Agent") {
        format!(
            "agent {} ({})",
            names.first().map_or("?", String::as_str),
            names.get(1).map_or("?", String::as_str)
        )
    } else {
        format!("human {}", names.first().map_or("?", String::as_str))
    };
    let authorship = rights::holds(&text, "authorship");
    let irreversible = rights::holds(&text, "irreversible");

    let rank = |radius: &str| match radius {
        "irreversible" => 3,
        "persistent" => 2,
        "crate" => 1,
        _ => 0,
    };
    let place_radius = works
        .iter()
        .filter(|work| matches!(work.state.as_str(), "planned" | "started"))
        .filter_map(|work| work.radius.as_deref())
        .max_by_key(|radius| rank(radius));
    let Some(radius) = place_radius else {
        return Admission {
            declared: true,
            profile,
            identity,
            required: "authorship",
            allowed: true,
            reason: "no active work sets a radius at this place".to_owned(),
        };
    };
    if rank(radius) >= 2 {
        let required = "irreversible execution";
        Admission {
            declared: true,
            allowed: irreversible,
            profile,
            identity,
            required,
            reason: if irreversible {
                format!("place radius {radius} is within the irreversible execution right")
            } else {
                format!(
                    "place radius {radius} requires the irreversible execution right, which the profile does not hold"
                )
            },
        }
    } else {
        let required = "authorship";
        Admission {
            declared: true,
            allowed: authorship,
            profile,
            identity,
            required,
            reason: if authorship {
                format!("place radius {radius} is within the authorship right")
            } else {
                format!(
                    "place radius {radius} requires the authorship right, which the profile does not hold"
                )
            },
        }
    }
}

/// Строка допуска в текстовом ответе: вердикт и причина.
pub(super) fn text_line(admission: &Admission) -> String {
    let verdict = if admission.allowed {
        "allowed"
    } else {
        "refused"
    };
    format!("admission: {verdict} — {}\n", admission.reason)
}

/// Фрагмент допуска в json.
pub(super) fn json_fragment(admission: &Admission) -> String {
    format!(
        ", \"admission\": {{\"declared\": {}, \"profile\": {}, \"identity\": {}, \"required\": {}, \"allowed\": {}, \"reason\": {}}}",
        admission.declared,
        json_string(&admission.profile),
        json_string(&admission.identity),
        json_string(admission.required),
        admission.allowed,
        json_string(&admission.reason)
    )
}

/// Фрагмент допуска в xml.
pub(super) fn xml_fragment(admission: &Admission) -> String {
    format!(
        "  <admission declared=\"{}\" allowed=\"{}\" required=\"{}\" profile=\"{}\" identity=\"{}\">{}</admission>\n",
        admission.declared,
        admission.allowed,
        xml_string(admission.required),
        xml_string(&admission.profile),
        xml_string(&admission.identity),
        xml_string(&admission.reason)
    )
}
