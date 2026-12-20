//! Норма о радиусе Toil на настоящем проекте, который завёл `cargo dacc init` (дефект, работа
//! w-toil-landed-radius). Норма судит работу Toil с радиусом выше Local, пока та не посажена, и
//! прошлого не меняет: калитка проходит на дереве, где такая работа уже посажена, а новая работа
//! выше Local не садится — `work done` отказывает, и отказ называет работу. Самая сильная защита
//! нормы — это отказ посадки: калитка собирает реестр на дереве будущего коммита, где событий
//! приземления самой работы ещё нет.
//!
//! Сценарий: `init` и его приземление; работа Toil с радиусом Local садится вместе с профилями;
//! её запись правится на Crate после посадки — калитка чиста; новая работа Toil с радиусом Crate:
//! `commit` её записи отказывает, `work done` без проверки отказывает независимостью (радиус Crate
//! её требует), а с независимой проверкой в дереве родителя — реестром. Запись и проверка
//! попадают в дерево в обход калитки коммита обычным `git commit`: в проекте без установленных
//! хуков это возможно, и посадка не должна на него полагаться.
//!
//! Посадка работы Divergence со снятием ограничения в том же коммите (дефект, работа
//! w-divergence-landing): полная калитка `work done` и `work land` судит журнал выгруженного дерева
//! с наложенными предварительными событиями посадки, поэтому храповик ограничений (ADR-2026-078) видит
//! работу приземлённой и принимает запись `Resolved(w)`, а хук коммита посадки сворачивает тот же итог.
//! Обход храповика закрыт: посадка без снятия отказывает до коммита, а обычный коммит с `Resolved`
//! неприземлённой работы отказывает хуком. Красный на родителе: без накладки калитка отказывает
//! `ResolvedByUnlandedWork`. Накладка не трогает Toil: её норма судит дерево без посадки.
//!
//! Чего тест не доказывает: старых посадок. Работа Toil с радиусом Crate, посаженная прежним
//! инструментом, воспроизведена правкой записи посаженной работы — дерево то же, а прежнего
//! инструмента в тесте нет.

mod common;
mod init_support;

use common::TempRepo;
use init_support::*;

/// Запись проверки формы фасада: читает коммит `sha` работы `work`, проверяющий — профиль, находок
/// нет открытых.
fn review(work: &str, reviewer: &str, sha: &str, date: (i64, i64, i64)) -> String {
    format!(
        "use dacc::{{nonempty_str, CommitSha, Finding, FindingState, NonEmptyStr, Reviewed, Reviewer}};\n\n\
         dacc::review!(\"v-{work}\",\n\
         \x20   title: NonEmptyStr::new(\"Review of {work}\"),\n\
         \x20   angle: NonEmptyStr::new(\"Read the snapshot of the work and the registry records it adds.\"),\n\
         \x20   work: crate::work::{ident},\n\
         \x20   reviewer: Reviewer::Profile(crate::admission::{reviewer}),\n\
         \x20   reviewed: Reviewed::Commit(CommitSha::new(\"{sha}\")),\n\
         \x20   findings: &[Finding {{\n\
         \x20       text: NonEmptyStr::new(\"The radius of a Toil work is above Local.\"),\n\
         \x20       state: FindingState::Resolved {{\n\
         \x20           note: NonEmptyStr::new(\"Left to the registry, which judges it.\"),\n\
         \x20       }},\n\
         \x20   }}],\n\
         \x20   authors: nonempty_str![\"Reviewer Person\"],\n\
         \x20   decided_at: dacc::date!({}, {}, {});\n\
         );\n",
        date.0,
        date.1,
        date.2,
        ident = work.replace('-', "_"),
        reviewer = reviewer.replace('-', "_"),
    )
}

const NORM: &str = "declares a radius above Local";

/// `cargo dacc work done w-wide` от имени `executor`: с путями, пока содержание не закоммичено;
/// без путей, когда проверка называет его коммит.
fn land_wide(repo: &TempRepo, path: &str, executor: &str, paths: &str) -> common::Run {
    shell(
        repo,
        &format!("DACC_EXECUTOR={executor} cargo dacc work done w-wide -m '[CHORE](core): a wide routine edit'{paths}"),
        path,
    )
}

/// Шаг 3: прошлое. Запись посаженной работы Toil показывает радиус Crate, как у проекта, который
/// сажал её до нормы. Калитка чиста: реестр собирается, переписывать запись не нужно.
fn past_landed_crate_passes_gate(repo: &TempRepo, path: &str) {
    let record = read(repo, "doc/work/w-routine.rs");
    assert!(record.contains("BlastRadius::Local"), "{record}");
    repo.write(
        "doc/work/w-routine.rs",
        &record.replace("BlastRadius::Local", "BlastRadius::Crate"),
    );
    let past = shell(repo, "cargo dacc gate", path);
    ok(
        &past,
        "cargo dacc gate with a landed Toil work of radius Crate",
    );
    assert!(past.verdict().starts_with("GATE OK ("), "{}", past.output());
    repo.git(&["checkout", "--", "doc/work/w-routine.rs"]);
}

/// Шаг 4: будущее. Новая работа Toil с радиусом Crate: коммит её записи отказывает.
/// `work new` теперь отказывает работе Toil выше Local сразу (работа w-trial-refusals): запись с
/// радиусом Crate пишется в дерево так, как её написал бы автор вручную.
fn wide_record_commit_refused(repo: &TempRepo, path: &str) {
    let refused = new_work(repo, path, "w-wide", "crate");
    assert_ne!(refused.code, 0, "{}", refused.output());
    assert!(
        refused.output().contains("[toil-above-local]"),
        "{}",
        refused.output()
    );
    ok(
        &new_work(repo, path, "w-wide", "local"),
        "work new w-wide (Local)",
    );
    let wide = read(repo, "doc/work/w-wide.rs");
    repo.write(
        "doc/work/w-wide.rs",
        &wide.replace("BlastRadius::Local", "BlastRadius::Crate"),
    );
    let commit = shell(
        repo,
        "cargo dacc commit -m '[CHORE](core): a wide routine edit' -m 'Dacc-Work: w-wide' -- doc/work/w-wide.rs doc/work-new.tsv",
        path,
    );
    assert_ne!(commit.code, 0, "{}", commit.output());
    assert!(
        commit.output().contains("COMMIT REFUSED"),
        "{}",
        commit.output()
    );
    assert!(
        commit
            .output()
            .contains(&format!("the Toil work w_wide {NORM}")),
        "{}",
        commit.output()
    );
}

/// Шаг 5: посадка без независимой проверки отказывает независимостью: радиус Crate её требует.
/// Возвращает журнал до отказа: следующий шаг сверяет с ним.
fn land_without_review_refused(repo: &TempRepo, path: &str) -> String {
    repo.write(
        "src/lib.rs",
        "/// One.\npub fn one() -> u32 {\n    1\n}\n\n/// Two.\npub fn two() -> u32 {\n    2\n}\n",
    );
    let journal = read(repo, "doc/journal.toml");
    let unreviewed = land_wide(repo, path, "a-author", " -- src/lib.rs");
    assert_eq!(unreviewed.code, 1, "{}", unreviewed.output());
    assert!(
        unreviewed.verdict().ends_with("[review-missing]"),
        "{}",
        unreviewed.output()
    );
    journal
}

/// Шаг 6: с независимой проверкой в дереве родителя — запись и проверка попали туда в обход
/// калитки коммита — отказывает уже реестр, и отказ называет работу.
fn land_with_review_refused(repo: &TempRepo, path: &str, date: (i64, i64, i64), journal: &str) {
    // Содержание закоммичено в обход калитки коммита: проверка называет коммит истории, а не
    // висячий снимок (ADR-2026-079).
    repo.git(&[
        "add",
        "src/lib.rs",
        "doc/work/w-wide.rs",
        "doc/work-new.tsv",
    ]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "the content and the record of a wide routine edit, without the commit gate",
        "-m",
        "Dacc-Work: w-wide",
    ]);
    let sha = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    repo.write(
        "doc/review/v-w-wide.rs",
        &review("w-wide", "a-reviewer", &sha, date),
    );
    repo.git(&["add", "doc/review"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "the review of a wide routine edit, without the commit gate",
    ]);
    let committed = repo.git(&["rev-parse", "HEAD"]);
    let refused = land_wide(repo, path, "a-author", "");
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.verdict().starts_with("WORK REFUSED")
            && refused.verdict().ends_with("[full-tier-failed]"),
        "{}",
        refused.output()
    );
    assert!(
        refused
            .output()
            .contains(&format!("the Toil work w_wide {NORM}")),
        "{}",
        refused.output()
    );
    // Отказ не оставляет следов: коммита нет, журнал прежний.
    assert_eq!(
        repo.git(&["rev-parse", "HEAD"]),
        committed,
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
    let state = shell(repo, "cargo dacc work state w-wide", path);
    assert!(!state.stdout.contains("landed"), "{}", state.output());
}

#[test]
fn a_toil_work_above_local_is_judged_until_it_is_landed() {
    let (repo, path) = landing_project("toil-landing");
    let (year, month, day) = today();
    let rfc = format!("rfc_{year}_001");
    init_and_hooks(&repo, &path);
    land_routine(&repo, &path, &rfc);
    past_landed_crate_passes_gate(&repo, &path);
    wide_record_commit_refused(&repo, &path);
    let journal = land_without_review_refused(&repo, &path);
    land_with_review_refused(&repo, &path, (year, month, day), &journal);
}

/// Хэш HEAD проекта.
fn head_of(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

/// Запись ограничения формы фасада; `status` — текст значения, `Live` или `Resolved(…)`.
fn limitation(slug: &str, status: &str) -> String {
    format!(
        "use dacc::{{LimitationStatus, NonEmptyStr}};\n\n\
         dacc::limitation!(\"{slug}\",\n\
         \x20   title: NonEmptyStr::new(\"The value is wrong\"),\n\
         \x20   violated: NonEmptyStr::new(\"The value must be two.\");\n\
         \x20   status: LimitationStatus::{status}\n\
         );\n"
    )
}

/// Ограничение `l-<name>` и его работа Divergence `w-<name>` в срезе `s-routine`: запись и работа
/// попадают в историю коммитом через калитку; ограничение живо, работа запланирована.
fn declare_gap(repo: &TempRepo, path: &str, rfc: &str, name: &str) {
    repo.write(
        &format!("doc/limitation/l-{name}.rs"),
        &limitation(&format!("l-{name}"), "Live"),
    );
    let new = shell(
        repo,
        &format!("cargo dacc work new w-{name} --slice s-routine --title 'Close {name}' --outcome 'The value of {name} is two.' --taxon core --radius local --origin divergence --rfc {rfc} --limitation l-{name}"),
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
fn close_gap(repo: &TempRepo, name: &str) {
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

/// `cargo dacc work done w-<name>` профилем автора с содержанием починки и `paths`.
fn land_gap(repo: &TempRepo, path: &str, name: &str, paths: &str) -> common::Run {
    shell(
        repo,
        &format!("DACC_EXECUTOR=a-author cargo dacc work done w-{name} -m '[FIX](core): close the gap {name}' --red-before {name}::{name}_is_closed -- src/lib.rs tests/{name}.rs{paths}"),
        path,
    )
}

/// Посадка, которая не снимает ограничение, отказывает полной калиткой до коммита: работа
/// приземлена в дереве калитки, и живое ограничение с приземлённой работой расходится с журналом.
/// Отказ ничего не оставляет: коммита нет, журнал прежний.
fn landing_with_live_refused(repo: &TempRepo, path: &str) {
    let (head, journal) = (head_of(repo), read(repo, "doc/journal.toml"));
    let refused = land_gap(repo, path, "gap", "");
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
    assert_eq!(head_of(repo), head, "коммит отказом создан");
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
fn plain_commit_of_resolved_refused(repo: &TempRepo, path: &str, name: &str) {
    let head = head_of(repo);
    let record = format!("doc/limitation/l-{name}.rs");
    repo.write(
        &record,
        &limitation(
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
    assert_eq!(head_of(repo), head, "коммит отказом создан");
}

/// `work done` с записью `Resolved` в том же коммите приземляет работу Divergence.
fn landing_with_resolved_passes(repo: &TempRepo, path: &str, name: &str) {
    let record = format!("doc/limitation/l-{name}.rs");
    let landed = land_gap(repo, path, name, &format!(" {record}"));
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
fn work_land_with_resolved_passes(repo: &TempRepo, path: &str, name: &str) {
    close_gap(repo, name);
    repo.write(
        &format!("doc/limitation/l-{name}.rs"),
        &limitation(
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

#[test]
fn a_divergence_work_lands_with_its_limitation_resolved_in_the_same_commit() {
    let (repo, path) = landing_project("divergence-landing");
    let (year, _, _) = today();
    let rfc = format!("rfc_{year}_001");
    init_and_hooks(&repo, &path);
    land_routine(&repo, &path, &rfc);
    declare_gap(&repo, &path, &rfc, "gap");
    close_gap(&repo, "gap");
    landing_with_live_refused(&repo, &path);
    plain_commit_of_resolved_refused(&repo, &path, "gap");
    landing_with_resolved_passes(&repo, &path, "gap");
    declare_gap(&repo, &path, &rfc, "late");
    work_land_with_resolved_passes(&repo, &path, "late");
}
