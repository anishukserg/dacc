//! Доказательство готовности (решение 15): калитка прошла на дереве, хэш
//! которого считается без каталога журнала.
//!
//! Событие журнала само меняет дерево коммита, поэтому доказательство
//! привязано не к хэшу коммита и не к хэшу дерева git, а к git-хэшу списка
//! `git ls-tree -r -z` дерева без каталога журнала. Разделитель — нулевой байт:
//! список не зависит от настройки core.quotePath, и хэш одного дерева
//! одинаков у всех.
//!
//! Вид доказательства RedBefore исполняется, а не только называется (работа
//! w-red-before-runs): названный тест дерева коммита накладывается вместе с
//! тестовыми файлами коммита на дерево родителя и запускается там
//! (`red_before_proves`); тест, не упавший на родителе, приземление не
//! доказывает.

use crate::code::{self, Code};
use crate::{git, layout, red_detect};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// Хэш дерева без журнала: и без прежнего каталога `journal/`, и без одной
/// записи `journal.toml` (решение 43). `journal` — каталог журнала из настройки
/// того дерева, о котором идёт речь (решение 20), `tree` — любой указатель на
/// дерево: sha дерева, коммит, `HEAD`.
#[dacc_derive::doc_anchor(id = "tree-hash-proof")]
pub fn content_hash(root: &Path, journal: &str, tree: &str) -> Option<String> {
    let listing = git::read(root, &["ls-tree", "-r", "-z", "--full-tree", tree])?;
    let journal_dir = format!("{journal}/");
    let journal_file = format!("{journal}.toml");
    let mut kept = String::new();
    for entry in listing.split('\0').filter(|entry| !entry.is_empty()) {
        let path = entry.split_once('\t').map_or("", |(_, path)| path);
        if !path.starts_with(&journal_dir) && path != journal_file {
            kept.push_str(entry);
            kept.push('\0');
        }
    }
    hash_stdin(root, &kept)
}

/// git-хэши файлов по содержимому, без фильтров git, в порядке путей; `None` —
/// хэш файла не посчитан.
pub fn file_hashes(root: &Path, files: &[PathBuf]) -> Vec<Option<String>> {
    if files.is_empty() {
        return Vec::new();
    }
    let mut input = String::new();
    for file in files {
        input.push_str(&file.to_string_lossy());
        input.push('\n');
    }
    let output = run_with_input(
        root,
        &["hash-object", "--no-filters", "--stdin-paths"],
        &input,
    );
    let mut hashes: Vec<Option<String>> = output
        .unwrap_or_default()
        .lines()
        .map(|line| Some(line.trim().to_owned()))
        .collect();
    hashes.resize(files.len(), None);
    hashes
}

/// Путь доказательства для хэша в общем каталоге git.
///
/// Доказательство принадлежит репозиторию, а не рабочей копии, в которой
/// прошла калитка: сессии изолируются связанными копиями (решение 4), и
/// проверка одного и того же дерева не должна исчезать вместе с копией.
pub fn path(common_dir: &Path, hash: &str) -> PathBuf {
    common_dir.join(layout::PROOFS_DIR).join(hash)
}

/// Подкаталог доказательств яруса записей в каталоге доказательств
/// (ADR-2026-077, работа w-gate-records-tier): `dacc-proofs/records/<хэш>`.
///
/// Вердикт яруса записей слабее вердикта яруса коммита: он не гонял clippy и
/// тесты крейтов, не зависящих от реестра, и не гонял атаки. Лежи он в обычном
/// файле `dacc-proofs/<хэш>`, хук взял бы его как «дерево без журнала уже
/// проверено» для приземления и для коммита с флагом `--commit-tier`. Хуже:
/// каталог общий для всех рабочих копий репозитория, а в них могут работать
/// разные версии инструмента, и версия, не знающая яруса, приняла бы такой файл
/// за обычное доказательство, что бы в нём ни было написано. Поэтому
/// доказательство яруса лежит в другом месте, которого прежняя версия не читает
/// вовсе, а [`accepted`] читает его только для яруса записей. Прежние файлы
/// работают как раньше.
const RECORDS_DIR: &str = "records";

/// Путь доказательства яруса записей для хэша: рядом с каталогом обычных, а
/// не среди них.
fn records_path(common_dir: &Path, hash: &str) -> PathBuf {
    common_dir
        .join(layout::PROOFS_DIR)
        .join(RECORDS_DIR)
        .join(hash)
}

/// Сохраняет доказательство: время, человекочитаемый вердикт и структурный
/// вердикт в JSON (решение 22). Структура прежних доказательств отсутствует.
pub fn record(
    common_dir: &Path,
    hash: &str,
    verdict: &str,
    structured: Option<&str>,
) -> io::Result<()> {
    write(&path(common_dir, hash), verdict, structured)
}

/// Сохраняет доказательство яруса записей в его файл. Обычный файл того же
/// дерева не читается и не пишется: его читают все версии инструмента.
pub fn record_records(
    common_dir: &Path,
    hash: &str,
    verdict: &str,
    structured: Option<&str>,
) -> io::Result<()> {
    write(&records_path(common_dir, hash), verdict, structured)
}

fn write(file: &Path, verdict: &str, structured: Option<&str>) -> io::Result<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut text = format!("{}\n{verdict}\n", dacc_journal::time::now());
    if let Some(structured) = structured {
        text.push_str(structured);
        text.push('\n');
    }
    fs::write(file, text)
}

/// Человекочитаемый вердикт сохранённого доказательства для хэша, если его
/// принимает коммит этого яруса: `records_tier` — коммит идёт ярусом записей.
/// Обычное доказательство принимают все ярусы; доказательство яруса записей
/// принимает только он, а всякий другой коммит — приземление, коммит с флагом
/// `--commit-tier`, коммит кода — его не видит и проходит свой ярус
/// по-настоящему.
pub fn accepted(common_dir: &Path, hash: &str, records_tier: bool) -> Option<String> {
    let verdict = |file: PathBuf| {
        let text = fs::read_to_string(file).ok()?;
        text.lines().nth(1).map(str::to_owned)
    };
    verdict(path(common_dir, hash))
        .or_else(|| records_tier.then(|| verdict(records_path(common_dir, hash)))?)
}

/// Отказ RedBefore: стабильный код и текст.
pub type RedFail = (Code, String);

/// RedBefore исполняется (работы w-red-before-test и w-red-before-runs).
///
/// Название теста проверяется на дереве коммита: имя функции совпадает точно
/// (`fn <имя>(` или `fn <имя><`), над ней настоящий атрибут теста — `#[test]`,
/// путь на `::test`, `#[rstest]`; `#[cfg(test)]` и `#[cfg(not(test))]` тестом не
/// считаются — и лежит она в тестовом файле, чтобы её можно было наложить на
/// родителя. Затем дерево родителя с тестовыми файлами коммита поверх
/// выгружается в каталог git, и `cargo test` исполняет тест там: красный —
/// ненулевой код, падение теста или отказ сборки; зелёный тест, как и пустой
/// отбор, ничего не доказывает. `commit` — коммит, с которого снимается
/// доказательство: приземляемый или единственный коммит содержимого работы
/// ([`crate::red_range::plan`], ADR-2026-079); коммитов содержимого несколько —
/// доказательство по диапазону работы, [`crate::red_range::proves`].
pub fn red_before_proves(repo: &git::Repo, commit: &str, subject: &str) -> Result<(), RedFail> {
    let name = named_test(&repo.root, commit, subject)?;
    let parent = red_detect::parent_of(repo, commit)?;
    let run = red_detect::run_on_parent(repo, commit, &parent, &[name])?;
    match classify(name, run.success, &run.stdout) {
        Outcome::Red => Ok(()),
        Outcome::Green => Err((
            code::RED_BEFORE_GREEN,
            format!(
                "RedBefore test {subject} passes on the parent {} with the test files of the commit laid over it: it does not prove the fix",
                short(&parent)
            ),
        )),
        Outcome::Vacuous => Err((
            code::RED_BEFORE_GREEN,
            format!(
                "RedBefore test {subject} matched no test on the parent {}: nothing ran, nothing is proven",
                short(&parent)
            ),
        )),
    }
}

/// Имя теста названного предмета, проверенное на дереве `commit`: функция есть,
/// над ней атрибут теста, и лежит она в тестовом файле, чтобы её можно было
/// наложить на дерево без правки.
pub(crate) fn named_test<'a>(
    root: &Path,
    commit: &str,
    subject: &'a str,
) -> Result<&'a str, RedFail> {
    let name = subject.rsplit("::").next().unwrap_or(subject);
    let files = test_fn_files(root, commit, name);
    if files.is_empty() {
        return Err((
            code::RED_BEFORE_UNKNOWN,
            format!("RedBefore names no test of the commit tree: {subject}"),
        ));
    }
    if !files.iter().any(|file| is_test_file(file)) {
        return Err((
            code::RED_BEFORE_NOT_TEST_FILE,
            format!(
                "RedBefore test {subject} lives in {}, which is not a test file: the red test must live in a test file (a tests directory, tests.rs or *_tests.rs) so it can be laid over the parent without the fix",
                files.join(", ")
            ),
        ));
    }
    Ok(name)
}

pub(crate) fn short(sha: &str) -> &str {
    &sha[..sha.len().min(12)]
}

/// Файлы дерева коммита, где есть тест с таким именем: настоящий атрибут теста
/// над функцией. Имя ищется как фиксированная строка, без регулярного выражения.
pub(crate) fn test_fn_files(root: &Path, commit: &str, name: &str) -> Vec<String> {
    let (call, generic) = (format!("fn {name}("), format!("fn {name}<"));
    let hits = git::read(
        root,
        &[
            "grep", "-l", "-F", "-e", &call, "-e", &generic, commit, "--", "*.rs",
        ],
    )
    .unwrap_or_default();
    // git grep по ревизии префиксует каждый путь её именем — снимается оно.
    let prefix = format!("{commit}:");
    let mut files = Vec::new();
    for hit in hits.lines().map(str::trim).filter(|hit| !hit.is_empty()) {
        let file = hit.strip_prefix(&prefix).unwrap_or(hit);
        let text = git::read(root, &["show", &format!("{commit}:{file}")]);
        if text.is_some_and(|text| fn_is_a_test(&text, name)) {
            files.push(file.to_owned());
        }
    }
    files
}

/// Тестовый файл: в пути есть каталог `tests`, либо имя файла — `tests.rs` или
/// `*_tests.rs`. Только такие файлы накладываются на родителя.
pub(crate) fn is_test_file(path: &str) -> bool {
    let mut parts: Vec<&str> = path.split('/').collect();
    let Some(file) = parts.pop().and_then(|file| file.strip_suffix(".rs")) else {
        return false;
    };
    parts.contains(&"tests") || file == "tests" || file.ends_with("_tests")
}

/// Итог красного прогона для названного теста.
#[derive(Debug, PartialEq)]
enum Outcome {
    Red,
    Green,
    Vacuous,
}

/// Итог по выводу libtest и коду cargo. Строка `test <путь> ... FAILED` — тест
/// упал; `... ok` — прошёл, и чужое падение (имя — часть другого имени) его не
/// делает красным. Нет строк теста: код 0 — отбор пуст, иначе сборка не прошла.
fn classify(name: &str, success: bool, stdout: &str) -> Outcome {
    let (passed, failed) = red_detect::status(name, stdout);
    match (failed, passed, success) {
        (true, _, _) | (false, false, false) => Outcome::Red,
        (false, true, _) => Outcome::Green,
        (false, false, true) => Outcome::Vacuous,
    }
}

/// Тип атрибута над функцией.
#[derive(PartialEq)]
enum Attribute {
    Test,
    NotTest,
    Other,
}

/// `#[test]`, путь на `::test` (`#[tokio::test(..)]`) и `#[rstest]` — тест;
/// `#[cfg(not(test))]` выключает функцию из сборки тестов; остальное безразлично.
fn attribute(text: &str) -> Attribute {
    let body = text.trim_start_matches("#[");
    let path = body.split(['(', '=', ']']).next().unwrap_or("").trim();
    if path == "test" || path == "rstest" || path.ends_with("::test") || path.ends_with("::rstest")
    {
        Attribute::Test
    } else if path == "cfg" && body.replace(' ', "").contains("not(test)") {
        Attribute::NotTest
    } else {
        Attribute::Other
    }
}

/// Файл несёт хотя бы один тест: строка начинается с атрибута теста.
pub(crate) fn carries_tests(text: &str) -> bool {
    text.lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with("#["))
        .any(|line| attribute(line) == Attribute::Test)
}

/// Строка без атрибутов в её начале: `#[test] fn f()` — функция с атрибутом в
/// той же строке. Атрибуты возвращаются первыми.
pub(crate) fn split_inline(line: &str) -> (Vec<&str>, &str) {
    let (mut attributes, mut rest) = (Vec::new(), line.trim_start());
    while rest.starts_with("#[") {
        let Some(end) = rest.find(']') else { break };
        attributes.push(&rest[..=end]);
        rest = rest[end + 1..].trim_start();
    }
    (attributes, rest)
}

/// Функция `fn <name>` в тексте — тест: все атрибуты над ней (и в её строке)
/// собираются, пропуская пустые строки и комментарии; хвост многострочного
/// атрибута проходится до его первой строки; первая прочая строка останавливает
/// просмотр. Нужен атрибут теста и не нужен `cfg(not(test))`.
pub(crate) fn fn_is_a_test(text: &str, name: &str) -> bool {
    let lines: Vec<&str> = text.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        let (mut attributes, rest) = split_inline(line);
        let rest = strip_qualifiers(rest);
        if !(rest.starts_with(&format!("fn {name}(")) || rest.starts_with(&format!("fn {name}<"))) {
            continue;
        }
        let mut in_tail = false;
        for above in lines[..index].iter().rev().map(|above| above.trim()) {
            if above.starts_with("#[") {
                attributes.push(above);
                in_tail = false;
            } else if above.is_empty() || above.starts_with("//") {
                continue;
            } else if in_tail || above.ends_with(']') {
                in_tail = true;
            } else {
                break;
            }
        }
        let kinds: Vec<Attribute> = attributes.into_iter().map(attribute).collect();
        if kinds.contains(&Attribute::Test) && !kinds.contains(&Attribute::NotTest) {
            return true;
        }
    }
    false
}

/// Строка без видимости и qualifiers перед `fn`: `pub`, `pub(crate)`, `async`,
/// `const`, `unsafe`.
pub(crate) fn strip_qualifiers(line: &str) -> &str {
    let mut rest = line;
    if let Some((_, tail)) = rest
        .strip_prefix("pub(")
        .and_then(|tail| tail.split_once(')'))
    {
        rest = tail.trim_start();
    }
    for word in ["pub ", "const ", "async ", "unsafe "] {
        rest = rest.strip_prefix(word).map_or(rest, str::trim_start);
    }
    rest
}

fn hash_stdin(root: &Path, text: &str) -> Option<String> {
    run_with_input(root, &["hash-object", "--stdin"], text).map(|out| out.trim().to_owned())
}

/// Вывод git с данным стандартным вводом; `None` — git отказал.
fn run_with_input(root: &Path, args: &[&str], input: &str) -> Option<String> {
    let mut child = git::command(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    child.stdin.take()?.write_all(input.as_bytes()).ok()?;
    let output = child.wait_with_output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_test(text: &str) -> bool {
        fn_is_a_test(text, "probe")
    }

    fn proofs(case: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dacc-proof-{case}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("каталог доказательств");
        dir
    }

    #[test]
    fn a_records_proof_is_taken_by_the_records_tier_only() {
        let dir = proofs("records");
        record_records(&dir, "h", "GATE OK (records tier: 1 of 1)", None).unwrap();
        assert_eq!(
            accepted(&dir, "h", true).as_deref(),
            Some("GATE OK (records tier: 1 of 1)")
        );
        assert_eq!(accepted(&dir, "h", false), None);
        // Нет доказательства — нет и принятия ни в одном ярусе.
        assert_eq!(accepted(&dir, "absent", true), None);
        assert_eq!(accepted(&dir, "absent", false), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_records_proof_leaves_the_ordinary_file_alone() {
        // Старая версия читает только `<хэш>` в каталоге доказательств: файла
        // там яруса записей нет, и существующий обычный не тронут.
        let dir = proofs("alone");
        record_records(&dir, "h", "GATE OK (records tier: 1 of 1)", None).unwrap();
        assert!(!path(&dir, "h").exists());
        assert!(records_path(&dir, "h").is_file());
        record(&dir, "g", "GATE OK (16 of 16; attacks 0)", None).unwrap();
        let before = fs::read_to_string(path(&dir, "g")).unwrap();
        record_records(&dir, "g", "GATE OK (records tier: 1 of 1)", None).unwrap();
        assert_eq!(fs::read_to_string(path(&dir, "g")).unwrap(), before);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_ordinary_proof_is_taken_by_every_tier() {
        let dir = proofs("ordinary");
        record(
            &dir,
            "h",
            "GATE OK (16 of 16; attacks 0)",
            Some("{\"ok\":true}"),
        )
        .unwrap();
        for records_tier in [true, false] {
            assert_eq!(
                accepted(&dir, "h", records_tier).as_deref(),
                Some("GATE OK (16 of 16; attacks 0)")
            );
        }
        // Прежнее доказательство из двух строк — тоже обычное.
        fs::write(path(&dir, "old"), "2026-10-10T10:00:00Z\nGATE OK (проба)\n").unwrap();
        assert!(accepted(&dir, "old", false).is_some());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_ordinary_proof_wins_when_both_exist() {
        let dir = proofs("both");
        record_records(&dir, "h", "GATE OK (records tier: 1 of 1)", None).unwrap();
        record(&dir, "h", "GATE OK (16 of 16; attacks 0)", None).unwrap();
        for records_tier in [true, false] {
            assert_eq!(
                accepted(&dir, "h", records_tier).as_deref(),
                Some("GATE OK (16 of 16; attacks 0)")
            );
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn real_test_attributes_are_recognised() {
        for text in [
            "#[test]\nfn probe() {}",
            "#[tokio::test(flavor = \"multi_thread\")]\nasync fn probe() {}",
            "#[rstest]\n#[case(1)]\npub(crate) fn probe(x: u8) {}",
            "#[test]\n/// doc\n\n#[should_panic(\n    expected = \"boom\"\n)]\nfn probe<T>() {}",
            "#[test] fn probe() {}",
        ] {
            assert!(is_test(text), "{text}");
        }
    }

    #[test]
    fn cfg_and_plain_functions_are_not_tests() {
        for text in [
            "#[cfg(test)]\nfn probe() {}",
            "#[test]\n#[cfg(not(test))]\nfn probe() {}",
            "#[allow(dead_code)]\nfn probe() {}",
            "#[test]\nfn other() {}\n\nfn probe() {}",
            "#[test]\nfn probe_helper() {}",
        ] {
            assert!(!is_test(text), "{text}");
        }
    }

    #[test]
    fn test_files_are_told_by_path() {
        for path in [
            "tests/a.rs",
            "crates/x/tests/common/mod.rs",
            "src/tests.rs",
            "src/a_tests.rs",
        ] {
            assert!(is_test_file(path), "{path}");
        }
        for path in [
            "src/lib.rs",
            "src/attests.rs",
            "tests/data.json",
            "src/tests/",
        ] {
            assert!(!is_test_file(path), "{path}");
        }
    }

    #[test]
    fn only_the_named_test_decides_the_outcome() {
        let sibling_failed = "test probe_helper ... FAILED\ntest m::probe ... ok\n";
        assert_eq!(classify("probe", false, sibling_failed), Outcome::Green);
        let failed = "test m::probe ... FAILED\n";
        assert_eq!(classify("probe", false, failed), Outcome::Red);
        let broken = "error: could not compile\n";
        assert_eq!(classify("probe", false, broken), Outcome::Red);
        let empty = "running 0 tests\n";
        assert_eq!(classify("probe", true, empty), Outcome::Vacuous);
        let ignored = "test probe ... ignored\n";
        assert_eq!(classify("probe", true, ignored), Outcome::Vacuous);
    }
}
