//! Точный тест в своей цели (ADR-2026-079, работа w-review-binding-durable). Предмет
//! RedBefore — не имя функции, а тест: член рабочего пространства, цель cargo и полный
//! путь функции в ней. Красный и зелёный прогоны запускают ровно эту цель с фильтром
//! `--exact <путь>` и требуют, чтобы исполнился один тест; одноимённая функция другой
//! цели не засчитывается никогда.
//!
//! Как разрешается файл. Член — ближайший каталог вверх от файла, чей `Cargo.toml` несёт
//! `[package]`; имя — оттуда. Цель по пути внутри члена:
//!
//! - `tests/<bin>.rs`, `tests/<bin>/main.rs` — интеграционный бинарь `--test <bin>`;
//!   `tests/<bin>/<модуль>.rs` — его модуль, если у `<bin>` есть `main.rs`;
//! - `src/…` — юнит-тест: `--lib`, если есть `src/lib.rs`, иначе бинарь (`src/bin/<имя>`,
//!   запись `[[bin]]` с `path = "src/main.rs"` или имя пакета), путь модуля — по файлу
//!   (`src/tests.rs` — `tests::<fn>`, `src/a/b.rs` — `a::b::<fn>`) и по вложенным `mod x { }`.
//!
//! Границы. Доктесты и тесты бинаря с собственным `main` (`harness = false`) этим правилом
//! не разрешаются: доктест не лежит в тестовом файле, а такой бинарь не печатает строк
//! libtest, и ни один тест там не исполняется — отказ `red-before-not-run`. Файл-модуль,
//! которым не владеет ни одна цель (`tests/<dir>/…` без `main.rs`), не разрешается. Подключён
//! ли модуль к цели, правило не читает: отцеплённый модуль даёт ноль исполненных тестов.

use crate::code;
use crate::proof::{fn_is_a_test, split_inline, strip_qualifiers, RedFail};
use std::path::Path;

/// Цель cargo.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Test(String),
    Lib,
    Bin(String),
}

/// Разрешённый тест: член, цель, полный путь функции и файл.
#[derive(Clone, Debug)]
pub(crate) struct Target {
    pub(crate) member: String,
    pub(crate) kind: Kind,
    pub(crate) path: String,
    pub(crate) file: String,
}

impl Target {
    /// Имя цели в предмете: интеграционный бинарь, `lib` или бинарь.
    pub(crate) fn label(&self) -> &str {
        match &self.kind {
            Kind::Test(name) | Kind::Bin(name) => name,
            Kind::Lib => "lib",
        }
    }

    /// Разрешённая форма предмета: `<цель>::<путь>`.
    pub(crate) fn subject(&self) -> String {
        format!("{}::{}", self.label(), self.path)
    }

    /// Аргументы cargo, выбирающие эту цель.
    pub(crate) fn cargo_args(&self) -> Vec<String> {
        let mut args = vec!["-p".to_owned(), self.member.clone()];
        match &self.kind {
            Kind::Test(name) => args.extend(["--test".to_owned(), name.clone()]),
            Kind::Lib => args.push("--lib".to_owned()),
            Kind::Bin(name) => args.extend(["--bin".to_owned(), name.clone()]),
        }
        args
    }

    /// Имя функции: последний сегмент пути.
    pub(crate) fn name(&self) -> &str {
        self.path.rsplit("::").next().unwrap_or(&self.path)
    }
}

fn show(root: &Path, rev: &str, path: &str) -> Option<String> {
    crate::git::read(root, &["show", &format!("{rev}:{path}")])
}

fn exists(root: &Path, rev: &str, path: &str) -> bool {
    crate::git::succeeds(root, &["cat-file", "-e", &format!("{rev}:{path}")])
}

/// Значение `name = "…"` первой записи секции `header` манифеста.
fn name_in(manifest: &str, header: &str, path_is: Option<&str>) -> Option<String> {
    let mut sections = manifest
        .split("\n[")
        .map(|part| part.trim_start_matches('['));
    sections.find_map(|section| {
        let (title, body) = section.split_once('\n')?;
        if title.trim_end_matches(']').trim() != header.trim_matches(['[', ']']) {
            return None;
        }
        let value = |key: &str| {
            body.lines().find_map(|line| {
                let (name, value) = line.split_once('=')?;
                (name.trim() == key).then(|| value.trim().trim_matches('"').to_owned())
            })
        };
        match path_is {
            Some(path) if value("path").as_deref() != Some(path) => None,
            _ => value("name"),
        }
    })
}

/// Член файла: каталог и имя пакета.
fn member_of(root: &Path, rev: &str, file: &str) -> Result<(String, String), String> {
    let mut dir = file.rsplit_once('/').map_or("", |(dir, _)| dir).to_owned();
    loop {
        let manifest = if dir.is_empty() {
            "Cargo.toml".to_owned()
        } else {
            format!("{dir}/Cargo.toml")
        };
        if let Some(text) = show(root, rev, &manifest) {
            if let Some(name) = name_in(&text, "package", None) {
                return Ok((dir, name));
            }
        }
        match dir.rsplit_once('/') {
            Some((up, _)) => dir.truncate(up.len()),
            None if dir.is_empty() => return Err(format!("{file} lies in no cargo package")),
            None => dir.clear(),
        }
    }
}

/// Модули по пути файла под каталогом `under`: `a/b.rs` — `a::b`, `a/mod.rs` — `a`.
fn modules(under: &str) -> Vec<String> {
    let mut parts: Vec<String> = under.split('/').map(str::to_owned).collect();
    if let Some(last) = parts.pop() {
        match last.strip_suffix(".rs") {
            Some("mod" | "lib" | "main") if parts.is_empty() => {}
            Some("mod") => {}
            Some(stem) => parts.push(stem.to_owned()),
            None => parts.push(last),
        }
    }
    parts
}

/// Цель и модули файла `rel` внутри члена `dir`.
fn kind_of(
    root: &Path,
    rev: &str,
    dir: &str,
    package: &str,
    rel: &str,
) -> Result<(Kind, Vec<String>), String> {
    let at = |path: &str| {
        if dir.is_empty() {
            path.to_owned()
        } else {
            format!("{dir}/{path}")
        }
    };
    if let Some(under) = rel.strip_prefix("tests/") {
        return match under.split_once('/') {
            None => Ok((Kind::Test(under.trim_end_matches(".rs").to_owned()), vec![])),
            Some((bin, "main.rs")) => Ok((Kind::Test(bin.to_owned()), vec![])),
            Some((bin, rest)) if exists(root, rev, &at(&format!("tests/{bin}/main.rs"))) => {
                Ok((Kind::Test(bin.to_owned()), modules(rest)))
            }
            Some((bin, _)) => Err(format!(
                "{rel} is a module of no test target: tests/{bin}/ has no main.rs"
            )),
        };
    }
    let Some(under) = rel.strip_prefix("src/") else {
        return Err(format!(
            "{rel} is neither a test target nor a unit-test file of a package"
        ));
    };
    if exists(root, rev, &at("src/lib.rs")) {
        return Ok((Kind::Lib, modules(under)));
    }
    if let Some(bin) = under.strip_prefix("bin/") {
        return Ok(match bin.split_once('/') {
            None => (Kind::Bin(bin.trim_end_matches(".rs").to_owned()), vec![]),
            Some((name, rest)) => (Kind::Bin(name.to_owned()), modules(rest)),
        });
    }
    let manifest = show(root, rev, &at("Cargo.toml")).unwrap_or_default();
    let name =
        name_in(&manifest, "[bin]", Some("src/main.rs")).unwrap_or_else(|| package.to_owned());
    Ok((Kind::Bin(name), modules(under)))
}

/// Модули, в которые вложена строка `index`: `mod x { … }` с отступом, как держит rustfmt.
fn inline_modules(lines: &[&str], index: usize) -> Vec<String> {
    let mut stack: Vec<(String, usize)> = Vec::new();
    for line in &lines[..index] {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        if trimmed.starts_with('}') {
            while stack.last().is_some_and(|(_, at)| *at >= indent) {
                stack.pop();
            }
            continue;
        }
        let (_, rest) = split_inline(trimmed);
        let rest = strip_qualifiers(rest);
        if let Some(declared) = rest.strip_prefix("mod ") {
            let name: String = declared
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() && declared[name.len()..].trim_start().starts_with('{') {
                stack.push((name, indent));
            }
        }
    }
    stack.into_iter().map(|(name, _)| name).collect()
}

/// Тесты файла `file` в дереве `rev`, каждый разрешён в свою цель.
pub(crate) fn tests_in_file(root: &Path, rev: &str, file: &str) -> Result<Vec<Target>, String> {
    let text = show(root, rev, file).ok_or_else(|| format!("{file} is not read from {rev}"))?;
    let (dir, package) = member_of(root, rev, file)?;
    let rel = if dir.is_empty() {
        file
    } else {
        file.strip_prefix(&format!("{dir}/")).unwrap_or(file)
    };
    let (kind, base) = kind_of(root, rev, &dir, &package, rel)?;
    let lines: Vec<&str> = text.lines().collect();
    let mut found: Vec<Target> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let (_, rest) = split_inline(line);
        let Some(declared) = strip_qualifiers(rest).strip_prefix("fn ") else {
            continue;
        };
        let name: String = declared
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if name.is_empty() || !fn_is_a_test(&text, &name) {
            continue;
        }
        let mut path = base.clone();
        path.extend(inline_modules(&lines, index));
        path.push(name);
        let target = Target {
            member: package.clone(),
            kind: kind.clone(),
            path: path.join("::"),
            file: file.to_owned(),
        };
        if !found.iter().any(|t| t.path == target.path) {
            found.push(target);
        }
    }
    Ok(found)
}

/// Подходит ли предмет цели. Принимаются: `<цель>::<путь>` (`lib::tests::f`, `<bin>::f`);
/// прежняя форма `<основа файла>::<fn>`, которую до этого правила писал сам инструмент
/// (`tests::f` для `src/tests.rs`, для интеграционного теста она равна `<bin>::f`); путь
/// модуля внутри цели; голое имя.
fn accepts(target: &Target, subject: &str) -> bool {
    let tail = |rest: &str| target.path == rest || target.path.ends_with(&format!("::{rest}"));
    match subject.split_once("::") {
        Some((first, rest)) => {
            let stem = crate::red_detect::bin_of(&target.file);
            ((target.label() == first || stem == first) && tail(rest)) || tail(subject)
        }
        None => target.name() == subject,
    }
}

/// Предмет `<цель>::<путь>` или голое имя среди тестов файлов `files` дерева `rev`:
/// ровно один — разрешён; ни одного — отказ; несколько — «ambiguous» с перечнем.
pub(crate) fn resolve(
    root: &Path,
    rev: &str,
    files: &[String],
    subject: &str,
) -> Result<Target, RedFail> {
    let unknown = |why: String| (code::RED_BEFORE_UNKNOWN, why);
    let mut all: Vec<Target> = Vec::new();
    let mut unresolved: Vec<String> = Vec::new();
    for file in files {
        match tests_in_file(root, rev, file) {
            Ok(found) => all.extend(found),
            Err(why) => unresolved.push(why),
        }
    }
    let matches: Vec<&Target> = all
        .iter()
        .filter(|target| accepts(target, subject))
        .collect();
    match matches.as_slice() {
        [one] => Ok((*one).clone()),
        [] if !unresolved.is_empty() => Err((
            code::RED_BEFORE_NOT_RUN,
            format!(
                "RedBefore test {subject} cannot be run: no cargo target for the test files of the work ({})",
                unresolved.join("; ")
            ),
        )),
        [] => Err(unknown(format!(
            "RedBefore test {subject} is not a test of the test files the work added or changed in the landed tree; accepted forms: <target>::<path> (lib::tests::f, <bin>::f), the older <file stem>::<fn> (tests::f for src/tests.rs), the module path inside the target, or the bare <fn> when it is the only one"
        ))),
        many => Err(unknown(format!(
            "RedBefore test {subject} is ambiguous: name it <target>::<path>; candidates: {}",
            many.iter()
                .map(|target| format!("{} ({})", target.subject(), target.file))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

/// Итог прогона одного теста.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Ran {
    Passed,
    Failed,
    /// Сборка прошла, но ровно одного теста с этим путём не исполнилось.
    NotExecuted,
    /// Сборка не прошла.
    NotBuilt,
}

/// Итог теста `path` по выводу libtest и коду cargo. Строка `test <путь> ... ok|FAILED` с
/// точным путём — ровно одна; чужая функция с таким именем в другой цели строки с этим
/// путём не даёт, потому что цель запускается одна.
pub(crate) fn outcome(path: &str, success: bool, stdout: &str) -> Ran {
    if !success && !stdout.lines().any(|line| line.starts_with("running ")) {
        return Ran::NotBuilt;
    }
    let (mut passed, mut failed) = (0, 0);
    for line in stdout.lines() {
        let Some((name, state)) = line
            .strip_prefix("test ")
            .and_then(|rest| rest.rsplit_once(" ... "))
        else {
            continue;
        };
        if name == path {
            passed += usize::from(state.starts_with("ok"));
            failed += usize::from(state.starts_with("FAILED"));
        }
    }
    match (passed, failed) {
        (1, 0) => Ran::Passed,
        (0, 1) => Ran::Failed,
        _ => Ran::NotExecuted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modules_follow_the_file_path() {
        assert_eq!(modules("tests.rs"), ["tests"]);
        assert_eq!(modules("a/b.rs"), ["a", "b"]);
        assert_eq!(modules("a/mod.rs"), ["a"]);
        assert!(modules("lib.rs").is_empty());
        assert!(modules("main.rs").is_empty());
    }

    #[test]
    fn inline_modules_nest_by_indent() {
        let text = "mod a {\n    mod b {\n        #[test]\n        fn f() {}\n    }\n\n    #[test]\n    fn g() {}\n}\n\n#[test]\nfn h() {}\n";
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(inline_modules(&lines, 3), ["a", "b"]);
        assert_eq!(inline_modules(&lines, 7), ["a"]);
        assert!(inline_modules(&lines, 11).is_empty());
    }

    #[test]
    fn a_manifest_names_the_package_and_the_bin() {
        let text = "[package]\nname = \"dacc-cli\"\n\n[[bin]]\nname = \"cargo-dacc\"\npath = \"src/main.rs\"\n\n[lints]\nworkspace = true\n";
        assert_eq!(name_in(text, "package", None).as_deref(), Some("dacc-cli"));
        assert_eq!(
            name_in(text, "[bin]", Some("src/main.rs")).as_deref(),
            Some("cargo-dacc")
        );
        assert_eq!(name_in(text, "[bin]", Some("src/other.rs")), None);
    }

    /// Члены и цели в рабочем пространстве: интеграционный бинарь, юнит-тест библиотеки по
    /// файлу и по вложенному `mod`, юнит-тест бинаря с записью `[[bin]]`, модуль бинаря
    /// интеграционного теста; файл без владельца не разрешается.
    #[test]
    fn files_resolve_to_members_and_targets() {
        let root = std::env::temp_dir().join(format!("dacc-target-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let write = |path: &str, text: &str| {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        let test = "#[test]\nfn t() {}\n";
        write(
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/lib\", \"crates/app\"]\n",
        );
        write("crates/lib/Cargo.toml", "[package]\nname = \"lib-x\"\n");
        write("crates/lib/src/lib.rs", "");
        write("crates/lib/src/tests.rs", test);
        write(
            "crates/lib/src/a/b_tests.rs",
            "mod inner {\n    #[test]\n    fn t() {}\n}\n",
        );
        write("crates/lib/tests/it.rs", test);
        write("crates/lib/tests/dir/main.rs", "mod part;\n");
        write("crates/lib/tests/dir/part.rs", test);
        write("crates/lib/tests/helper/mod.rs", test);
        write(
            "crates/app/Cargo.toml",
            "[package]\nname = \"app-x\"\n\n[[bin]]\nname = \"tool\"\npath = \"src/main.rs\"\n",
        );
        write("crates/app/src/main.rs", "");
        write("crates/app/src/work_tests.rs", test);
        let git = |args: &[&str]| {
            let status = std::process::Command::new("git")
                .current_dir(&root)
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .stdout(std::process::Stdio::null())
                .status()
                .unwrap();
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q"]);
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "x"]);
        let subject = |file: &str| {
            let found = tests_in_file(&root, "HEAD", file);
            found.map(|found| found.iter().map(Target::subject).collect::<Vec<_>>())
        };
        let args = |file: &str| tests_in_file(&root, "HEAD", file).unwrap()[0].cargo_args();
        assert_eq!(subject("crates/lib/tests/it.rs").unwrap(), ["it::t"]);
        assert_eq!(
            args("crates/lib/tests/it.rs"),
            ["-p", "lib-x", "--test", "it"]
        );
        assert_eq!(
            subject("crates/lib/src/tests.rs").unwrap(),
            ["lib::tests::t"]
        );
        assert_eq!(args("crates/lib/src/tests.rs"), ["-p", "lib-x", "--lib"]);
        assert_eq!(
            subject("crates/lib/src/a/b_tests.rs").unwrap(),
            ["lib::a::b_tests::inner::t"]
        );
        assert_eq!(
            subject("crates/lib/tests/dir/part.rs").unwrap(),
            ["dir::part::t"]
        );
        assert_eq!(
            args("crates/app/src/work_tests.rs"),
            ["-p", "app-x", "--bin", "tool"]
        );
        assert_eq!(
            subject("crates/app/src/work_tests.rs").unwrap(),
            ["tool::work_tests::t"]
        );
        subject("crates/lib/tests/helper/mod.rs")
            .expect_err("вспомогательный модуль принят за тест");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Строка теста с точным путём — ровно одна; имя в чужом модуле и чужой тест не считаются;
    /// сборка, не прошедшая, отличается от нуля исполненных.
    #[test]
    fn the_outcome_is_read_by_the_exact_path() {
        let failed = "running 1 test\ntest probe ... FAILED\n";
        assert_eq!(outcome("probe", false, failed), Ran::Failed);
        assert_eq!(
            outcome("probe", true, "running 1 test\ntest probe ... ok\n"),
            Ran::Passed
        );
        // Чужой путь с тем же именем: у него другой путь.
        let sibling = "running 2 tests\ntest m::probe ... FAILED\ntest other ... ok\n";
        assert_eq!(outcome("probe", false, sibling), Ran::NotExecuted);
        assert_eq!(outcome("m::probe", false, sibling), Ran::Failed);
        // Нет строк теста: отбор пуст — не исполнен; сборки не было — не собрано.
        assert_eq!(
            outcome("probe", true, "running 0 tests\n"),
            Ran::NotExecuted
        );
        assert_eq!(
            outcome("probe", false, "error: could not compile\n"),
            Ran::NotBuilt
        );
        assert_eq!(
            outcome("probe", true, "running 1 test\ntest probe ... ignored\n"),
            Ran::NotExecuted
        );
    }
}
