//! Помощники сценариев посадки работы Divergence со снятием ограничения (работа
//! w-divergence-landing): запись ограничения формы фасада, работа на него, починка и посадки
//! `work done` с разными записями. Проект — `init_support::landing_project`.

use crate::common::{Run, TempRepo};
use crate::init_support::{printed, read, shell};
use crate::landing_support::{admission, slice};
use crate::limitation_support::limitation_in;
use crate::outcome_support::ok;

/// `cargo dacc work new` работы Toil в срезе `s-routine` с радиусом `radius`.
pub(crate) fn new_work(repo: &TempRepo, path: &str, slug: &str, radius: &str) -> Run {
    shell(
        repo,
        &format!("cargo dacc work new {slug} --slice s-routine --title 'Routine {slug}' --outcome 'The routine edit is done.' --taxon core --radius {radius} --origin toil --justification 'A routine edit.'"),
        path,
    )
}

/// Шаг 1: `init` и его приземление, затем хуки: проект на фасаде, реестр собирается.
pub(crate) fn init_and_hooks(repo: &TempRepo, path: &str) {
    let init = shell(repo, "cargo dacc init", path);
    ok(&init, "cargo dacc init");
    let land = printed(&init, "DACC_EXECUTOR=");
    ok(&shell(repo, &land, path), &land);
    // Хуки стоят, как у проекта, который завёл их сразу: коммит записи идёт через калитку.
    let hooks = printed(&init, "cargo dacc hooks install");
    ok(&shell(repo, &hooks, path), &hooks);
    let hooked = shell(
        repo,
        "cargo dacc commit -m '[CHORE](core): the hooks of the project' -m 'Dacc-Work: w-adopt-dacc' -- .githooks .gitattributes",
        path,
    );
    ok(&hooked, "commit of the hooks");
}

/// Шаг 2: работа Toil с радиусом Local садится вместе со срезом и профилями автора и проверяющего.
pub(crate) fn land_routine(repo: &TempRepo, path: &str, rfc: &str) {
    repo.write("doc/slice/s-routine.rs", &slice("s-routine", rfc));
    repo.write(
        "doc/admission/a-author.rs",
        &admission("a-author", "Author Person"),
    );
    repo.write(
        "doc/admission/a-reviewer.rs",
        &admission("a-reviewer", "Reviewer Person"),
    );
    ok(
        &new_work(repo, path, "w-routine", "local"),
        "work new w-routine",
    );
    let local = shell(
        repo,
        "DACC_EXECUTOR=a-owner cargo dacc work done w-routine -m '[CHORE](core): a routine edit and the profiles' --trailer 'Dacc-Loosen: two profiles are granted' -- doc/slice/s-routine.rs doc/work/w-routine.rs doc/work-new.tsv doc/admission/a-author.rs doc/admission/a-reviewer.rs",
        path,
    );
    ok(&local, "work done w-routine (Local)");
    assert!(
        local.verdict().starts_with("COMMIT OK "),
        "{}",
        local.output()
    );
}

/// Запись ограничения формы фасада; `status` — текст значения, `Live` или `Resolved(…)`.
pub(crate) fn facade_limitation(slug: &str, status: &str) -> String {
    let section = format!(";\n    status: LimitationStatus::{status}");
    format!(
        "use dacc::{{LimitationStatus, NonEmptyStr}};\n\n{}",
        limitation_in("dacc", slug, "The value is wrong", &section)
    )
}

/// Ограничение `l-<name>` и его работа Divergence `w-<name>` в срезе `s-routine`: запись и работа
/// попадают в историю коммитом через калитку; ограничение живо, работа запланирована.
pub(crate) fn declare_gap(repo: &TempRepo, path: &str, rfc: &str, name: &str, radius: &str) {
    repo.write(
        &format!("doc/limitation/l-{name}.rs"),
        &facade_limitation(&format!("l-{name}"), "Live"),
    );
    let new = shell(
        repo,
        &format!("cargo dacc work new w-{name} --slice s-routine --title 'Close {name}' --outcome 'The value of {name} is two.' --taxon core --radius {radius} --origin divergence --rfc {rfc} --limitation l-{name}"),
        path,
    );
    ok(&new, &format!("work new w-{name}"));
    let commit = shell(
        repo,
        &format!("cargo dacc commit -m '[CHORE](core): the gap {name} and its work' -m 'Dacc-Work: w-{name}' -- doc/limitation/l-{name}.rs doc/work/w-{name}.rs doc/work-new.tsv"),
        path,
    );
    ok(&commit, &format!("commit of the gap {name}"));
}

/// Починка `name`: функция и тест на неё, красный на родителе, где функции нет.
pub(crate) fn close_gap(repo: &TempRepo, name: &str) {
    let lib = read(repo, "src/lib.rs");
    repo.write(
        "src/lib.rs",
        &format!("{lib}\n/// The value of {name}.\npub fn {name}() -> u32 {{\n    2\n}}\n"),
    );
    repo.write(
        &format!("tests/{name}.rs"),
        &format!("#[test]\nfn {name}_is_closed() {{\n    assert_eq!(proj::{name}(), 2);\n}}\n"),
    );
}

/// `cargo dacc work done w-<name>` профилем автора с красным до починки тестом `<name>` и путями
/// `paths`: содержание починки или одна запись, если содержание уже в истории.
pub(crate) fn land_gap(repo: &TempRepo, path: &str, name: &str, paths: &str) -> Run {
    let red = format!("--red-before {name}::{name}_is_closed");
    let message = format!("-m '[FIX](core): close the gap {name}'");
    let command =
        format!("DACC_EXECUTOR=a-author cargo dacc work done w-{name} {message} {red} -- {paths}");
    shell(repo, &command, path)
}

/// Посадка, которая не снимает ограничение, отказывает полной калиткой до коммита: работа
/// приземлена в дереве калитки, и живое ограничение с приземлённой работой расходится с журналом.
/// Отказ ничего не оставляет: коммита нет, журнал прежний.
pub(crate) fn landing_with_live_refused(repo: &TempRepo, path: &str) {
    let (head, journal) = (
        repo.git(&["rev-parse", "HEAD"]),
        read(repo, "doc/journal.toml"),
    );
    let refused = land_gap(repo, path, "gap", "src/lib.rs tests/gap.rs");
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.verdict().ends_with("[full-tier-failed]"),
        "{}",
        refused.output()
    );
    assert!(
        refused
            .output()
            .contains("the limitation l-gap is Live, but no work that declares it is in flight"),
        "{}",
        refused.output()
    );
    assert_eq!(
        repo.git(&["rev-parse", "HEAD"]),
        head,
        "коммит отказом создан"
    );
    assert_eq!(
        read(repo, "doc/journal.toml"),
        journal,
        "журнал изменён отказом"
    );
    assert!(
        repo.git(&["status", "--porcelain", "--", "doc/journal.toml"])
            .is_empty(),
        "журнал изменён отказом"
    );
}

/// Обычный коммит записи `Resolved` неприземлённой работы отказывает: накладка живёт только в
/// каталоге калитки посадки, храповик коммита её не видит.
pub(crate) fn plain_commit_of_resolved_refused(repo: &TempRepo, path: &str, name: &str) {
    let head = repo.git(&["rev-parse", "HEAD"]);
    let record = format!("doc/limitation/l-{name}.rs");
    repo.write(
        &record,
        &facade_limitation(
            &format!("l-{name}"),
            &format!("Resolved(crate::work::w_{name})"),
        ),
    );
    let refused = shell(
        repo,
        &format!("cargo dacc commit -m '[FIX](core): resolve the gap {name}' -m 'Dacc-Work: w-{name}' -- {record}"),
        path,
    );
    assert_ne!(refused.code, 0, "{}", refused.output());
    assert!(
        refused.output().contains("COMMIT REFUSED"),
        "{}",
        refused.output()
    );
    assert!(
        refused.output().contains(&format!(
            "the limitation l-{name} is Resolved by a work that has not landed"
        )),
        "{}",
        refused.output()
    );
    assert_eq!(
        repo.git(&["rev-parse", "HEAD"]),
        head,
        "коммит отказом создан"
    );
}

/// `work done` с записью `Resolved` в том же коммите приземляет работу Divergence.
pub(crate) fn landing_with_resolved_passes(repo: &TempRepo, path: &str, name: &str) {
    let record = format!("doc/limitation/l-{name}.rs");
    let landed = land_gap(
        repo,
        path,
        name,
        &format!("src/lib.rs tests/{name}.rs {record}"),
    );
    ok(&landed, &format!("work done w-{name} with Resolved"));
    assert!(
        landed.verdict().starts_with("COMMIT OK "),
        "{}",
        landed.output()
    );
    let files = repo.git(&["show", "--name-only", "--format=", "HEAD"]);
    for changed in [record.as_str(), "doc/journal.toml", "src/lib.rs"] {
        assert!(
            files.lines().any(|line| line == changed),
            "{changed}: {files}"
        );
    }
    let journal = repo.git(&["show", "HEAD:doc/journal.toml"]);
    assert!(
        !journal.contains("rehearsal"),
        "заглушка попала в журнал: {journal}"
    );
    for kind in ["started", "gate", "landed"] {
        let event = format!("event = \"{kind}\"\nwork = \"w-{name}\"");
        assert_eq!(journal.matches(&event).count(), 1, "{kind}: {journal}");
    }
    let state = shell(repo, &format!("cargo dacc work state w-{name}"), path);
    assert!(state.stdout.contains("landed"), "{}", state.output());
    let gate = shell(repo, "cargo dacc gate", path);
    ok(&gate, "cargo dacc gate after the landing");
    assert!(gate.verdict().starts_with("GATE OK ("), "{}", gate.output());
}

/// `work land` коммита, где ограничение уже `Resolved`: коммит содержания записан в обход хука
/// (хук отказал бы записи до посадки), а посадка называет его и проходит.
pub(crate) fn work_land_with_resolved_passes(repo: &TempRepo, path: &str, name: &str) {
    close_gap(repo, name);
    repo.write(
        &format!("doc/limitation/l-{name}.rs"),
        &facade_limitation(
            &format!("l-{name}"),
            &format!("Resolved(crate::work::w_{name})"),
        ),
    );
    repo.git(&[
        "add",
        "src/lib.rs",
        &format!("tests/{name}.rs"),
        &format!("doc/limitation/l-{name}.rs"),
    ]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        &format!("the content of {name} and its resolved limitation, without the commit gate"),
        "-m",
        &format!("Dacc-Work: w-{name}"),
    ]);
    let landed = shell(
        repo,
        &format!("DACC_EXECUTOR=a-author cargo dacc work land w-{name} --red-before {name}::{name}_is_closed"),
        path,
    );
    ok(&landed, &format!("work land w-{name}"));
    let state = shell(repo, &format!("cargo dacc work state w-{name}"), path);
    assert!(state.stdout.contains("landed"), "{}", state.output());
    let journal = repo.git(&["show", "HEAD:doc/journal.toml"]);
    assert!(
        !journal.contains("rehearsal"),
        "заглушка попала в журнал: {journal}"
    );
}
