//! Весь путь нового проекта на настоящем временном проекте (ADR-2026-075, работа w-project-init):
//! git, пакет с `src/lib.rs`, закрепление компилятора, политика зависимостей и коммит. Крейты DACC
//! подменены путевой заменой `[patch.crates-io]` на крейты этого дерева, сеть не нужна.
//!
//! Первое: `cargo dacc init`. Второе: `cargo fmt --all --check`, `cargo dacc status` и калитка
//! чисты. Третье: приземление ровно той командой, которую напечатал `init`, затем `hooks install` и
//! обычный коммит через `cargo dacc commit`. Четвёртое: вторая работа — `cargo dacc work new` в
//! реестре на фасаде, запись собирается, приземление проходит. Пятое: работа радиуса Crate с двумя
//! профилями `dacc::admission!`, коммитом содержания, записью `dacc::review!`, что называет его, и приземлением другим профилем без путей;
//! оно доказывает, что ритуал независимости и привязки проверки читает записи формы фасада, а не
//! только прямой формы.
//!
//! Чего тест не доказывает: что `init` работает без `[patch.crates-io]` с опубликованными
//! крейтами (пути подменены, чтобы сеть не требовалась), и на тулчейнах, кроме закреплённого.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]

mod common;
mod init_support;

use common::{Run, TempRepo};
use init_support::*;
use std::fs;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Шаги калитки, которые у нового проекта сами называют себя не выполненными: у них нет предмета
/// проверки — списка внешних имён, журнала, снимка рабочего пространства, правил, записей
/// заметок об обновлении, заявок и уровней, — и `init` их предмет не создаёт.
const NOT_RUN: &str =
    "external names, journal, workspace, rules projections, rules, changelog, intake, levels";

/// Проект до `init`: пакет с минимальной версией и лицензией, закрепление компилятора, политика
/// зависимостей DACC и `Cargo.lock`, который cargo написал до реестра: записи `dacc-work` в нём нет.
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
    let before = fs::read_to_string(repo.path("Cargo.lock")).expect("Cargo.lock");
    assert!(!before.contains("dacc-work"), "{before}");
    // Замена путей объявлена после lock: проект выбрал её, а lock ещё не знает.
    let manifest = fs::read_to_string(repo.path("Cargo.toml")).expect("манифест");
    repo.write("Cargo.toml", &format!("{manifest}{}", patch_table()));
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "initial commit"]);
    (repo, path)
}

fn ok(run: &Run, what: &str) {
    assert_eq!(run.code, 0, "{what}:\n{}", run.output());
}

/// Шаги, названные в вердикте калитки после `not run:`.
fn not_run(verdict: &str) -> String {
    verdict
        .split("not run: ")
        .nth(1)
        .map(|tail| tail.trim_end_matches(')').to_owned())
        .unwrap_or_default()
}

/// Запись формы фасада: профиль допуска человека с правами.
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

/// Срез формы фасада, куда помещается работа.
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

/// Запись проверки формы фасада: читает коммит `sha` работы `work`, проверяющий — профиль; одна
/// находка, открытая или решённая.
fn review(work: &str, reviewer: &str, sha: &str, date: (i64, i64, i64), resolved: bool) -> String {
    let state = if resolved {
        "FindingState::Resolved {\n\x20               note: NonEmptyStr::new(\"Explained.\"),\n\x20           }"
    } else {
        "FindingState::Open"
    };
    format!(
        "use dacc::{{nonempty_str, CommitSha, Finding, FindingState, NonEmptyStr, Reviewed, Reviewer}};\n\n\
         dacc::review!(\"v-{work}\",\n\
         \x20   title: NonEmptyStr::new(\"Review of {work}\"),\n\
         \x20   angle: NonEmptyStr::new(\"Read the snapshot of the work and the registry records it adds.\"),\n\
         \x20   work: crate::work::{ident},\n\
         \x20   reviewer: Reviewer::Profile(crate::admission::{reviewer}),\n\
         \x20   reviewed: Reviewed::Commit(CommitSha::new(\"{sha}\")),\n\
         \x20   findings: &[Finding {{\n\
         \x20       text: NonEmptyStr::new(\"The facade form of the record is read by the ritual.\"),\n\
         \x20       state: {state},\n\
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

/// 1. init.
fn init_step(repo: &TempRepo, path: &str) -> Run {
    let init = shell(repo, "cargo dacc init", path);
    ok(&init, "cargo dacc init");
    assert_eq!(init.verdict(), "INIT OK", "{}", init.output());
    assert!(
        !init.stdout.contains("note: "),
        "у проекта есть rust-version и deny.toml, замечаний быть не должно:\n{}",
        init.stdout
    );
    // Версия дерева — из `Cargo.lock`: после init запись `dacc-work` там есть и равна версии
    // инструмента, и инструмент не отказывает tool-version-drift.
    assert_eq!(
        locked_dacc_work(repo).as_deref(),
        Some(VERSION),
        "Cargo.lock после init"
    );
    init
}

/// 2. fmt, status и калитка чисты сразу после init.
fn clean_after_init(repo: &TempRepo, path: &str) {
    ok(
        &shell(repo, "cargo fmt --all --check", path),
        "cargo fmt --all --check",
    );
    ok(&shell(repo, "cargo fmt --check", path), "cargo fmt --check");
    let status = shell(repo, "cargo dacc status", path);
    ok(&status, "cargo dacc status");
    assert_eq!(status.verdict(), "STATUS OK (clean)", "{}", status.output());
    assert!(status.stdout.contains("stale: none"), "{}", status.stdout);
    let gate = shell(repo, "cargo dacc gate", path);
    ok(&gate, "cargo dacc gate");
    assert!(gate.verdict().starts_with("GATE OK ("), "{}", gate.output());
    assert_eq!(not_run(gate.verdict()), NOT_RUN, "{}", gate.output());
}

/// 3. приземление ровно напечатанной командой, hooks install и обычный коммит.
fn land_printed(repo: &TempRepo, path: &str, init: &Run) {
    let land = printed(init, "DACC_EXECUTOR=");
    let landed = shell(repo, &land, path);
    ok(&landed, &land);
    assert!(
        landed.verdict().starts_with("COMMIT OK "),
        "{}",
        landed.output()
    );
    assert!(
        repo.path("doc/journal.toml").is_file(),
        "журнал не создан приземлением"
    );
    let state = shell(repo, "cargo dacc work state w-adopt-dacc", path);
    assert!(state.stdout.contains("landed"), "{}", state.output());
    let hooks = printed(init, "cargo dacc hooks install");
    ok(&shell(repo, &hooks, path), &hooks);
    repo.write(
        "src/lib.rs",
        "/// One.\npub fn one() -> u32 {\n    1\n}\n\n/// Two.\npub fn two() -> u32 {\n    2\n}\n",
    );
    let commit = shell(
        repo,
        "cargo dacc commit -m '[FEAT](core): add two' -m 'Dacc-Work: w-adopt-dacc' -- src/lib.rs .githooks .gitattributes",
        path,
    );
    ok(&commit, "cargo dacc commit");
    assert!(
        commit.verdict().starts_with("COMMIT OK "),
        "{}",
        commit.output()
    );
}

/// 4. вторая работа: `work new` пишет запись формы фасада, она собирается, приземление проходит.
fn second_work(repo: &TempRepo, path: &str, adr: &str, rfc: &str) {
    repo.write("doc/slice/s-profiles.rs", &slice("s-profiles", rfc));
    repo.write(
        "doc/admission/a-author.rs",
        &admission("a-author", "Author Person"),
    );
    repo.write(
        "doc/admission/a-reviewer.rs",
        &admission("a-reviewer", "Reviewer Person"),
    );
    let new = shell(
        repo,
        &format!("cargo dacc work new w-profiles --slice s-profiles --title Profiles --outcome 'The author and the reviewer have profiles.' --taxon core --radius local --origin decision --adr {adr}"),
        path,
    );
    ok(&new, "cargo dacc work new w-profiles");
    let record = fs::read_to_string(repo.path("doc/work/w-profiles.rs")).expect("запись работы");
    assert!(record.starts_with("use crate::taxonomy::Subsystem;\nuse dacc::{taxon, BlastRadius, NonEmptyStr, WorkOrigin};\n\ndacc::work!(\"w-profiles\","), "{record}");
    assert!(
        !record.contains("dacc_work") && !record.contains("dacc_core"),
        "{record}"
    );
    let second = shell(
        repo,
        "DACC_EXECUTOR=a-owner cargo dacc work done w-profiles -m '[CHORE](core): profiles of the author and the reviewer' --trailer 'Dacc-Loosen: two profiles are granted' -- doc/slice/s-profiles.rs doc/work/w-profiles.rs doc/work-new.tsv doc/admission/a-author.rs doc/admission/a-reviewer.rs",
        path,
    );
    ok(&second, "work done w-profiles");
    assert!(
        second.verdict().starts_with("COMMIT OK "),
        "{}",
        second.output()
    );
}

/// 5. работа радиуса Crate: независимая проверка читает записи формы фасада.
fn reviewed_crate_work(
    repo: &TempRepo,
    path: &str,
    (adr, rfc): (&str, &str),
    date: (i64, i64, i64),
) {
    repo.write("doc/slice/s-review.rs", &slice("s-review", rfc));
    let crate_work = shell(
        repo,
        &format!("cargo dacc work new w-crate --slice s-review --title 'A crate work' --outcome 'The crate work is reviewed and landed.' --taxon core --radius crate --origin decision --adr {adr}"),
        path,
    );
    ok(&crate_work, "cargo dacc work new w-crate");
    repo.write("src/lib.rs", "/// One.\npub fn one() -> u32 {\n    1\n}\n\n/// Two.\npub fn two() -> u32 {\n    2\n}\n\n/// Three.\npub fn three() -> u32 {\n    3\n}\n");
    let content = "src/lib.rs doc/slice/s-review.rs doc/work/w-crate.rs doc/work-new.tsv";
    // Приземление: с путями содержания, пока оно не закоммичено; без путей, когда закоммичено
    // и проверка называет его коммит (коммит приземления несёт один журнал, ADR-2026-079).
    let land_as = |profile: &str, paths: &str| {
        let paths = if paths.is_empty() {
            String::new()
        } else {
            format!(" -- {paths}")
        };
        shell(
            repo,
            &format!("DACC_EXECUTOR={profile} cargo dacc work done w-crate -m '[FEAT](core): a crate work'{paths}"),
            path,
        )
    };
    // Без проверки: отказ ритуала независимости, а не молчаливый проход.
    let missing = land_as("a-author", content);
    assert_eq!(missing.code, 1, "{}", missing.output());
    assert!(
        missing.verdict().ends_with("[review-missing]"),
        "{}",
        missing.output()
    );
    // Содержание закоммичено: проверка называет коммит истории, а не висячий снимок.
    let content_commit = shell(
        repo,
        &format!("cargo dacc commit -m '[FEAT](core): the crate work content' -m 'Dacc-Work: w-crate' -- {content}"),
        path,
    );
    ok(&content_commit, "commit of the content");
    let sha = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let record = |resolved: bool| review("w-crate", "a-reviewer", &sha, date, resolved);
    repo.write("doc/review/v-w-crate.rs", &record(false));
    // Проверка живёт в коммите до приземляющего: запись внутри самого приземляющего не считается.
    let review_commit = shell(
        repo,
        "cargo dacc commit -m '[DOCS](core): review of w-crate' -m 'Dacc-Work: w-crate' -- doc/review/v-w-crate.rs",
        path,
    );
    ok(&review_commit, "commit of the review");
    // Проверяющий не приземляет сам: тот же профиль — не независимость.
    let same = land_as("a-reviewer", "");
    assert_eq!(same.code, 1, "{}", same.output());
    assert!(
        same.verdict().ends_with("[review-not-independent]"),
        "{}",
        same.output()
    );
    // Открытая находка в записи формы фасада читается: приземление отказывает, пока она открыта.
    let open = land_as("a-author", "");
    assert_eq!(open.code, 1, "{}", open.output());
    assert!(
        open.verdict().ends_with("[review-open-findings]"),
        "{}",
        open.output()
    );
    repo.write("doc/review/v-w-crate.rs", &record(true));
    let resolved = shell(
        repo,
        "cargo dacc commit -m '[DOCS](core): the finding is resolved' -m 'Dacc-Work: w-crate' -- doc/review/v-w-crate.rs",
        path,
    );
    ok(&resolved, "commit of the resolved finding");
    // Другой профиль приземляет: проверка привязана к коммиту содержания и читается из записи формы фасада.
    let reviewed = land_as("a-author", "");
    ok(&reviewed, "work done w-crate after the review");
    assert!(
        reviewed.verdict().starts_with("COMMIT OK "),
        "{}",
        reviewed.output()
    );
}

/// После приземлений срезы нового проекта остаются открытыми и названы.
fn landed_state(repo: &TempRepo, path: &str, rfc: &str) {
    // После приземлений срезы нового проекта остаются открытыми: срез закрывается, когда у
    // спецификации среза есть исполнитель контракта (запись инварианта), а у черновика, который
    // пишет `init`, его нет. Состояние названо, а не скрыто: `status` перечисляет три среза и
    // остаётся успешным.
    let after = shell(repo, "cargo dacc status", path);
    ok(&after, "status after the landings");
    assert_eq!(after.verdict(), "STATUS OK (3 items)", "{}", after.output());
    for slice in ["s-adopt-dacc", "s-profiles", "s-review"] {
        assert!(
            after.stdout.contains(&format!(
                "{slice} not closable: specification {rfc} has no invariant record"
            )),
            "{slice}: {}",
            after.stdout
        );
    }
    assert!(after.stdout.contains("stale: none"), "{}", after.stdout);
    for work in ["w-adopt-dacc", "w-profiles", "w-crate"] {
        let state = shell(repo, &format!("cargo dacc work state {work}"), path);
        assert!(
            state.stdout.contains("landed"),
            "{work}: {}",
            state.output()
        );
    }
}

#[test]
fn a_new_project_goes_from_init_to_a_reviewed_landing() {
    let (repo, path) = new_project("init-e2e");
    let (year, month, day) = today();
    let adr = format!("adr-{year}-001");
    let rfc = format!("rfc_{year}_001");

    let init = init_step(&repo, &path);
    clean_after_init(&repo, &path);
    land_printed(&repo, &path, &init);
    second_work(&repo, &path, &adr, &rfc);
    reviewed_crate_work(&repo, &path, (&adr, &rfc), (year, month, day));
    landed_state(&repo, &path, &rfc);
}
