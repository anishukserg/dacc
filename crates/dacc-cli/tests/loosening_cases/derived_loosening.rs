//! Перепорождение не ослабляет храповик молча (ADR-2026-061, ADR-2026-063):
//! долг, дописанный в запись правила, попадает в `dacc.allow` по умолчанию —
//! без `--no-regen` — и хук commit-msg по индексу требует `Dacc-Loosen`;
//! ужесточение проходит без трейлера.

use crate::common;
use crate::regen_support;

use common::{Run, TempRepo};
use regen_support::*;

const NEW_DEBT: &str = "crates/alpha/src/new.rs";
const RECORD: &str = "doc/rule/r-file-size.rs";
const ALLOW: &str = "crates/alpha/dacc.allow";

/// Коммит записи правила с трейлером `Dacc-Loosen` или без него.
fn commit_record(repo: &TempRepo, loosen: Option<&str>) -> Run {
    let trailers = match loosen {
        Some(reason) => format!("{TRAILER}\nDacc-Loosen: {reason}"),
        None => TRAILER.to_owned(),
    };
    repo.tool(&["commit", "-m", SUBJECT, "-m", &trailers, "--", RECORD])
}

/// (a) Перепорождение не ослабляет храповик молча: долг, дописанный в запись
/// правила, попадает в `dacc.allow` по умолчанию, и хук по индексу отказывает
/// без `Dacc-Loosen`. Без `--no-regen`: проверяется путь по умолчанию.
#[test]
fn regen_never_loosens_silently() {
    let repo = rules_repo_with("autoemit-loosen-refused", &[BIG], true);
    let before = head(&repo);
    repo.write(RECORD, &rule_record(500, &[BIG, NEW_DEBT]));
    let run = commit_record(&repo, None);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(
        out.contains("regenerated: crates/alpha/dacc.allow"),
        "{out}"
    );
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains("dacc.allow entry added"), "{out}");
    assert!(out.contains("src/new.rs"), "{out}");
    assert_eq!(head(&repo), before, "коммит создан");
    assert!(
        repo.git(&["diff", "--cached", "--name-only"]).is_empty(),
        "в индексе остался след отказа"
    );
}

/// (b) То же изменение с `Dacc-Loosen` проходит, и в коммите — свежий
/// `dacc.allow` с новой строкой долга.
#[test]
fn regen_loosening_with_a_stated_reason_passes() {
    let repo = rules_repo_with("autoemit-loosen-stated", &[BIG], true);
    let before = head(&repo);
    repo.write(RECORD, &rule_record(500, &[BIG, NEW_DEBT]));
    let run = commit_record(&repo, Some("осознанный долг"));
    assert_eq!(run.code, 0, "{}", run.output());
    assert_ne!(head(&repo), before, "коммит не создан");
    assert_in_head(&repo, ALLOW);
    let allow = repo.git(&["show", &format!("HEAD:{ALLOW}")]);
    assert!(allow.contains("src/new.rs"), "{allow}");
}

/// (c) Ужесточение: запись теряет долг, перепорождение убирает строку из
/// `dacc.allow`, и коммит проходит без трейлера.
#[test]
fn regen_tightening_needs_no_trailer() {
    let repo = rules_repo_with("autoemit-tighten", &[BIG, NEW_DEBT], true);
    repo.write(RECORD, &rule_record(500, &[BIG]));
    let run = commit_record(&repo, None);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_in_head(&repo, ALLOW);
    let allow = repo.git(&["show", &format!("HEAD:{ALLOW}")]);
    assert!(!allow.contains("src/new.rs"), "{allow}");
    assert!(allow.contains("src/big.rs"), "{allow}");
}
