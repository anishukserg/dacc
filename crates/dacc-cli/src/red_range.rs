//! RedBefore по коммитам работы (ADR-2026-079, работа w-review-binding-durable).
//! Ритуал «содержимое закоммичено, проверка называет его коммит, `work done` без
//! путей» оставляет приземляемому коммиту журнал, а содержимое работы лежит в нескольких
//! коммитах. Красный и зелёный прогоны должны быть про одно и то же дерево работы,
//! поэтому тесты берутся в состоянии дерева приземления.
//!
//! Какие коммиты. Коммиты работы — [`crate::work_range::commits`] и приземляемый.
//! Приземляемый коммит добавляет или меняет тестовые файлы — доказательство
//! снимается с него, как прежде: его тест лежит в его диффе, и общий ярус калитки
//! его исполняет. Иначе файлы вне каталога реестра меняет один коммит — красный
//! прогон с него, как прежде (единственный коммит содержимого работы; нет ни одного —
//! отказ `red-before-none-found`, он называет правило). Несколько — красный прогон по
//! всему диапазону работы:
//!
//! - кандидаты — тесты в тестовых файлах, которые коммиты работы добавили или в
//!   которых изменили тело функции, но только те, что есть в дереве приземления:
//!   тест, удалённый поздним коммитом, кандидатом не бывает;
//! - красный прогон — на родителе самого старого коммита работы вне каталога
//!   реестра, с тестовыми файлами коммитов работы в их состоянии на дереве
//!   приземления: тест обязан упасть при выполнении. Сборка, которая не прошла,
//!   красным не считается — отказ `red-before-not-run` (в диапазоне она не отличает
//!   тест без правки от теста, которому не хватает чужого коммита); один коммит
//!   содержимого прежнее правило сохраняет: отказ сборки там красный.
//!
//! Зелёная половина одна для обоих путей ([`green`]) и не зависит от режима: когда
//! доказательство снято не с самого приземляемого коммита, красные предметы обязаны
//! существовать в дереве приземления, исполниться там и пройти, а не только полный
//! ярус калитки быть зелёным (он тест, убранный чужим коммитом или не проходящий,
//! в этом положении не поймал бы).
//!
//! Граница. Чужие коммиты между самым старым коммитом работы и приземлением правила не
//! видят: тест, которому для сборки нужен чужой коммит, получает отказ
//! `red-before-not-run`, а не красный. Тест на родителе, который проходит, остаётся
//! зелёным: правка до теста или вместе с ним доказательство находят, тест, зелёный и
//! без правки, — нет.

use crate::code;
use crate::git::{self, Repo};
use crate::proof::{self, carries_tests, fn_is_a_test, short, RedFail};
use crate::red_detect::{self, candidates, changed_test_files, run_tree, status, Candidate};
use crate::work_range;
use std::path::Path;

/// Откуда снимается доказательство.
pub(crate) enum Plan {
    /// С одного коммита: прежнее правило (родитель коммита с его тестовыми файлами).
    At(String),
    /// По всем коммитам работы.
    Range(Range),
}

impl Plan {
    /// Названный `--red-before` по этому плану: красная половина — прежняя для одного
    /// коммита, по диапазону для нескольких; зелёная половина ([`green`]) одна для обоих
    /// и нужна, когда доказательство снято не с приземляемого коммита `landing`.
    pub(crate) fn proves(&self, repo: &Repo, landing: &str, subject: &str) -> Result<(), RedFail> {
        match self {
            Plan::At(at) => {
                proof::red_before_proves(repo, at, subject)?;
                if at != landing {
                    green(repo, landing, &[subject.to_owned()])?;
                }
                Ok(())
            }
            Plan::Range(range) => proves(repo, range, subject),
        }
    }

    /// Предметы RedBefore, найденные по этому плану, — те же правила, что у [`Plan::proves`].
    pub(crate) fn detect(
        &self,
        repo: &Repo,
        landing: &str,
        work: &str,
    ) -> Result<Vec<String>, RedFail> {
        match self {
            Plan::At(at) => {
                let red = red_detect::detect(repo, at, work)?;
                if at == landing {
                    Ok(red)
                } else {
                    green(repo, landing, &red)
                }
            }
            Plan::Range(range) => detect(repo, range, work),
        }
    }
}

/// Коммиты работы с их началом.
pub(crate) struct Range {
    landing: String,
    /// Коммиты работы и приземляемый, от старых к новым.
    commits: Vec<String>,
    /// Родитель самого старого коммита работы вне каталога реестра.
    base: String,
}

impl Range {
    /// Сколько коммитов судит доказательство.
    pub(crate) fn len(&self) -> usize {
        self.commits.len()
    }

    pub(crate) fn base(&self) -> &str {
        &self.base
    }
}

/// Откуда снимать доказательство приземления `landing` работы `id`.
pub(crate) fn plan(repo: &Repo, landing: &str, id: &str) -> Plan {
    // Приземляемый коммит сам добавляет или меняет тестовые файлы: доказательство
    // снимается с него, как до ритуала с коммитом одного журнала.
    let carries = changed_test_files(&repo.root, &format!("{landing}^"), landing)
        .is_ok_and(|files| !files.is_empty());
    if carries {
        return Plan::At(landing.to_owned());
    }
    let mut all = vec![landing.to_owned()];
    all.extend(work_range::commits(repo, landing, id));
    let content: Vec<&String> = all
        .iter()
        .filter(|commit| work_range::outside_registry(repo, commit))
        .collect();
    match content.as_slice() {
        [] => Plan::At(landing.to_owned()),
        [only] => Plan::At((*only).clone()),
        [.., oldest] => {
            let base = git::read(&repo.root, &["rev-parse", &format!("{oldest}^")]);
            match base {
                Some(base) => Plan::Range(Range {
                    landing: landing.to_owned(),
                    commits: all.into_iter().rev().collect(),
                    base,
                }),
                None => Plan::At(landing.to_owned()),
            }
        }
    }
}

fn not_run(reason: String) -> RedFail {
    (code::RED_BEFORE_NOT_RUN, reason)
}

/// Тесты коммитов работы, которые есть в дереве приземления, от старых к новым.
fn tests(repo: &Repo, range: &Range) -> Result<Vec<Candidate>, RedFail> {
    let mut found: Vec<Candidate> = Vec::new();
    for commit in &range.commits {
        let listed = candidates(&repo.root, &format!("{commit}^"), commit)
            .map_err(|problem| not_run(format!("candidate tests are not read: {problem}")))?;
        for candidate in listed {
            let landed = git::read(
                &repo.root,
                &["show", &format!("{}:{}", range.landing, candidate.path)],
            );
            let stays = landed.is_some_and(|text| fn_is_a_test(&text, &candidate.name));
            if stays && !found.iter().any(|f| f.subject == candidate.subject) {
                found.push(candidate);
            }
        }
    }
    Ok(found)
}

/// Тестовые файлы коммитов работы, существующие в дереве приземления, и их статус
/// на родителе начала (`A` — файла там нет).
fn overlay(repo: &Repo, range: &Range, tree: &Path) -> Result<(), String> {
    let root = &repo.root;
    let mut done: Vec<String> = Vec::new();
    for commit in &range.commits {
        for (_, path) in changed_test_files(root, &format!("{commit}^"), commit)? {
            if done.contains(&path) {
                continue;
            }
            done.push(path.clone());
            let blob = git::command(root)
                .args(["cat-file", "blob", &format!("{}:{path}", range.landing)])
                .output()
                .map_err(|error| error.to_string())?;
            if !blob.status.success() {
                continue;
            }
            let existed =
                git::succeeds(root, &["cat-file", "-e", &format!("{}:{path}", range.base)]);
            if existed && !carries_tests(&String::from_utf8_lossy(&blob.stdout)) {
                continue;
            }
            let target = tree.join(&path);
            if let Some(dir) = target.parent() {
                std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
            }
            std::fs::write(&target, &blob.stdout).map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

/// Вывод красного прогона; сборка, которая не прошла, — отказ «не исполнен».
fn red_run(repo: &Repo, range: &Range, names: &[&str]) -> Result<String, RedFail> {
    let run = run_tree(repo, &range.base, &[], names, |tree| {
        overlay(repo, range, tree)
    })?;
    if !run.stdout.lines().any(|line| line.starts_with("running ")) && !run.success {
        return Err(not_run(format!(
            "the tests of the work, laid over {}, the parent of its oldest commit, do not build there: across several commits a build that fails is not a red test (it cannot be told from a test that lacks a commit of another work): make the test fail when it runs, or land the work in one content commit",
            short(&range.base)
        )));
    }
    Ok(run.stdout)
}

/// Зелёная половина доказательства, одна для обоих путей: красные предметы `red`
/// (`<bin>::<fn>` или имя) обязаны существовать в дереве приземления `landing`,
/// исполниться там и пройти; остаются те, что прошли. Нужна всякий раз, когда
/// доказательство снято не с самого приземляемого коммита (его тест лежит в его диффе,
/// и общий ярус калитки его исполняет): коммит одного журнала, единственный коммит
/// содержимого, диапазон работы. Тест, убранный поздним коммитом, и тест, не
/// проходящий нигде, красными на родителе остаются, а здесь отказывают.
pub(crate) fn green(repo: &Repo, landing: &str, red: &[String]) -> Result<Vec<String>, RedFail> {
    let mut passed = Vec::new();
    for subject in red {
        if passes(repo, landing, subject)? {
            passed.push(subject.clone());
        }
    }
    if passed.is_empty() {
        return Err(not_run(format!(
            "the red test {} did not run and pass on the landed tree {}: a proof test must exist there and be green (it is removed by a later commit, or it fails)",
            red.join(", "),
            short(landing)
        )));
    }
    Ok(passed)
}

/// Предмет проходит на дереве приземления. `<bin>::<fn>` сверяется по паре: в дереве есть
/// тестовый файл бинаря `<bin>` с тестом `<fn>`, а бинарь интеграционного теста
/// (`tests/<bin>.rs`, `tests/<bin>/main.rs`) исполняется один (`--test <bin>`): одноимённая
/// функция другого бинаря за доказательство не сходит. Голое имя — по имени.
fn passes(repo: &Repo, landing: &str, subject: &str) -> Result<bool, RedFail> {
    let name = subject.rsplit("::").next().unwrap_or(subject);
    let mut target: Vec<&str> = Vec::new();
    if let Some((bin, _)) = subject.split_once("::") {
        let files: Vec<String> = proof::test_fn_files(&repo.root, landing, name)
            .into_iter()
            .filter(|file| proof::is_test_file(file) && red_detect::bin_of(file) == bin)
            .collect();
        if files.is_empty() {
            return Err(not_run(format!(
                "RedBefore test {subject} is not a test of the landed tree {}: it has no test `{name}` in the test binary `{bin}`",
                short(landing)
            )));
        }
        let target_file = |file: &String| {
            file == &format!("tests/{bin}.rs")
                || file.ends_with(&format!("/tests/{bin}.rs"))
                || file.ends_with(&format!("tests/{bin}/main.rs"))
        };
        if files.iter().any(target_file) {
            target = vec!["--test", bin];
        }
    }
    let run = run_tree(repo, landing, &target, &[name], |_| Ok(()))?;
    if !run.stdout.lines().any(|line| line.starts_with("running ")) {
        return Err(not_run(format!(
            "the tests of the landed tree {} did not run: nothing shows the proof test {subject} passing there",
            short(landing)
        )));
    }
    Ok(matches!(status(name, &run.stdout), (true, false)))
}

/// Предметы RedBefore, найденные по коммитам работы: красные на родителе начала и
/// зелёные на дереве приземления, от старых к новым.
pub(crate) fn detect(repo: &Repo, range: &Range, work: &str) -> Result<Vec<String>, RedFail> {
    let none = |why: String| (code::RED_BEFORE_NONE_FOUND, why);
    let found = tests(repo, range)?;
    if found.is_empty() {
        return Err(none(format!(
            "no test in a test file added or changed by the {} commits of the work (the trailer `Dacc-Work: {work}` and the landing commit) is left in the landed tree: there is no test to show red on the parent of the oldest of them",
            range.len()
        )));
    }
    let names: Vec<&str> = found.iter().map(|c| c.name.as_str()).collect();
    let out = red_run(repo, range, &names)?;
    let red: Vec<&Candidate> = found.iter().filter(|c| status(&c.name, &out).1).collect();
    if red.is_empty() {
        return Err(none(format!(
            "none of the {} tests added or changed by the commits of the work fails on {}, the parent of its oldest commit: {}",
            found.len(),
            short(&range.base),
            red_detect::subjects(&found)
        )));
    }
    let red_subjects: Vec<String> = red.iter().map(|c| c.subject.clone()).collect();
    green(repo, &range.landing, &red_subjects)
}

/// Названный `--red-before`: тест есть в дереве приземления, падает на родителе
/// начала и проходит на дереве приземления.
pub(crate) fn proves(repo: &Repo, range: &Range, subject: &str) -> Result<(), RedFail> {
    let name = proof::named_test(&repo.root, &range.landing, subject)?;
    let out = red_run(repo, range, &[name])?;
    let (passed, failed) = status(name, &out);
    if !failed {
        let why = if passed {
            "passes on"
        } else {
            "matched no test on"
        };
        return Err((
            code::RED_BEFORE_GREEN,
            format!(
                "RedBefore test {subject} {why} {}, the parent of the oldest commit of the work, with the test files of the work laid over it: it does not prove the fix",
                short(&range.base)
            ),
        ));
    }
    green(repo, &range.landing, &[subject.to_owned()])?;
    Ok(())
}
