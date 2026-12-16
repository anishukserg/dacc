//! RedBefore по коммитам работы (ADR-2026-079, работа w-review-binding-durable): откуда
//! снимается доказательство, что накладывается, какой тест и в какой цели запускается.
//! Ритуал «содержимое закоммичено, проверка называет его коммит, `work done` без путей»
//! оставляет приземляемому коммиту журнал, а содержимое работы лежит в нескольких
//! коммитах; красный и зелёный прогоны должны быть про одно и то же дерево работы.
//!
//! Откуда ([`plan`]). Коммиты работы — [`crate::work_range::commits`] и приземляемый.
//! Приземляемый коммит добавляет или меняет тестовые файлы — доказательство с него.
//! Иначе файлы вне каталога реестра меняет один коммит — доказательство с него (единственный
//! коммит содержимого работы; нет ни одного — отказ `red-before-none-found`, он называет
//! правило). Несколько — по диапазону работы: красный прогон на родителе самого старого
//! коммита работы вне реестра, с тестовыми файлами коммитов работы в их состоянии на дереве
//! приземления; сборка, которая не прошла, там красным не считается (`red-before-not-run`:
//! в диапазоне она не отличает тест без правки от теста, которому не хватает чужого
//! коммита), а у одного коммита прежнее правило сохраняется — отказ сборки красный.
//!
//! Какой тест ([`crate::test_target`]). Предмет разрешается в член, цель cargo и полный путь
//! функции. И красный, и зелёный прогон запускают ровно эту цель с `--exact <путь>`: исполниться
//! обязан один тест — красный упал, зелёный прошёл. Ноль исполненных — отказ
//! `red-before-not-run`, называющий цель и путь; одноимённая функция другой цели не
//! засчитывается. Голое имя разрешается, только если оно одно среди тестов файлов, которые
//! работа добавила или изменила; иначе «ambiguous». Автопоиск сохраняет разрешённую форму
//! `<цель>::<путь>`.
//!
//! Зелёная половина ([`green`]) одна для всех режимов: когда доказательство снято не с самого
//! приземляемого коммита, красные тесты обязаны исполниться на дереве приземления и пройти
//! там (общий ярус калитки не ловит тест, убранный чужим коммитом или не проходящий).
//!
//! Границы. Чужие коммиты между самым старым коммитом работы и приземлением правила не видят:
//! тест, которому для сборки нужен чужой коммит, в диапазоне получает `red-before-not-run`.
//! Доктесты и тесты с собственным `main` правило не разрешает ([`crate::test_target`]). Юнит-тест
//! красен на родителе, только если его модуль уже подключён там: строка `mod` в той же правке
//! даёт ноль исполненных тестов.

use crate::code;
use crate::git::{self, Repo};
use crate::proof::{self, carries_tests, fn_is_a_test, short, RedFail};
use crate::red_detect::{candidates, changed_test_files, not_run, run_tree};
use crate::test_target::{self, outcome, Ran, Target};
use crate::work_range;
use std::path::Path;

/// Откуда снимается доказательство и как судится его красная половина.
pub(crate) struct Plan {
    landing: String,
    /// Ревизия, чьё дерево хранит тесты работы: коммит доказательства или приземляемый.
    source: String,
    /// Ревизия красного прогона; `None` — у коммита нет родителя.
    base: Option<String>,
    /// Коммиты, чьи изменения задают тестовые файлы и кандидатов, от старых к новым.
    commits: Vec<String>,
    /// Сборка, которая не прошла, на родителе красная: один коммит содержимого.
    lenient: bool,
}

fn single(repo: &Repo, landing: &str, at: &str) -> Plan {
    Plan {
        landing: landing.to_owned(),
        source: at.to_owned(),
        base: git::read(
            &repo.root,
            &["rev-parse", "--verify", "--quiet", &format!("{at}^")],
        ),
        commits: vec![at.to_owned()],
        lenient: true,
    }
}

/// Откуда снимать доказательство приземления `landing` работы `id`.
pub(crate) fn plan(repo: &Repo, landing: &str, id: &str) -> Plan {
    let carries = changed_test_files(&repo.root, &format!("{landing}^"), landing)
        .is_ok_and(|files| !files.is_empty());
    if carries {
        return single(repo, landing, landing);
    }
    let mut all = vec![landing.to_owned()];
    all.extend(work_range::commits(repo, landing, id));
    let content: Vec<&String> = all
        .iter()
        .filter(|commit| work_range::outside_registry(repo, commit))
        .collect();
    match content.as_slice() {
        [] => single(repo, landing, landing),
        [only] => single(repo, landing, only),
        [.., oldest] => {
            let base = git::read(&repo.root, &["rev-parse", &format!("{oldest}^")]);
            match base {
                Some(base) => Plan {
                    landing: landing.to_owned(),
                    source: landing.to_owned(),
                    base: Some(base),
                    commits: all.into_iter().rev().collect(),
                    lenient: false,
                },
                None => single(repo, landing, landing),
            }
        }
    }
}

impl Plan {
    /// Строка для вывода, когда доказательство снято не с приземляемого коммита.
    pub(crate) fn note(&self) -> Option<String> {
        if self.lenient && self.source != self.landing {
            return Some(format!(
                "red-before: the landing commit changes nothing outside the registry; the proof is taken from commit {} of the work",
                short(&self.source)
            ));
        }
        let base = self.base.as_deref()?;
        (!self.lenient).then(|| {
            format!(
                "red-before: {} commits of the work; the red run is on {}, the parent of the oldest one that changes files outside the registry",
                self.commits.len(),
                short(base)
            )
        })
    }

    /// Зелёная половина нужна, когда доказательство снято не с самого приземляемого коммита.
    fn needs_green(&self) -> bool {
        !(self.lenient && self.source == self.landing)
    }

    fn base(&self) -> Result<&str, RedFail> {
        self.base.as_deref().ok_or_else(|| {
            not_run(format!(
                "commit {} has no parent to run the RedBefore test on",
                short(&self.source)
            ))
        })
    }

    /// Где стоит красный прогон: для текста отказов.
    fn parent_text(&self, base: &str) -> String {
        if self.lenient {
            format!(
                "the parent {}, with the test files of the commit laid over it",
                short(base)
            )
        } else {
            format!(
                "{}, the parent of the oldest commit of the work, with the test files of the work laid over it",
                short(base)
            )
        }
    }

    /// Тестовые файлы, которые коммиты доказательства добавили или изменили и которые есть
    /// в дереве `source`.
    fn files(&self, repo: &Repo) -> Vec<String> {
        let mut files: Vec<String> = Vec::new();
        for commit in &self.commits {
            let listed = changed_test_files(&repo.root, &format!("{commit}^"), commit);
            for (_, path) in listed.unwrap_or_default() {
                let stays = git::succeeds(
                    &repo.root,
                    &["cat-file", "-e", &format!("{}:{path}", self.source)],
                );
                if stays && !files.contains(&path) {
                    files.push(path);
                }
            }
        }
        files
    }

    /// Дерево красного прогона получает поверх себя тестовые файлы работы в состоянии
    /// `source`; вспомогательный модуль без тестов, который уже был на родителе, не
    /// накладывается — в нём может лежать сама починка (работа w-red-before-support).
    fn overlay(&self, repo: &Repo, base: &str, tree: &Path) -> Result<(), String> {
        let root = &repo.root;
        for path in self.files(repo) {
            let blob = git::command(root)
                .args(["cat-file", "blob", &format!("{}:{path}", self.source)])
                .output()
                .map_err(|error| error.to_string())?;
            if !blob.status.success() {
                return Err(format!("{path} is not read from the commit"));
            }
            let existed = git::succeeds(root, &["cat-file", "-e", &format!("{base}:{path}")]);
            if existed && !carries_tests(&String::from_utf8_lossy(&blob.stdout)) {
                continue;
            }
            let target = tree.join(&path);
            if let Some(dir) = target.parent() {
                std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
            }
            std::fs::write(&target, &blob.stdout).map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    /// Тесты-кандидаты: добавленные или с изменённым телом в коммитах доказательства, которые
    /// есть в дереве `source`, каждый разрешён в свою цель. Второе — файлы, которые не
    /// разрешились.
    fn tests(&self, repo: &Repo) -> Result<(Vec<Target>, Vec<String>), RedFail> {
        let (mut found, mut unresolved): (Vec<Target>, Vec<String>) = (Vec::new(), Vec::new());
        for commit in &self.commits {
            let listed = candidates(&repo.root, &format!("{commit}^"), commit)
                .map_err(|problem| not_run(format!("candidate tests are not read: {problem}")))?;
            for candidate in listed {
                let text = git::read(
                    &repo.root,
                    &["show", &format!("{}:{}", self.source, candidate.path)],
                );
                if !text.is_some_and(|text| fn_is_a_test(&text, &candidate.name)) {
                    continue;
                }
                match test_target::tests_in_file(&repo.root, &self.source, &candidate.path) {
                    Ok(targets) => {
                        for target in targets.into_iter().filter(|t| t.name() == candidate.name) {
                            if !found.iter().any(|f| same(f, &target)) {
                                found.push(target);
                            }
                        }
                    }
                    Err(why) => unresolved.push(why),
                }
            }
        }
        Ok((found, unresolved))
    }

    /// Красный прогон целей `targets` на родителе с наложенными тестовыми файлами.
    fn red(&self, repo: &Repo, targets: &[Target]) -> Result<Vec<Ran>, RedFail> {
        let base = self.base()?;
        let ran = run_exact(repo, base, targets, &|tree| self.overlay(repo, base, tree))?;
        if !self.lenient && ran.contains(&Ran::NotBuilt) {
            return Err(not_run(format!(
                "the tests of the work, laid over {}, the parent of its oldest commit, do not build there: across several commits a build that fails is not a red test (it cannot be told from a test that lacks a commit of another work): make the test fail when it runs, or land the work in one content commit",
                short(base)
            )));
        }
        Ok(ran)
    }

    /// Названный `--red-before`: тест есть среди тестов файлов работы, падает на родителе и
    /// (когда доказательство снято не с приземляемого коммита) проходит на дереве приземления.
    pub(crate) fn proves(&self, repo: &Repo, subject: &str) -> Result<(), RedFail> {
        proof::named_test(&repo.root, &self.source, subject)?;
        let target = test_target::resolve(&repo.root, &self.source, &self.files(repo), subject)?;
        let base = self.base()?;
        let ran = self.red(repo, std::slice::from_ref(&target))?;
        match ran[0] {
            Ran::Failed | Ran::NotBuilt => {}
            Ran::Passed => {
                return Err((
                    code::RED_BEFORE_GREEN,
                    format!(
                        "RedBefore test {subject} passes on {}: it does not prove the fix",
                        self.parent_text(base)
                    ),
                ))
            }
            Ran::NotExecuted => {
                return Err(not_run(format!(
                    "RedBefore test {subject} did not execute on {}: `cargo test {}` ran no test at the exact path {} (a module not attached to the target, or another name)",
                    self.parent_text(base),
                    target.cargo_args().join(" "),
                    target.path
                )))
            }
        }
        if self.needs_green() {
            green(repo, &self.landing, std::slice::from_ref(&target))?;
        }
        Ok(())
    }

    /// Предметы RedBefore, найденные автопоиском, — разрешённая форма `<цель>::<путь>`: красные
    /// на родителе и (когда доказательство снято не с приземляемого коммита) зелёные на
    /// дереве приземления, от старых к новым.
    pub(crate) fn detect(&self, repo: &Repo, work: &str) -> Result<Vec<String>, RedFail> {
        let none = |why: String| (code::RED_BEFORE_NONE_FOUND, why);
        let (targets, unresolved) = self.tests(repo)?;
        let rule = format!(
            "the proof is taken from the landing commit or, when it carries no test file, from the commits of the work with the trailer `Dacc-Work: {work}` that add or change test files"
        );
        if targets.is_empty() {
            let skipped = if unresolved.is_empty() {
                String::new()
            } else {
                format!(
                    "; not resolved to a cargo target: {}",
                    unresolved.join("; ")
                )
            };
            return Err(none(format!(
                "no test in a test file added or changed by the commits of the work is left in the tree of commit {}: there is no test to show red on the parent ({rule}){skipped}",
                short(&self.source)
            )));
        }
        let base = self.base()?;
        let ran = self.red(repo, &targets)?;
        let red: Vec<&Target> = targets
            .iter()
            .zip(&ran)
            .filter(|(_, ran)| matches!(ran, Ran::Failed | Ran::NotBuilt))
            .map(|(target, _)| target)
            .collect();
        if red.is_empty() {
            let silent: Vec<String> = targets
                .iter()
                .zip(&ran)
                .filter(|(_, ran)| **ran == Ran::NotExecuted)
                .map(|(target, _)| {
                    format!(
                        "{} (`cargo test {}`)",
                        target.subject(),
                        target.cargo_args().join(" ")
                    )
                })
                .collect();
            if !silent.is_empty() {
                return Err(not_run(format!(
                    "no test executed on {}: {}",
                    self.parent_text(base),
                    silent.join(", ")
                )));
            }
            return Err(none(format!(
                "none of the {} tests added or changed by the commits of the work fails on {}: {}",
                targets.len(),
                self.parent_text(base),
                subjects(&targets)
            )));
        }
        let owned: Vec<Target> = red.into_iter().cloned().collect();
        if !self.needs_green() {
            return Ok(owned.iter().map(Target::subject).collect());
        }
        let passed = green(repo, &self.landing, &owned)?;
        Ok(passed.iter().map(Target::subject).collect())
    }
}

fn same(a: &Target, b: &Target) -> bool {
    a.member == b.member && a.kind == b.kind && a.path == b.path
}

fn subjects(targets: &[Target]) -> String {
    let all: Vec<String> = targets.iter().map(Target::subject).collect();
    all.join(", ")
}

/// Цели `targets` на дереве `rev` (после `prepare`): по одному запуску cargo на цель с
/// фильтром `--exact <путь>` всех её тестов.
fn run_exact(
    repo: &Repo,
    rev: &str,
    targets: &[Target],
    prepare: &dyn Fn(&Path) -> Result<(), String>,
) -> Result<Vec<Ran>, RedFail> {
    let mut ran: Vec<Option<Ran>> = (0..targets.len()).map(|_| None).collect();
    for (index, target) in targets.iter().enumerate() {
        if ran[index].is_some() {
            continue;
        }
        let args = target.cargo_args();
        let group: Vec<usize> = (index..targets.len())
            .filter(|at| targets[*at].cargo_args() == args)
            .collect();
        let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let mut names: Vec<&str> = vec!["--exact"];
        names.extend(group.iter().map(|at| targets[*at].path.as_str()));
        let run = run_tree(repo, rev, &arg_refs, &names, prepare)?;
        for at in group {
            ran[at] = Some(outcome(&targets[at].path, run.success, &run.stdout));
        }
    }
    Ok(ran.into_iter().flatten().collect())
}

/// Зелёная половина доказательства, одна для всех режимов: каждая цель из `red` обязана
/// исполниться на дереве приземления `landing` (ровно один тест по точному пути) и пройти.
/// Остаются прошедшие; ни одной — отказ, называющий цель и путь.
fn green(repo: &Repo, landing: &str, red: &[Target]) -> Result<Vec<Target>, RedFail> {
    let ran = run_exact(repo, landing, red, &|_| Ok(()))?;
    let mut passed: Vec<Target> = Vec::new();
    let mut why: Vec<String> = Vec::new();
    for (target, ran) in red.iter().zip(ran) {
        let state = match ran {
            Ran::Passed => {
                passed.push(target.clone());
                continue;
            }
            Ran::Failed => "fails",
            Ran::NotExecuted => "did not execute (a removed or detached test, or another path)",
            Ran::NotBuilt => "cannot be run (no such target, or the tests do not build)",
        };
        why.push(format!(
            "{} {state}: `cargo test {}` at the exact path {}",
            target.subject(),
            target.cargo_args().join(" "),
            target.path
        ));
    }
    if passed.is_empty() {
        return Err(not_run(format!(
            "the red test must exist on the landed tree {} and pass there, and it does not: {}",
            short(landing),
            why.join("; ")
        )));
    }
    Ok(passed)
}
