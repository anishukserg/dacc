//! Слияние судится по каждой ручке ослабления храповика (работа w-merge-loosening, дефект ревью
//! v-grant-landed-by-work). Опорное дерево слияния — автоматическое слияние его родителей
//! (`git merge-tree --write-tree`); ручки слияния — то, чем его дерево шире опорного, теми же
//! функциями, что у обычного коммита. Правка при разрешении слияния ослабляет, как правка обычного
//! коммита; слияние без правок ничего не даёт; что стороны внесли своими коммитами, судится в них.
//! Файл, который стороны правили одинаково близко (конфликт), сравнивается с каждым родителем, и
//! ручки — объединение: шире более узкой из сторон. Без `git merge-tree` судится против каждого
//! родителя. Диапазонная проверка, хук commit-msg по индексу идущего слияния: здесь; приземление
//! слияния — `grant_landed_by_merge`, граница привязки ревью — `review_through_merge`.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
#[path = "support/merge.rs"]
mod merge;
use common::TempRepo;
use loosening::{allow, base, ALLOW_PATH, HEADER};
use merge::*;

fn rules(limit: usize) -> String {
    format!("{HEADER}r-file-size\tfile-lines\tlimit={limit},test_limit=500\n")
}

/// Текст долга члена `a` с добавленной строкой.
fn allow_plus() -> String {
    format!("{}r-env\tsrc/query/b.rs\t2\tw-dec\n", allow(3))
}

/// Главное: слияние, правка которого при разрешении добавила строку `dacc.allow`, отказано
/// диапазонной проверкой без `Dacc-Loosen`, а с причиной принято.
#[test]
fn a_merge_that_adds_an_allow_line_is_refused_by_the_range_check() {
    let repo = base("ml-allow", &rules(500));
    let start = head(&repo);
    unfinished_merge(&repo);
    repo.write(ALLOW_PATH, &allow_plus());
    conclude(&repo, "");

    assert_unstated(
        &range(&repo, &start),
        "dacc.allow entry added: crates/a/dacc.allow r-env src/query/b.rs (2)",
    );
    state_reason(&repo);
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Контроль: обычный коммит с той же строкой отказан той же ручкой.
#[test]
fn an_ordinary_commit_with_the_same_line_is_refused() {
    let repo = base("ml-allow-control", &rules(500));
    let start = head(&repo);
    repo.write("main.txt", "основная\n");
    commit(&repo, "[CHORE](cli): основная", "");
    repo.write(ALLOW_PATH, &allow_plus());
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): долг",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    assert_unstated(
        &range(&repo, &start),
        "dacc.allow entry added: crates/a/dacc.allow r-env src/query/b.rs (2)",
    );
}

/// Слияние без правок при разрешении ничего не даёт, хотя стороны внесли ослабления: их коммиты
/// несут трейлеры сами, и слияние их повторно не судит. Слияние обеих сторон в один файл по разным
/// местам (чистое) — тоже.
#[test]
fn a_clean_merge_gives_no_knob() {
    let repo = base("ml-clean", &rules(500));
    let start = head(&repo);
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("crates/b/dacc.allow", &allow(1));
    commit(&repo, "[CHORE](cli): долг стороны", REASON);
    repo.git(&["checkout", "-q", &main]);
    repo.write("crates/c/dacc.allow", &allow(1));
    commit(&repo, "[CHORE](cli): долг основной", REASON);
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    conclude(&repo, "");
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());

    // Один файл, правки далеко друг от друга: слияние чистое и тоже ничего не вносит.
    let repo = base("ml-clean-one-file", &rules(500));
    let lines = |extra: &[(usize, &str)]| {
        let mut text = String::from(HEADER);
        for n in 0..9 {
            text.push_str(&format!("r-env\tsrc/query/f{n}.rs\t1\tw-dec\n"));
        }
        for (at, line) in extra {
            let mut all: Vec<&str> = text.lines().collect();
            all.insert(*at, line);
            text = all.join("\n") + "\n";
        }
        text
    };
    repo.write(ALLOW_PATH, &lines(&[]));
    commit(&repo, "[CHORE](cli): долг", REASON);
    let start = head(&repo);
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write(
        ALLOW_PATH,
        &lines(&[(1, "r-env\tsrc/query/side.rs\t1\tw-dec")]),
    );
    commit(&repo, "[CHORE](cli): долг стороны", REASON);
    repo.git(&["checkout", "-q", &main]);
    repo.write(
        ALLOW_PATH,
        &lines(&[(10, "r-env\tsrc/query/main.rs\t1\tw-dec")]),
    );
    commit(&repo, "[CHORE](cli): долг основной", REASON);
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    conclude(&repo, "");
    let text = repo.git(&["show", "HEAD:crates/a/dacc.allow"]);
    assert!(
        text.contains("side.rs") && text.contains("main.rs"),
        "{text}"
    );
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Файл в конфликте сравнивается с каждым родителем: слияние, которое объединило строки обеих
/// сторон при разрешении, шире каждой из них, и судится (отказ в закрытую сторону). Платой за это
/// становится слияние, которое только объединило строки там, где git не слил их сам.
#[test]
fn a_conflicting_file_is_judged_against_each_parent() {
    let repo = base("ml-conflict", &rules(500));
    let start = head(&repo);
    let main = branch(&repo);
    let line = |name: &str| format!("{}r-env\tsrc/query/{name}.rs\t1\tw-dec\n", allow(3));
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write(ALLOW_PATH, &line("side"));
    commit(&repo, "[CHORE](cli): долг стороны", REASON);
    repo.git(&["checkout", "-q", &main]);
    repo.write(ALLOW_PATH, &line("main"));
    commit(&repo, "[CHORE](cli): долг основной", REASON);
    assert_eq!(
        repo.git_code(&["merge", "-q", "--no-ff", "--no-commit", "side"]),
        1
    );
    repo.write(
        ALLOW_PATH,
        &format!("{}r-env\tsrc/query/side.rs\t1\tw-dec\n", line("main")),
    );
    conclude(&repo, "");

    let run = range(&repo, &start);
    assert_unstated(
        &run,
        "dacc.allow entry added: crates/a/dacc.allow r-env src/query/side.rs",
    );
    assert!(
        run.output().contains("src/query/main.rs"),
        "{}",
        run.output()
    );
    state_reason(&repo);
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Октопус: опорное дерево — автоматическое слияние всех родителей по очереди. Без правок
/// ничего не даёт, правка при разрешении ослабляет.
#[test]
fn an_octopus_merge_is_judged_against_the_automatic_result() {
    for (edit, name) in [(false, "ml-octopus-clean"), (true, "ml-octopus-edit")] {
        let repo = base(name, &rules(500));
        let start = head(&repo);
        let main = branch(&repo);
        for (side, file) in [("s1", "crates/b/dacc.allow"), ("s2", "crates/c/dacc.allow")] {
            repo.git(&["checkout", "-q", "-b", side, &start]);
            repo.write(file, &allow(1));
            commit(&repo, "[CHORE](cli): долг стороны", REASON);
        }
        repo.git(&["checkout", "-q", &main]);
        repo.write("main.txt", "основная\n");
        commit(&repo, "[CHORE](cli): основная", "");
        repo.git(&["merge", "-q", "--no-commit", "s1", "s2"]);
        if edit {
            repo.write(ALLOW_PATH, &allow_plus());
        }
        conclude(&repo, "");
        let parents = repo.git(&["rev-list", "--parents", "-n", "1", "HEAD"]);
        assert_eq!(parents.split_whitespace().count(), 4, "{parents}");
        let run = range(&repo, &start);
        if edit {
            assert_unstated(&run, "dacc.allow entry added: crates/a/dacc.allow");
            assert!(
                !run.output().contains("crates/b/dacc.allow"),
                "{}",
                run.output()
            );
        } else {
            assert_eq!(run.code, 0, "{}", run.output());
        }
    }
}

/// Ручка, которую коммит одной из сторон сузил, возвращается слиянием, разрешённым в сторону,
/// ответвлённую до ужесточения: значение слияния равно значению одного из родителей, и это ничего
/// не оправдывает. Слияние без такой правки (автоматический результат) ручки не даёт.
#[test]
fn a_merge_that_brings_back_a_tightened_value_is_judged_for_every_knob() {
    let tighter_toml = "doctest_floor = \"60\"\ndebt_capacity = \"3\"\n";
    let cases: [(&str, &str, String, String, &[&str]); 3] = [
        (
            "dacc.toml",
            "dacc.toml",
            "doctest_floor = \"47\"\n".to_owned(),
            tighter_toml.to_owned(),
            &[
                "doctest_floor lowered: 60 -> 47",
                "debt_capacity removed (3 → none)",
            ],
        ),
        (
            "dacc.rules",
            "dacc.rules",
            rules(500),
            rules(400),
            &["dacc.rules", "r-file-size"],
        ),
        (
            "allow",
            ALLOW_PATH,
            allow(3),
            allow(2),
            &["dacc.allow measure raised: crates/a/dacc.allow r-env src/query/a.rs 2 -> 3"],
        ),
    ];
    for (name, path, from, tight, knobs) in cases {
        for back in [true, false] {
            let repo = base(&format!("ml-back-{name}-{back}"), &rules(500));
            repo.write(path, &from);
            commit(&repo, "[CHORE](cli): исходное", REASON);
            let start = head(&repo);
            let main = branch(&repo);
            repo.git(&["checkout", "-q", "-b", "side"]);
            repo.write("side.txt", "сторона\n");
            commit(&repo, "[CHORE](cli): сторона", "");
            repo.git(&["checkout", "-q", &main]);
            repo.write(path, &tight);
            commit(&repo, "[CHORE](cli): ужесточение", "");
            repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
            if back {
                repo.git(&["checkout", "side", "--", path]);
            }
            conclude(&repo, "");
            let run = range(&repo, &start);
            if back {
                assert_eq!(run.code, 1, "{name}: {}", run.output());
                for knob in knobs {
                    assert!(
                        run.output().contains(knob),
                        "{name}: нет «{knob}»: {}",
                        run.output()
                    );
                }
                state_reason(&repo);
                let run = range(&repo, &start);
                assert_eq!(run.code, 0, "{name}: {}", run.output());
            } else {
                assert_eq!(run.code, 0, "{name} без правки: {}", run.output());
            }
        }
    }
}

/// Хук commit-msg судит слияние, которое делается (`MERGE_HEAD`): индекс сравнивается с
/// автоматическим слиянием HEAD и `MERGE_HEAD`, а не с HEAD. Слияние без правок, принёсшее
/// ослабление стороны, трейлера не требует; правка при разрешении — требует и называется.
#[test]
fn the_commit_msg_hook_judges_a_merge_being_made() {
    let repo = base("ml-hook", &rules(500));
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("crates/b/dacc.allow", &allow(1));
    commit(&repo, "[CHORE](cli): долг стороны", REASON);
    repo.git(&["checkout", "-q", &main]);
    repo.write("main.txt", "основная\n");
    commit(&repo, "[CHORE](cli): основная", "");
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    let plain = repo.outside("merge-plain.txt", &loosening::message(None));
    let stated = repo.outside("merge-stated.txt", &loosening::message(Some(REASON)));
    let hook = |file: &std::path::Path| {
        repo.tool(&["hook", "commit-msg", file.to_str().expect("путь в UTF-8")])
    };

    // Без правок: стороне судит её коммит.
    let run = hook(&plain);
    assert_eq!(run.code, 0, "{}", run.output());

    // Правка при разрешении: строка долга члена `a`.
    repo.write(ALLOW_PATH, &allow_plus());
    repo.git(&["add", "-A"]);
    let run = hook(&plain);
    assert_ne!(run.code, 0, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(
        out.contains("crates/a/dacc.allow r-env src/query/b.rs"),
        "{out}"
    );
    assert!(
        !out.contains("crates/b/dacc.allow"),
        "ручка стороны названа: {out}"
    );
    let run = hook(&stated);
    assert_eq!(run.code, 0, "{}", run.output());

    // Настоящий `git commit`: `MERGE_HEAD` лежит, пока хук работает, и хук отказывает так же.
    let refused = repo.git_code(&["commit", "-q", "-m", &loosening::message(None)]);
    assert_ne!(refused, 0, "хук принял слияние с правкой без причины");
    repo.git(&["commit", "-q", "-m", &loosening::message(Some(REASON))]);
    let parents = repo.git(&["rev-list", "--parents", "-n", "1", "HEAD"]);
    assert_eq!(parents.split_whitespace().count(), 3, "{parents}");
}

/// Слияние, которое git делает сам (`git merge` без правок), хук тоже судит по автоматическому
/// слиянию: ослабление стороны трейлера слиянию не требует.
#[test]
fn a_clean_merge_made_by_git_merge_passes_the_hook() {
    let repo = base("ml-hook-merge", &rules(500));
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("crates/b/dacc.allow", &allow(1));
    commit(&repo, "[CHORE](cli): долг стороны", REASON);
    repo.git(&["checkout", "-q", &main]);
    repo.write("main.txt", "основная\n");
    commit(&repo, "[CHORE](cli): основная", "");
    repo.git(&[
        "merge",
        "-q",
        "--no-ff",
        "-m",
        &loosening::message(None),
        "side",
    ]);
    let parents = repo.git(&["rev-list", "--parents", "-n", "1", "HEAD"]);
    assert_eq!(parents.split_whitespace().count(), 3, "{parents}");
}

/// Каталог с `git`, который не знает `merge-tree` (git до 2.38), впереди пути. Возвращает значение
/// `PATH` для инструмента.
fn path_without_merge_tree(repo: &TempRepo) -> String {
    let path = std::env::var("PATH").expect("PATH");
    let real = std::env::split_paths(&path)
        .map(|dir| dir.join("git"))
        .find(|candidate| candidate.is_file())
        .expect("git в PATH");
    let script = format!(
        "#!/bin/sh\nfor arg in \"$@\"; do\n  if [ \"$arg\" = merge-tree ]; then\n    exit 129\n  fi\ndone\nexec '{}' \"$@\"\n",
        real.display()
    );
    repo.executable(".git/shim/git", &script);
    format!("{}:{path}", repo.path(".git/shim").display())
}

/// Без `git merge-tree` слияние судится против каждого родителя и не наследует значение одной
/// стороны: правка при разрешении ослабляет, как с ним, и отказ говорит, что опорного дерева нет.
/// Слияние без правок, принёсшее ослабление стороны, строже: оно шире родителя без неё.
#[test]
fn without_merge_tree_a_merge_is_judged_against_every_parent() {
    let repo = base("ml-fallback", &rules(500));
    let start = head(&repo);
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("crates/b/dacc.allow", &allow(1));
    commit(&repo, "[CHORE](cli): долг стороны", REASON);
    repo.git(&["checkout", "-q", &main]);
    repo.write("main.txt", "основная\n");
    commit(&repo, "[CHORE](cli): основная", "");
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    conclude(&repo, "");
    let path = path_without_merge_tree(&repo);
    let run = repo.tool_env(
        &["msg-check", "--range", &format!("{start}..HEAD")],
        &[("PATH", &path)],
    );
    assert_unstated(&run, "dacc.allow entry added: crates/b/dacc.allow");
    assert!(run.output().contains("git merge-tree"), "{}", run.output());
    // С git, который знает merge-tree, то же слияние чисто.
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());
}
