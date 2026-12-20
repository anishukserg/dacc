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
//! w-divergence-landing): `work done` судит полной калиткой журнал выгруженного дерева с
//! наложенными предварительными событиями посадки, поэтому храповик ограничений (ADR-2026-078) видит
//! работу приземлённой и принимает запись `Resolved(w)`, а хук коммита посадки сворачивает тот же
//! итог. Путь пользователя один: `work done <w> -- <запись>`. Обхода храповика нет: посадка без
//! снятия отказывает полной калиткой до коммита, а обычный коммит с `Resolved` неприземлённой
//! работы отказывает хуком. Красный на родителе: тест падает на первом шаге, где посадка с `Live`
//! отказывать должна (родитель её сажает, а хук отказывает коммиту), а посадка со снятием
//! отказывает калиткой `ResolvedByUnlandedWork`. Накладка не трогает Toil: её норма судит дерево
//! без посадки. Шаг `work land` проверяет механизм на модели проекта без хуков: содержание со
//! снятием записано в обход хука, и это не путь пользователя. Второй сценарий — работа радиуса
//! Crate: проверка называет коммит содержания, а запись со снятием появляется только в коммите
//! посадки; смена статуса этой одной записи проверку не обесценивает, смена заголовка — да
//! (`review-stale`).
//!
//! Чего тест не доказывает: старых посадок. Работа Toil с радиусом Crate, посаженная прежним
//! инструментом, воспроизведена правкой записи посаженной работы — дерево то же, а прежнего
//! инструмента в тесте нет.

mod common;
mod gap_support;
mod init_support;
mod landing_support;
mod limitation_support;
mod outcome_support;

use common::TempRepo;
use gap_support::*;
use init_support::*;
use landing_support::*;
use outcome_support::ok;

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

#[test]
fn a_divergence_work_lands_with_its_limitation_resolved_in_the_same_commit() {
    let (repo, path) = landing_project("divergence-landing");
    let (year, _, _) = today();
    let rfc = format!("rfc_{year}_001");
    init_and_hooks(&repo, &path);
    land_routine(&repo, &path, &rfc);
    declare_gap(&repo, &path, &rfc, "gap", "local");
    close_gap(&repo, "gap");
    landing_with_live_refused(&repo, &path);
    plain_commit_of_resolved_refused(&repo, &path, "gap");
    landing_with_resolved_passes(&repo, &path, "gap");
    declare_gap(&repo, &path, &rfc, "late", "local");
    work_land_with_resolved_passes(&repo, &path, "late");
}

/// Посадка работы радиуса Crate со снятием: проверка называет коммит содержания, а запись
/// ограничения со снятием появляется только в коммите посадки. Отличие этой одной записи в статусе
/// не обесценивает проверку; любое иное отличие записи — обесценивает (`review-stale`).
fn crate_radius_landing(repo: &TempRepo, path: &str, rfc: &str, date: (i64, i64, i64)) {
    declare_gap(repo, path, rfc, "wide", "crate");
    close_gap(repo, "wide");
    let content = shell(
        repo,
        "cargo dacc commit -m '[FIX](core): the content of wide' -m 'Dacc-Work: w-wide' -- src/lib.rs tests/wide.rs",
        path,
    );
    ok(&content, "commit of the content of wide");
    let sha = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    repo.write(
        "doc/review/v-w-wide.rs",
        &review("w-wide", "a-reviewer", &sha, date),
    );
    let reviewed = shell(
        repo,
        "cargo dacc commit -m '[DOCS](core): the review of wide' -m 'Dacc-Work: w-wide' -- doc/review/v-w-wide.rs",
        path,
    );
    ok(&reviewed, "commit of the review of wide");

    // Запись, у которой, кроме статуса, меняется заголовок: проверка читала другую запись.
    let record = "doc/limitation/l-wide.rs";
    let live = read(repo, record);
    let (head, journal) = (
        repo.git(&["rev-parse", "HEAD"]),
        read(repo, "doc/journal.toml"),
    );
    let resolved = facade_limitation("l-wide", "Resolved(crate::work::w_wide)");
    repo.write(
        record,
        &resolved.replace("The value is wrong", "The value is very wrong"),
    );
    let stale = land_gap(repo, path, "wide", record);
    assert_eq!(stale.code, 1, "{}", stale.output());
    assert!(
        stale.verdict().ends_with("[review-stale]"),
        "{}",
        stale.output()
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

    // Только статус: проверка остаётся привязанной к коммиту содержания.
    assert!(live.contains("Live"), "{live}");
    repo.write(record, &resolved);
    let landed = land_gap(repo, path, "wide", record);
    ok(&landed, "work done w-wide, radius Crate, with Resolved");
    assert!(
        landed.verdict().starts_with("COMMIT OK "),
        "{}",
        landed.output()
    );
    let work = shell(repo, "cargo dacc work state w-wide", path);
    assert!(work.stdout.contains("landed"), "{}", work.output());
}

#[test]
fn a_divergence_work_of_radius_crate_lands_with_its_review_of_the_content_commit() {
    let (repo, path) = landing_project("divergence-landing-crate");
    let (year, month, day) = today();
    let rfc = format!("rfc_{year}_001");
    init_and_hooks(&repo, &path);
    land_routine(&repo, &path, &rfc);
    crate_radius_landing(&repo, &path, &rfc, (year, month, day));
}
