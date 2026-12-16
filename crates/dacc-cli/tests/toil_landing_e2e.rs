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
//! Чего тест не доказывает: старых посадок. Работа Toil с радиусом Crate, посаженная прежним
//! инструментом, воспроизведена правкой записи посаженной работы — дерево то же, а прежнего
//! инструмента в тесте нет.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]

mod common;
mod init_support;

use common::TempRepo;
use init_support::*;
use std::fs;

/// Проект до `init`: пакет с минимальной версией и лицензией, закрепление компилятора, политика
/// зависимостей DACC и `Cargo.lock`, который cargo написал до реестра.
fn new_project(name: &str) -> (TempRepo, String) {
    // Приземление идёт через полный ярус калитки: он зовёт настоящий cargo-nextest.
    common::tools::require_tool("cargo-nextest");
    let repo = TempRepo::outside_the_workspace(name);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"proj\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.99.1\"\nlicense = \"Apache-2.0\"\n",
    );
    repo.write("src/lib.rs", "/// One.\npub fn one() -> u32 {\n    1\n}\n");
    repo.write(".gitignore", "/target\n");
    fs::copy(
        repo_root().join("rust-toolchain.toml"),
        repo.path("rust-toolchain.toml"),
    )
    .expect("закрепление компилятора");
    fs::copy(repo_root().join("deny.toml"), repo.path("deny.toml")).expect("политика зависимостей");
    let path = path_with_tool(&repo);
    let lock = shell(&repo, "cargo generate-lockfile --offline", &path);
    assert_eq!(lock.code, 0, "{}", lock.output());
    // Замена путей объявлена после lock: проект выбрал её, а lock ещё не знает.
    let manifest = fs::read_to_string(repo.path("Cargo.toml")).expect("манифест");
    repo.write("Cargo.toml", &format!("{manifest}{}", patch_table()));
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "initial commit"]);
    (repo, path)
}

fn ok(run: &common::Run, what: &str) {
    assert_eq!(run.code, 0, "{what}:\n{}", run.output());
}

/// Запись формы фасада: профиль допуска человека с правами приземлять.
fn admission(slug: &str, name: &str) -> String {
    format!(
        "use dacc::{{Identity, NonEmptyStr, Rights}};\n\n\
         dacc::admission!(\"{slug}\",\n\
         \x20   identity: Identity::Human {{\n\
         \x20       name: NonEmptyStr::new(\"{name}\"),\n\
         \x20   }},\n\
         \x20   rights: Rights {{\n\
         \x20       authorship: true,\n\
         \x20       landing: true,\n\
         \x20       irreversible: false,\n\
         \x20       loosen: false,\n\
         \x20   }};\n\
         );\n"
    )
}

/// Срез формы фасада, куда помещаются работы: потолок радиуса — Crate.
fn slice(slug: &str, rfc: &str) -> String {
    format!(
        "use dacc::{{BlastRadius, NonEmptyStr}};\n\n\
         dacc::slice!(\"{slug}\",\n\
         \x20   title: NonEmptyStr::new(\"Slice {slug}\"),\n\
         \x20   thrust: crate::thrust::t_adopt_dacc,\n\
         \x20   outcome: NonEmptyStr::new(\"The slice lands its work.\"),\n\
         \x20   specification: crate::rfc::{rfc},\n\
         \x20   max_radius: BlastRadius::Crate;\n\
         );\n"
    )
}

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

/// `cargo dacc work new` работы Toil в срезе `s-routine` с радиусом `radius`.
fn new_work(repo: &TempRepo, path: &str, slug: &str, radius: &str) -> common::Run {
    shell(
        repo,
        &format!("cargo dacc work new {slug} --slice s-routine --title 'Routine {slug}' --outcome 'The routine edit is done.' --taxon core --radius {radius} --origin toil --justification 'A routine edit.'"),
        path,
    )
}

/// `cargo dacc work done w-wide` от имени `executor`: с путями, пока содержание не закоммичено;
/// без путей, когда проверка называет его коммит.
fn land_wide(repo: &TempRepo, path: &str, executor: &str, paths: &str) -> common::Run {
    shell(
        repo,
        &format!("DACC_EXECUTOR={executor} cargo dacc work done w-wide -m '[CHORE](core): a wide routine edit'{paths}"),
        path,
    )
}

/// Шаг 1: `init` и его приземление, затем хуки: проект на фасаде, реестр собирается.
fn init_and_hooks(repo: &TempRepo, path: &str) {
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
fn land_routine(repo: &TempRepo, path: &str, rfc: &str) {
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
    let (repo, path) = new_project("toil-landing");
    let (year, month, day) = today();
    let rfc = format!("rfc_{year}_001");
    init_and_hooks(&repo, &path);
    land_routine(&repo, &path, &rfc);
    past_landed_crate_passes_gate(&repo, &path);
    wide_record_commit_refused(&repo, &path);
    let journal = land_without_review_refused(&repo, &path);
    land_with_review_refused(&repo, &path, (year, month, day), &journal);
}
