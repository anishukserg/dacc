//! Хук pre-push и `push-check` как одна проверка (решение 83, работа
//! w-push-check, первый круг ревью): диапазон хука — подмножество диапазона
//! push-check, push по адресу, вердикт вершины, список внешних имён. Вердикты
//! пишет настоящий `push-check`, хук идёт в обоих видах — sh и `hook pre-push`.
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::similar_names, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;
mod push_support;

use common::TempRepo;
use push_support::{both, both_input, commit, install_hook, ZERO};
use std::fs;

const VERSION: &str = push_support::TOOL_VERSION;

fn head(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

fn verdict_text(repo: &TempRepo) -> String {
    fs::read_to_string(repo.path(".git/dacc-push-verdicts")).unwrap_or_default()
}

/// Репозиторий с хуком, манифестом, политикой зависимостей, удалённым `origin` и
/// одним коммитом `base`.
fn repo(name: &str) -> (TempRepo, String) {
    let repo = TempRepo::new(name);
    install_hook(&repo, VERSION);
    repo.write("deny.toml", "[advisories]\n");
    repo.git(&["remote", "add", "origin", "/nonexistent/origin.git"]);
    repo.write("a.txt", "a\n");
    let base = commit(&repo, "база");
    (repo, base)
}

/// Все ответы хука — выполнено или отказ с кодом `code`.
fn all_answer(runs: [(&'static str, common::Run); 2], code: i32) {
    for (kind, run) in runs {
        assert_eq!(run.code, code, "{kind}: {}", run.output());
    }
}

/// Коммит удалённой ветки другого имени, влитый в локальную, push-check не
/// судит (он на удалённом), и хук не требует у него вердикта, хотя
/// `<удалённая вершина>..<локальная>` его содержит: push `feature:main`.
#[test]
fn a_commit_of_another_remote_branch_needs_no_verdict_in_the_hook() {
    let (repo, base) = repo("range-subset");
    repo.git(&["checkout", "-q", "-b", "other"]);
    repo.write("x.txt", "x\n");
    let other = commit(&repo, "чужая ветка");
    repo.git(&["checkout", "-q", "master"]);
    repo.write("y.txt", "y\n");
    commit(&repo, "своя ветка");
    repo.git(&[
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "[CHORE](cli): слияние",
        "-m",
        "Dacc-Work: w-001",
        "other",
    ]);
    let merge = head(&repo);
    repo.git(&["branch", "feature"]);
    repo.git(&["update-ref", "refs/remotes/origin/other", &other]);
    repo.git(&["update-ref", "refs/remotes/origin/main", &base]);

    let checked = repo.tool(&["push-check", "origin", "--tip", "feature"]);
    assert_eq!(checked.code, 0, "{}", checked.output());
    assert!(
        !verdict_text(&repo).contains(&other),
        "чужой коммит судился"
    );

    let input = format!("refs/heads/feature {merge} refs/heads/main {base}\n");
    all_answer(both_input(&repo, "origin", "url", &input), 0);
}

/// Push по адресу: хук и push-check находят удалённое по `url` и `pushurl`;
/// адрес, которого нет ни у одного удалённого, — мгновенный отказ одной строкой.
#[test]
fn a_push_by_address_is_judged_as_a_push_to_its_remote() {
    let (repo, base) = repo("range-url");
    repo.git(&["remote", "add", "second", "/nonexistent/second.git"]);
    repo.git(&[
        "config",
        "remote.origin.pushurl",
        "/nonexistent/origin-push.git",
    ]);
    repo.git(&["update-ref", "refs/remotes/second/master", &base]);
    repo.write("b.txt", "b\n");
    let next = commit(&repo, "следующий");

    // `base` лежит в ветках second: судится один коммит, и хук требует тоже один.
    let checked = repo.tool(&["push-check", "/nonexistent/second.git", "--format", "json"]);
    assert_eq!(checked.code, 0, "{}", checked.output());
    assert!(
        checked.verdict().contains("\"remote\":\"second\""),
        "{}",
        checked.output()
    );
    assert!(
        !verdict_text(&repo).contains(&base),
        "{}",
        verdict_text(&repo)
    );
    let line = [("refs/heads/master", next.as_str(), ZERO)];
    for address in ["/nonexistent/second.git", "second"] {
        all_answer(both(&repo, address, "/nonexistent/second.git", &line), 0);
    }

    // Адрес из pushurl другого удалённого: тот же отказ или проход, что по имени.
    all_answer(
        both(
            &repo,
            "/nonexistent/origin-push.git",
            "/nonexistent/origin-push.git",
            &line,
        ),
        1,
    );
    let checked = repo.tool(&["push-check", "/nonexistent/origin-push.git"]);
    assert_eq!(checked.code, 0, "{}", checked.output());
    all_answer(
        both(
            &repo,
            "/nonexistent/origin-push.git",
            "/nonexistent/origin-push.git",
            &line,
        ),
        0,
    );

    // Адреса нет ни у одного удалённого.
    for (kind, run) in both(
        &repo,
        "/nonexistent/stranger.git",
        "/nonexistent/stranger.git",
        &line,
    ) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert_eq!(
            run.stderr.trim_end(),
            "pre-push: push to a configured remote by name or URL",
            "{kind}"
        );
    }
    let refused = repo.tool(&["push-check", "/nonexistent/stranger.git"]);
    assert_eq!(refused.code, 2, "{}", refused.output());
    assert!(
        refused.stderr.contains("not configured"),
        "{}",
        refused.output()
    );
}

/// Вершина без своего вердикта cargo-deny не уходит, даже когда вердикты
/// коммитов есть: `HEAD~1:master` после push-check по HEAD.
#[test]
fn every_pushed_tip_needs_its_own_tip_verdict() {
    let (repo, base) = repo("range-tip");
    repo.write("b.txt", "b\n");
    let top = commit(&repo, "второй");
    assert_eq!(repo.tool(&["push-check", "origin"]).code, 0);
    let verdicts = verdict_text(&repo);
    assert!(
        verdicts.contains(&format!("{top} {VERSION} tip")),
        "{verdicts}"
    );
    assert!(
        !verdicts.contains(&format!("{base} {VERSION} tip")),
        "{verdicts}"
    );

    let older = [("HEAD~1", base.as_str(), "refs/heads/master", ZERO)];
    let input: String = older
        .iter()
        .map(|(l, s, r, z)| format!("{l} {s} {r} {z}\n"))
        .collect();
    for (kind, run) in both_input(&repo, "origin", "url", &input) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert!(
            run.stderr.contains("tip without a tip verdict")
                && run
                    .stderr
                    .contains(&format!("cargo dacc push-check origin --tip {base}")),
            "{kind}: {}",
            run.output()
        );
    }
    // Вершина самого push-check — вершине вердикт; хук пропускает обе.
    let checked = repo.tool(&["push-check", "origin", "--tip", "HEAD~1"]);
    assert_eq!(checked.code, 0, "{}", checked.output());
    all_answer(both_input(&repo, "origin", "url", &input), 0);
    // Вердикт по `--tip` не выдаётся вершине, которую deny отказал.
    fs::write(
        repo.beside(common::tools::FAKE_TOOLS_DIR).join("cargo-deny"),
        "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'cargo-deny 0.0.0'; exit 0; fi\necho 'error[vulnerability]: RUSTSEC-0000-0000' >&2\nexit 1\n",
    )
    .expect("подставной cargo-deny");
    repo.write("c.txt", "c\n");
    let third = commit(&repo, "третий");
    let refused = repo.tool(&["push-check", "origin"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        !verdict_text(&repo).contains(&third),
        "{}",
        verdict_text(&repo)
    );
}

/// Вердикты, данные при пустом списке внешних имён, не действуют, когда список
/// задан или изменён; `push-check` начинает файл заново и судит историю.
#[test]
fn a_change_of_the_external_name_list_voids_the_verdicts() {
    let (repo, _) = repo("range-names");
    let tip = head(&repo);
    let list = repo.path(".git/info/dacc-external-names");
    assert_eq!(repo.tool(&["push-check", "origin"]).code, 0);
    let line = [("refs/heads/master", tip.as_str(), ZERO)];
    all_answer(both(&repo, "origin", "url", &line), 0);
    // Пустой файл — то же, что нет файла.
    fs::write(&list, "").expect("пустой список");
    all_answer(both(&repo, "origin", "url", &line), 0);

    for names in ["zzvneshniy\n", "zzdrugoy\n"] {
        fs::write(&list, names).expect("список");
        for (kind, run) in both(&repo, "origin", "url", &line) {
            assert_eq!(run.code, 1, "{kind}: {}", run.output());
            assert!(
                run.stderr
                    .contains("cargo dacc push-check origin --tip refs/heads/master")
                    && run.stderr.contains("external-name list"),
                "{kind}: {}",
                run.output()
            );
            assert!(!run.output().contains("zz"), "{kind}: имя в выводе");
        }
        assert_eq!(repo.tool(&["push-check", "origin"]).code, 0);
        let text = verdict_text(&repo);
        assert!(text.starts_with("# names "), "{text}");
        assert!(!text.contains("zz"), "имена в файле вердиктов");
        assert_eq!(text.lines().count(), 3, "файл начат заново: {text}");
        all_answer(both(&repo, "origin", "url", &line), 0);
    }
    // Вердикт, данный до заголовка (прежний формат файла), не действует.
    fs::write(
        repo.path(".git/dacc-push-verdicts"),
        format!("{tip} {VERSION}\n{tip} {VERSION} tip\n"),
    )
    .expect("файл прежнего формата");
    all_answer(both(&repo, "origin", "url", &line), 1);
}

/// Аннотированный тег — объект сам по себе, а вердикты выданы коммиту: хук
/// ищет вердикт по коммиту, на который тег указывает, и в обоих видах. Лёгкий
/// тег уходит по-прежнему, ссылка на дерево отказана одной строкой.
#[test]
fn an_annotated_tag_is_judged_by_the_commit_it_points_at() {
    let (repo, base) = repo("range-tag");
    repo.git(&["tag", "-a", "-m", "аннотированный", "v1"]);
    repo.git(&["tag", "light"]);
    let object = repo.git(&["rev-parse", "v1"]).trim().to_owned();
    assert_ne!(object, base);
    let tree = repo.git(&["rev-parse", "HEAD^{tree}"]).trim().to_owned();
    let tag = [("refs/tags/v1", object.as_str(), ZERO)];

    for (kind, run) in both(&repo, "origin", "url", &tag) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert!(
            run.stderr
                .contains("cargo dacc push-check origin --tip refs/tags/v1"),
            "{kind}: {}",
            run.output()
        );
    }
    let checked = repo.tool(&["push-check", "origin", "--tip", "v1"]);
    assert_eq!(checked.code, 0, "{}", checked.output());
    all_answer(both(&repo, "origin", "url", &tag), 0);
    let light = [("refs/tags/light", base.as_str(), ZERO)];
    all_answer(both(&repo, "origin", "url", &light), 0);

    let bare = [("refs/tags/tree", tree.as_str(), ZERO)];
    for (kind, run) in both(&repo, "origin", "url", &bare) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert!(
            run.stderr
                .contains("pre-push: refs/tags/tree does not point at a commit"),
            "{kind}: {}",
            run.output()
        );
    }
}
