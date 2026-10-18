//! Проверки требований уровней: каждая отвечает [`Check::Met`] или
//! [`Check::Unmet`] с причиной и честна — то, что она проверить не может,
//! не проходит.

use super::{subsystem_of, Check, Project};
use crate::access::records;
use crate::gate::intake;
use crate::independence::{Identity, Reviewer};
use crate::record::{field_slug, field_value, record_fields};
use dacc_journal::Kind;

fn unmet(reason: impl Into<String>) -> Check {
    Check::Unmet(reason.into())
}

/// Имя члена как идентификатор: `dacc-access` и `dacc_access` — один член.
fn ident(name: &str) -> String {
    name.replace('-', "_")
}

/// Члены рабочего пространства по снимку; нет снимка — пояснение.
fn members(project: &Project) -> Result<Vec<String>, String> {
    let path = crate::workspace::path(project.tree, project.config);
    let text = std::fs::read_to_string(&path).map_err(|_| {
        format!(
            "no workspace snapshot {}: the completeness of component records cannot be judged — run cargo dacc emit workspace",
            path.strip_prefix(project.tree).unwrap_or(&path).display()
        )
    })?;
    Ok(text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split('\t').next())
        .filter(|name| !name.is_empty())
        .map(ident)
        .collect())
}

/// Записи компонентов: член и подсистема (нижний регистр).
fn components(project: &Project) -> Vec<(String, Option<String>)> {
    let dir = project.tree.join(&project.config.doc).join("component");
    records(&dir)
        .into_iter()
        .filter_map(|(_, text)| {
            let fields = record_fields(&text);
            let member = field_value(&fields, "member")?.rsplit("::").next()?.trim();
            Some((
                ident(member),
                field_value(&fields, "subsystem").and_then(subsystem_of),
            ))
        })
        .collect()
}

/// L1: у каждого члена пространства есть запись `component!`, и подсистема
/// владеет хотя бы одной. Полнота — свойство проекта: член без записи не
/// принадлежит никакой подсистеме.
pub(super) fn components_complete(project: &Project, subsystem: &str) -> Check {
    let members = match members(project) {
        Ok(members) => members,
        Err(problem) => return unmet(problem),
    };
    let records = components(project);
    let missing: Vec<&str> = members
        .iter()
        .filter(|member| !records.iter().any(|(name, _)| name == *member))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        return unmet(format!(
            "workspace members without a component record: {} — add doc/component records",
            missing.join(", ")
        ));
    }
    if records
        .iter()
        .any(|(_, owner)| owner.as_deref() == Some(subsystem))
    {
        Check::Met
    } else {
        unmet(format!(
            "the subsystem {subsystem} owns no component record — assign a component to it or declare a lower level"
        ))
    }
}

/// L1: подсистема — значение оси `Subsystem` таксономии проекта.
pub(super) fn taxonomy(project: &Project, subsystem: &str) -> Check {
    let path = project.tree.join(project.config.taxonomy());
    let Ok(text) = std::fs::read_to_string(&path) else {
        return unmet(format!("no taxonomy file {}", project.config.taxonomy()));
    };
    if crate::message_rules::subsystem_scopes(&text)
        .iter()
        .any(|scope| scope == subsystem)
    {
        Check::Met
    } else {
        unmet(format!(
            "{subsystem} is not a value of Subsystem in {}",
            project.config.taxonomy()
        ))
    }
}

/// L2: калитка отработала в проекте — журнал хранит её вердикт.
pub(super) fn gate_ran(project: &Project, _: &str) -> Check {
    match project.journal() {
        Err(problem) => unmet(problem),
        Ok(events) if events.iter().any(|e| matches!(e.kind, Kind::Gate { .. })) => Check::Met,
        Ok(_) => {
            unmet("the journal holds no gate verdict — land a work through cargo dacc work done")
        }
    }
}

/// L2: журнал читается без нарушений формата и хранит приземлённую работу.
pub(super) fn journal(project: &Project, _: &str) -> Check {
    match project.journal() {
        Err(problem) => unmet(problem),
        Ok(events) if events.iter().any(|e| matches!(e.kind, Kind::Landed { .. })) => Check::Met,
        Ok(_) => unmet("the journal holds no landed work"),
    }
}

/// L2: хотя бы одно приземление несёт анти-вакуумное доказательство.
pub(super) fn proofs(project: &Project, _: &str) -> Check {
    match project.journal() {
        Err(problem) => unmet(problem),
        Ok(events)
            if events
                .iter()
                .any(|e| matches!(&e.kind, Kind::Landed { proofs, .. } if !proofs.is_empty())) =>
        {
            Check::Met
        }
        Ok(_) => unmet(
            "no landed work carries an anti-vacuous proof — land with --red-before, --mutation-proof or --anti-vacuum",
        ),
    }
}

/// L3: ключ `debt_capacity` задан. Превышение судит шаг `rules`, не уровень.
pub(super) fn debt_capacity(project: &Project, _: &str) -> Check {
    if project.config.debt_capacity.is_some() {
        Check::Met
    } else {
        unmet("no `debt_capacity` key in dacc.toml — set the ceiling of known debt")
    }
}

/// L3: срок заявок задан. Срок — обязательное поле записи `intake!`, поэтому
/// «задан» значит: входящий поток записан, и у каждой записи читается `due`.
/// Проект без записей заявок не доказал, что шаг `intake` что-то судит, —
/// шаг у него называется невыполненным, и уровень отказывает. Отдельного
/// ключа «заявок нет» нет: его выдумка открыла бы обход.
pub(super) fn intake_ttl(project: &Project, _: &str) -> Check {
    match intake::read_all(project.tree, project.config) {
        Err(problem) => unmet(format!("an intake record is unreadable: {problem}")),
        Ok(records) if records.is_empty() => unmet(
            "no intake records in doc/intake — the intake step has no subject, so the TTL is not set",
        ),
        Ok(_) => Check::Met,
    }
}

/// L4: в реестре есть профили допуска.
pub(super) fn admission_profiles(project: &Project, _: &str) -> Check {
    let dir = project.tree.join(&project.config.doc).join("admission");
    if records(&dir).is_empty() {
        unmet("no admission profiles in doc/admission")
    } else {
        Check::Met
    }
}

/// L4: `verification_capacity` назван проектом, а не взят по умолчанию.
pub(super) fn verification_capacity(project: &Project, _: &str) -> Check {
    if project.config.verification_capacity_set {
        Check::Met
    } else {
        unmet("no `verification_capacity` key in dacc.toml — the default is not a decision")
    }
}

/// L4: независимость проверки выполнима и исполнялась. Сам отказ приземлять
/// без подходящей проверки — свойство инструмента этой версии
/// (`work land`, работа w-land-independence), и проект его не объявляет; но
/// проект может сделать его невыполнимым или ни разу не применённым:
///
/// - профили допуска с хотя бы двумя разными идентичностями: при одной
///   идентичности никакая проверка работы выше «не автор» независимой не будет;
/// - хотя бы одна запись `review!`, ссылающаяся на работу и называющая
///   проверяющим профиль, чья запись допуска есть (`Reviewer::Outside` не
///   считается): независимость хоть раз записана, а не только возможна.
pub(super) fn review_independence(project: &Project, _: &str) -> Check {
    let doc = project.tree.join(&project.config.doc);
    let admission = records(&doc.join("admission"));
    let mut identities: Vec<Identity> = Vec::new();
    for (_, text) in &admission {
        if let Some(identity) = Identity::of_record(text) {
            if !identities.contains(&identity) {
                identities.push(identity);
            }
        }
    }
    if identities.len() < 2 {
        return unmet(format!(
            "{} distinct identit{} in doc/admission: independence needs at least two — add a profile of another human, agent or model",
            identities.len(),
            if identities.len() == 1 { "y" } else { "ies" }
        ));
    }
    let exercised = records(&doc.join("review")).iter().any(|(_, text)| {
        field_slug(text, "work").is_some()
            && matches!(
                Reviewer::of_record(text),
                Reviewer::Profile(profile) if admission.iter().any(|(slug, _)| *slug == profile)
            )
    });
    if exercised {
        Check::Met
    } else {
        unmet(
            "no review! in doc/review links a work (work:) and names a recorded profile as reviewer (Reviewer::Profile) — independence is possible but has never been recorded",
        )
    }
}

/// L4: журнал даёт метрикам потока то, из чего они считаются.
///
/// Шаг уровней судит дерево без часов и процессов (см. `gate/levels.rs`), а
/// `metrics` читает ещё и историю git, поэтому требование не запускает
/// `metrics`, а проверяет, что лежит в дереве и без чего метрики пусты:
///
/// - журнал читается и хранит приземление — иначе считать нечего;
/// - приземление называет исполнителя (`executor`) — иначе поток нельзя
///   разнести по исполнителям, а `landings by executor` состоит из `unnamed`;
/// - у приземлённой работы есть и `started`, и `landed` в `journal.toml` —
///   иначе у времени цикла нет ни одной пары позиций.
///
/// Время захвата в это требование не входит: захват — ссылка в git, а не файл
/// дерева, и он снимается при приземлении; его читает `metrics` по месту.
/// Данные проверяются теми же функциями, что разбирают события для `metrics`
/// ([`crate::metrics::cycle`]), поэтому требование и метрика не расходятся.
pub(super) fn flow_metrics(project: &Project, _: &str) -> Check {
    let events = match project.journal() {
        Ok(events) => events,
        Err(problem) => return unmet(problem),
    };
    let inputs = crate::metrics::cycle::inputs(events);
    if inputs.landings == 0 {
        unmet("the journal holds no landed work — there is nothing for the flow metrics to count")
    } else if inputs.named == 0 {
        unmet(
            "no landing names its executor — the flow metrics cannot attribute the work; land under a declared profile (DACC_EXECUTOR or git config dacc.executor)",
        )
    } else if inputs.spans == 0 {
        unmet(
            "no landed work has both its started and landed event in journal.toml — the cycle time has no sample; take work with cargo dacc work next",
        )
    } else {
        Check::Met
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use std::fs;
    use std::path::PathBuf;

    fn tree(case: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dacc-level-{case}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("каталог");
        dir
    }

    fn write(tree: &std::path::Path, path: &str, text: &str) {
        let file = tree.join(path);
        fs::create_dir_all(file.parent().expect("родитель")).expect("каталог");
        fs::write(file, text).expect("файл");
    }

    const COMPONENT: &str = "dacc_work::component!(\"c-a\",\n    member: crate::workspace::dacc_a,\n    subsystem: taxon!(Subsystem, Cli),\n);\n";

    #[test]
    fn components_need_the_snapshot_every_member_and_an_owner() {
        let root = tree("components");
        let config = Config::default();
        let project = Project::new(&root, &config);
        let reason = |check: Check| match check {
            Check::Unmet(reason) => reason,
            Check::Met => String::new(),
        };
        assert!(reason(components_complete(&project, "cli")).contains("no workspace snapshot"));
        write(
            &root,
            "doc/workspace.tsv",
            "# x\ndacc-a\tcrates/a\tsrc/lib.rs\ndacc-b\tcrates/b\tsrc/lib.rs\n",
        );
        write(&root, "doc/component/c-a.rs", COMPONENT);
        assert!(reason(components_complete(&project, "cli"))
            .contains("without a component record: dacc_b"));
        write(
            &root,
            "doc/component/c-b.rs",
            &COMPONENT.replace("dacc_a", "dacc_b").replace("Cli", "Work"),
        );
        assert_eq!(components_complete(&project, "cli"), Check::Met);
        assert_eq!(components_complete(&project, "work"), Check::Met);
        assert!(reason(components_complete(&project, "scan")).contains("owns no component"));
        fs::remove_dir_all(&root).expect("уборка");
    }

    #[test]
    fn the_taxonomy_names_the_subsystem() {
        let root = tree("taxonomy");
        let config = Config::default();
        let project = Project::new(&root, &config);
        assert!(matches!(taxonomy(&project, "cli"), Check::Unmet(_)));
        write(
            &root,
            "doc/taxonomy.rs",
            "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
        );
        assert_eq!(taxonomy(&project, "cli"), Check::Met);
        assert!(matches!(taxonomy(&project, "scan"), Check::Unmet(_)));
        fs::remove_dir_all(&root).expect("уборка");
    }

    #[test]
    fn keys_are_set_by_the_project_not_by_the_default() {
        let root = tree("keys");
        let mut config = Config::default();
        assert!(matches!(
            debt_capacity(&Project::new(&root, &config), "cli"),
            Check::Unmet(_)
        ));
        assert!(matches!(
            verification_capacity(&Project::new(&root, &config), "cli"),
            Check::Unmet(_)
        ));
        config.debt_capacity = Some(0);
        config.verification_capacity_set = true;
        assert_eq!(
            debt_capacity(&Project::new(&root, &config), "cli"),
            Check::Met
        );
        assert_eq!(
            verification_capacity(&Project::new(&root, &config), "cli"),
            Check::Met
        );
        fs::remove_dir_all(&root).expect("уборка");
    }

    #[test]
    fn intake_ttl_needs_records_and_an_empty_flow_does_not_pass() {
        let root = tree("intake");
        let config = Config::default();
        let project = Project::new(&root, &config);
        assert!(matches!(intake_ttl(&project, "cli"), Check::Unmet(_)));
        write(
            &root,
            "doc/intake/i-a.rs",
            "dacc_work::intake!(\"i-a\",\n    due: date!(2026, 10, 15),\n    outcome: IntakeOutcome::Open,\n);\n",
        );
        assert_eq!(intake_ttl(&project, "cli"), Check::Met);
        write(&root, "doc/intake/i-b.rs", "dacc_work::intake!(\"i-b\");\n");
        assert!(matches!(intake_ttl(&project, "cli"), Check::Unmet(_)));
        fs::remove_dir_all(&root).expect("уборка");
    }

    const PROFILE: &str = "dacc_work::admission!(\"a-x\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"Анна\") },\n);\n";
    const REVIEW: &str = "dacc_knowledge::review!(\"v-a\",\n    work: crate::work::w_a,\n    reviewer: Reviewer::Profile(crate::admission::a_x),\n);\n";

    #[test]
    fn independence_needs_two_identities_and_a_recorded_review() {
        let root = tree("independence");
        let config = Config::default();
        let project = Project::new(&root, &config);
        let reason = |check: Check| match check {
            Check::Unmet(reason) => reason,
            Check::Met => String::new(),
        };
        assert!(reason(review_independence(&project, "cli")).contains("0 distinct identities"));
        write(&root, "doc/admission/a-x.rs", PROFILE);
        write(&root, "doc/admission/a-x2.rs", PROFILE);
        assert!(
            reason(review_independence(&project, "cli")).contains("1 distinct identity"),
            "два профиля одного человека — одна идентичность"
        );
        write(
            &root,
            "doc/admission/a-y.rs",
            &PROFILE.replace("a-x", "a-y").replace("Анна", "Борис"),
        );
        assert!(reason(review_independence(&project, "cli")).contains("never been recorded"));
        write(
            &root,
            "doc/review/v-a.rs",
            &REVIEW.replace("a_x", "a_nobody"),
        );
        assert!(matches!(
            review_independence(&project, "cli"),
            Check::Unmet(_)
        ));
        write(
            &root,
            "doc/review/v-a.rs",
            &REVIEW.replace(
                "Profile(crate::admission::a_x)",
                "Outside { name: NonEmptyStr::new(\"X\") }",
            ),
        );
        assert!(matches!(
            review_independence(&project, "cli"),
            Check::Unmet(_)
        ));
        write(&root, "doc/review/v-a.rs", REVIEW);
        assert_eq!(review_independence(&project, "cli"), Check::Met);
        fs::remove_dir_all(&root).expect("уборка");
    }

    /// Журнал работы w-1: `started` — писать ли начало, `executor` — писать
    /// ли исполнителя приземления.
    fn journal(started: bool, executor: bool) -> String {
        let tree = "a".repeat(40);
        let begin = if started {
            format!(
                "[[events]]\nevent = \"started\"\nwork = \"w-1\"\nat = \"2026-10-10T10:00:00Z\"\n[[events]]\nevent = \"gate\"\nwork = \"w-1\"\nat = \"2026-10-10T10:01:00Z\"\ngate = \"commit\"\ntree = \"{tree}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\n"
            )
        } else {
            String::new()
        };
        let proof = if started {
            ""
        } else {
            "evidence = \"history\"\n"
        };
        let by = if executor { "executor = \"a-x\"\n" } else { "" };
        format!(
            "{begin}[[events]]\nevent = \"landed\"\nwork = \"w-1\"\nat = \"2026-10-10T10:02:00Z\"\ncommit = \"{commit}\"\ntree = \"{tree}\"\n{proof}{by}",
            commit = "b".repeat(40)
        )
    }

    /// Метрики потока получают от журнала приземление, исполнителя и пару
    /// начало–приземление; без любого из трёх требование называет, чего нет.
    #[test]
    fn flow_metrics_need_a_landing_an_executor_and_a_cycle() {
        let root = tree("flow");
        let config = Config::default();
        let reason = |check: Check| match check {
            Check::Unmet(reason) => reason,
            Check::Met => String::new(),
        };
        let judge = || reason(flow_metrics(&Project::new(&root, &config), "cli"));
        assert!(judge().contains("holds no landed work"));
        write(&root, "doc/journal.toml", &journal(true, false));
        assert!(judge().contains("no landing names its executor"));
        write(&root, "doc/journal.toml", &journal(false, true));
        assert!(judge().contains("both its started and landed event"));
        write(&root, "doc/journal.toml", &journal(true, true));
        assert_eq!(judge(), "");
        write(&root, "doc/journal.toml", "[[events]]\nevent = \"bogus\"\n");
        assert!(judge().contains("unreadable"));
        fs::remove_dir_all(&root).expect("уборка");
    }
}
