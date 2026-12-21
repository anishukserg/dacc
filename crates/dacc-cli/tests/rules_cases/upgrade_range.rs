//! Диапазон выпусков в `upgrade` (работа w-upgrade-range, решение 44):
//! `upgrade <from> <to>` печатает все записи upgrade!, чей шаг лежит в
//! (from, to], по версиям и затем по порядку записей, а не только точное
//! совпадение from и to.

use crate::common;

use common::TempRepo;

/// Запись upgrade! с заданным шагом.
fn upgrade_record(slug: &str, from: &str, to: &str, subject: &str) -> String {
    format!(
        "dacc_work::upgrade!(\"{slug}\",\n    from: NonEmptyStr::new(\"{from}\"),\n    to: NonEmptyStr::new(\"{to}\"),\n    subject: NonEmptyStr::new(\"{subject}\"),\n    how: NonEmptyStr::new(\"how {subject}\"),\n);\n"
    )
}

fn repo_with_steps(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/journal/README.md", "журнал\n");
    for (slug, from, to, subject) in [
        ("u-0-5-2-old", "0.5.1", "0.5.2", "step-0-5-2"),
        ("u-0-6-0-a", "0.5.2", "0.6.0", "step-0-6-0"),
        ("u-0-7-0-a", "0.6.0", "0.7.0", "step-0-7-0-a"),
        ("u-0-7-0-b", "0.6.0", "0.7.0", "step-0-7-0-b"),
        ("u-0-10-0-a", "0.7.0", "0.10.0", "step-0-10-0"),
    ] {
        repo.write(
            &format!("doc/upgrade/{slug}.rs"),
            &upgrade_record(slug, from, to, subject),
        );
    }
    repo
}

/// `upgrade 0.5.2 0.7.0` печатает шаги 0.6.0 и 0.7.0 по порядку; шаг 0.5.2
/// (он не позже from) и шаг 0.10.0 (позже to) не печатаются.
#[test]
fn upgrade_prints_every_step_in_the_release_range() {
    let repo = repo_with_steps("upgrade-range");
    let run = repo.tool(&["upgrade", "--registry", "0.5.2", "0.7.0"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let out = run.stdout;
    assert!(!out.contains("no upgrade steps"), "{out}");
    let at = |needle: &str| {
        out.find(needle)
            .unwrap_or_else(|| panic!("{needle} нет: {out}"))
    };
    assert!(at("step-0-6-0") < at("step-0-7-0-a"), "{out}");
    assert!(at("step-0-7-0-a") < at("step-0-7-0-b"), "{out}");
    assert!(!out.contains("step-0-5-2"), "{out}");
    assert!(!out.contains("step-0-10-0"), "{out}");
}

/// Версии сравниваются числами: 0.10.0 позже 0.7.0.
#[test]
fn upgrade_range_orders_versions_numerically() {
    let repo = repo_with_steps("upgrade-range-numeric");
    let run = repo.tool(&["upgrade", "--registry", "0.6.0", "0.10.0"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let out = run.stdout;
    let seven = out.find("step-0-7-0-a").expect("шаг 0.7.0");
    let ten = out.find("step-0-10-0").expect("шаг 0.10.0");
    assert!(seven < ten, "{out}");
}
