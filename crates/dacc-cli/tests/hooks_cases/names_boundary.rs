//! Страж имён с исключением границы решения 81 (работы w-names-guard и
//! w-names-identifier-exception): шаг калитки и pre-push освобождают от поиска
//! только идентификаторы путей перечня doc/names-boundary.txt проверяемого дерева
//! или коммита; файл перечня с именем вне идентификатора отвергается. Имя в
//! сценариях синтетическое.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 7 мест на 2026-12-15")]

use crate::common;
use crate::push_support;

use common::{Run, TempRepo};
use std::fs;

const ZERO: &str = "0000000000000000000000000000000000000000";
const LEAK: &str = "след ZZVneshniy внутри\n";
/// Имя только в идентификаторе пути перечня: файл границы цитирует другой файл.
const CITES: &str = "см. w-zzvneshniy-doc и w_zzvneshniy_doc внутри\n";

/// Перечень границы: комментарий, пустая строка, два пути и путь, у которого
/// в самом названии стоит имя (как у файлов журнала границы).
const BOUNDARY: &str = "# граница решения 81\n\ndoc/journal.toml\ndoc/work/w-zzvneshniy-doc.rs\n";

fn with_external_names(repo: &TempRepo) {
    fs::write(repo.path(".git/info/dacc-external-names"), "zzvneshniy\n").expect("список записан");
}

fn gate_hits(run: &Run) -> Vec<&str> {
    run.stdout
        .lines()
        .filter_map(|line| line.strip_prefix("  external name in file: "))
        .collect()
}

#[test]
fn gate_passes_a_tree_with_the_name_only_in_boundary_files() {
    let repo = TempRepo::new("names-gate-boundary");
    with_external_names(&repo);
    repo.write("doc/names-boundary.txt", BOUNDARY);
    repo.write("doc/journal.toml", CITES);
    repo.write("doc/work/w-zzvneshniy-doc.rs", CITES);
    let run = repo.tool(&["gate"]);
    assert!(gate_hits(&run).is_empty(), "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: no Cargo.toml"),
        "{}",
        run.output()
    );
}

/// Перечень границы с файлом `doc/journal.toml`, который цитирует
/// идентификатор, и файл `leaking` с именем: калитка отказывает ровно по нему.
fn gate_refuses_the_name_in(slug: &str, leaking: &str) {
    let repo = TempRepo::new(slug);
    with_external_names(&repo);
    repo.write("doc/names-boundary.txt", BOUNDARY);
    repo.write("doc/journal.toml", CITES);
    repo.write(leaking, LEAK);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(gate_hits(&run), [leaking], "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: external names"),
        "{}",
        run.output()
    );
}

#[test]
fn gate_refuses_a_boundary_file_with_the_name_outside_its_identifier() {
    // Файл перечня не освобождён целиком: освобождены только идентификаторы.
    gate_refuses_the_name_in(
        "names-gate-outside-identifier",
        "doc/work/w-zzvneshniy-doc.rs",
    );
}

#[test]
fn the_boundary_file_itself_is_skipped_by_its_constant() {
    // В перечне имя стоит в пути, а сам перечень себя не называет.
    let repo = TempRepo::new("names-gate-self");
    with_external_names(&repo);
    repo.write("doc/names-boundary.txt", "doc/work/w-zzvneshniy-doc.rs\n");
    let run = repo.tool(&["gate"]);
    assert!(gate_hits(&run).is_empty(), "{}", run.output());
}

#[test]
fn gate_refuses_a_new_file_next_to_the_boundary() {
    gate_refuses_the_name_in("names-gate-new-file", "doc/adr/adr-2030-001.rs");
}

#[test]
fn a_directory_of_a_listed_file_is_not_excepted() {
    // Исключение — путь файла, а не маска каталога и не префикс.
    let repo = TempRepo::new("names-gate-no-mask");
    with_external_names(&repo);
    repo.write("doc/names-boundary.txt", "doc/journal\ndoc/journal.toml\n");
    repo.write("doc/journal/event.toml", LEAK);
    repo.write("doc/journal.toml.bak", LEAK);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        gate_hits(&run),
        ["doc/journal/event.toml", "doc/journal.toml.bak"],
        "{}",
        run.output()
    );
}

#[test]
fn without_a_boundary_file_nothing_is_excepted() {
    let repo = TempRepo::new("names-gate-no-boundary");
    with_external_names(&repo);
    repo.write("doc/journal.toml", LEAK);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(gate_hits(&run), ["doc/journal.toml"], "{}", run.output());
}

#[test]
fn gate_reads_the_boundary_of_the_checked_tree_not_of_the_working_one() {
    let repo = TempRepo::new("names-gate-tree");
    with_external_names(&repo);
    // Перечень рабочего дерева называет файл, перечня проверяемого дерева нет.
    repo.write("doc/names-boundary.txt", "w-zzvneshniy-doc.txt\n");
    repo.write("tree/w-zzvneshniy-doc.txt", CITES);
    let root = repo.root.to_str().expect("путь в UTF-8").to_owned();
    let tree = repo.path("tree");
    let tree = tree.to_str().expect("путь в UTF-8");
    let run = repo.tool(&["gate", "--repo", &root, tree]);
    assert_eq!(
        gate_hits(&run),
        ["w-zzvneshniy-doc.txt"],
        "{}",
        run.output()
    );

    // Тот же файл, названный перечнем проверяемого дерева, пропускается.
    repo.write("tree/doc/names-boundary.txt", "w-zzvneshniy-doc.txt\n");
    let run = repo.tool(&["gate", "--repo", &root, tree]);
    assert!(gate_hits(&run).is_empty(), "{}", run.output());
}

/// Проверка до push вершины `local` при удалённой вершине `remote`.
fn push(repo: &TempRepo, local: &str, remote: &str) -> Run {
    push_support::check(repo, local, remote)
}

fn commit(repo: &TempRepo, message: &str) -> String {
    push_support::commit(repo, message)
}

fn files_in(run: &Run) -> Vec<&str> {
    run.stderr
        .lines()
        .filter_map(|line| line.strip_prefix("  file: "))
        .collect()
}

#[test]
fn push_accepts_a_branch_with_the_name_only_in_boundary_files() {
    let repo = TempRepo::new("names-push-boundary");
    with_external_names(&repo);
    repo.write("doc/names-boundary.txt", BOUNDARY);
    repo.write("doc/journal.toml", CITES);
    repo.write("doc/work/w-zzvneshniy-doc.rs", CITES);
    let tip = commit(&repo, "граница");
    let run = push(&repo, &tip, ZERO);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!run.stderr.contains("external name"), "{}", run.output());
}

/// То же для pre-push: ветка с перечнем, цитатой и файлом `leaking` с именем.
fn push_refuses_the_name_in(slug: &str, leaking: &str, message: &str) {
    let repo = TempRepo::new(slug);
    with_external_names(&repo);
    repo.write("doc/names-boundary.txt", BOUNDARY);
    repo.write("doc/journal.toml", CITES);
    repo.write(leaking, LEAK);
    let tip = commit(&repo, message);
    let run = push(&repo, &tip, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(files_in(&run), [leaking], "{}", run.output());
    assert!(
        run.stdout.contains("PUSH-CHECK REFUSED"),
        "{}",
        run.output()
    );
}

#[test]
fn push_refuses_a_boundary_file_with_the_name_outside_its_identifier() {
    push_refuses_the_name_in(
        "names-push-outside-identifier",
        "doc/work/w-zzvneshniy-doc.rs",
        "имя вне идентификатора",
    );
}

#[test]
fn push_cache_does_not_carry_a_verdict_between_commits_with_different_listings() {
    // Один блоб `doc/journal.toml` в двух коммитах, перечни называют разные
    // идентификаторы: в одном коммите имя в идентификаторе, в другом — вне его.
    // Вердикт одного коммита не подменяет другой, в каком бы порядке их судили.
    let covers = "doc/journal.toml\ndoc/work/w-zzvneshniy-doc.rs\n";
    let misses = "doc/journal.toml\ndoc/work/w-zzvneshniy-other.rs\n";
    for (first, second, bad) in [(covers, misses, 1), (misses, covers, 0)] {
        let repo = TempRepo::new("names-push-cache-listings");
        with_external_names(&repo);
        repo.write("doc/journal.toml", CITES);
        repo.write("doc/names-boundary.txt", first);
        let one = commit(&repo, "первый перечень");
        repo.write("doc/names-boundary.txt", second);
        let two = commit(&repo, "второй перечень");
        let run = push(&repo, &two, ZERO);
        assert_eq!(run.code, 1, "{}", run.output());
        assert_eq!(files_in(&run), ["doc/journal.toml"], "{}", run.output());
        let short = repo.git(&["rev-parse", "--short", [&one, &two][bad]]);
        assert!(run.stderr.contains(short.trim()), "{}", run.output());
    }
}

#[test]
fn push_refuses_a_name_outside_the_boundary_files() {
    push_refuses_the_name_in("names-push-leak", "doc/adr/adr-2030-001.rs", "подложено");
}

#[test]
fn push_reads_the_boundary_of_each_checked_commit() {
    let repo = TempRepo::new("names-push-per-commit");
    with_external_names(&repo);
    repo.write("doc/names-boundary.txt", BOUNDARY);
    repo.write("doc/journal.toml", CITES);
    let first = commit(&repo, "граница");
    // Следующий коммит убирает путь из перечня: файл остался с именем.
    repo.write("doc/names-boundary.txt", "# пусто\n");
    let second = commit(&repo, "перечень сужен");
    let run = push(&repo, &second, &first);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(files_in(&run), ["doc/journal.toml"], "{}", run.output());
    // Перечень, которого коммит не содержит, коммит не освобождает.
    let run = push(&repo, &first, ZERO);
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn the_working_tree_boundary_does_not_excuse_a_commit() {
    let repo = TempRepo::new("names-push-working-boundary");
    with_external_names(&repo);
    repo.write("doc/journal.toml", CITES);
    let tip = commit(&repo, "без перечня");
    repo.write("doc/names-boundary.txt", BOUNDARY);
    let run = push(&repo, &tip, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(files_in(&run), ["doc/journal.toml"], "{}", run.output());
}

#[test]
fn diff_attribute_in_info_attributes_does_not_hide_a_name() {
    let repo = TempRepo::new("names-push-info-attributes");
    with_external_names(&repo);
    fs::write(repo.path(".git/info/attributes"), "* -diff\n").expect("атрибуты записаны");
    repo.write("leak.txt", LEAK);
    let tip = commit(&repo, "атрибут в info");
    let run = push(&repo, &tip, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(files_in(&run), ["leak.txt"], "{}", run.output());
}

#[test]
fn diff_attribute_in_gitattributes_of_the_commit_does_not_hide_a_name() {
    let repo = TempRepo::new("names-push-gitattributes");
    with_external_names(&repo);
    repo.write(".gitattributes", "* -diff\n");
    repo.write("leak.txt", LEAK);
    let tip = commit(&repo, "атрибут в коммите");
    let run = push(&repo, &tip, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(files_in(&run), ["leak.txt"], "{}", run.output());
}

#[test]
fn binary_file_with_a_name_is_still_skipped() {
    // Двоичный файл — нулевой байт в начале, как у шага калитки, а не атрибут.
    let repo = TempRepo::new("names-push-binary");
    with_external_names(&repo);
    repo.write(".gitattributes", "* -diff\n");
    repo.write("blob.bin", "\0 ZZVneshniy\n");
    let tip = commit(&repo, "двоичный файл");
    let run = push(&repo, &tip, ZERO);
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn new_branch_is_judged_by_commits_missing_on_the_remote() {
    let repo = TempRepo::new("names-push-new-branch");
    with_external_names(&repo);
    repo.write("old.txt", LEAK);
    let old = commit(&repo, "старая история уже на удалённом");
    repo.git(&["update-ref", "refs/remotes/origin/master", &old]);
    // Дерево каждого судимого коммита — целиком: новый коммит убирает след.
    fs::remove_file(repo.path("old.txt")).expect("файл убран");
    repo.write("new.txt", "чисто\n");
    let clean = commit(&repo, "новое");
    // Удалённый sha нулевой: судится только то, чего нет на удалённом.
    let run = push(&repo, &clean, ZERO);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!run.stderr.contains("external name"), "{}", run.output());
    // Удалённый sha неизвестен локально: то же.
    let unknown = "1111111111111111111111111111111111111111";
    let run = push(&repo, &clean, unknown);
    assert_eq!(run.code, 0, "{}", run.output());

    // Новый коммит с именем отказан, и назван он один: старый не перечислен.
    repo.write("new.txt", LEAK);
    repo.write("other.txt", "ещё\n");
    let leak = commit(&repo, "подложено");
    let run = push(&repo, &leak, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(files_in(&run), ["new.txt"], "{}", run.output());
    let short = repo.git(&["rev-parse", "--short", &old]);
    assert!(!run.stderr.contains(short.trim()), "{}", run.output());
}

#[test]
fn push_under_the_c_locale_refuses_an_uppercase_cyrillic_name() {
    // `git grep -i` сворачивает регистр не-ASCII по локали процесса: под
    // `LC_ALL=C` заглавная форма проходила. Сравнение в Rust от локали не
    // зависит. Имя синтетическое.
    let repo = TempRepo::new("names-push-c-locale");
    fs::write(repo.path(".git/info/dacc-external-names"), "яяявнешний\n").expect("список записан");
    repo.write("leak.txt", "след ЯЯЯВНЕШНИЙ внутри\n");
    let tip = commit(&repo, "заглавная форма");
    push_support::remote_at(&repo, ZERO);
    let args = ["push-check", "origin", "--tip", tip.as_str()];
    let run = repo.tool_env(&args, &[("LC_ALL", "C")]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(files_in(&run), ["leak.txt"], "{}", run.output());
}

#[test]
fn push_reads_blobs_larger_than_the_pipe_and_shared_between_commits() {
    // Ответ cat-file больше буфера pipe (8 КБ у пользователя): запрос — ответ
    // по одному блобу не должен вставать. Блоб общий для двух коммитов.
    let repo = TempRepo::new("names-push-big-blob");
    with_external_names(&repo);
    let filler = "строка без имён\n".repeat(20_000);
    repo.write("big.txt", &filler);
    repo.write("other.txt", &format!("{filler}{LEAK}"));
    let first = commit(&repo, "большие файлы");
    repo.write("third.txt", "ещё\n");
    let second = commit(&repo, "ещё файл");
    let run = push(&repo, &second, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    // Один и тот же блоб назван в каждом из двух коммитов.
    assert_eq!(
        files_in(&run),
        ["other.txt", "other.txt"],
        "{}",
        run.output()
    );
    let run = push(&repo, &first, ZERO);
    assert_eq!(files_in(&run), ["other.txt"], "{}", run.output());
}

#[test]
fn a_unix_file_with_a_backslash_is_not_the_listed_path() {
    // В Unix `\` — символ имени файла, а не разделитель: `doc\journal.toml` не
    // путь `doc/journal.toml` перечня.
    let repo = TempRepo::new("names-backslash");
    with_external_names(&repo);
    repo.write("doc/names-boundary.txt", BOUNDARY);
    repo.write("doc\\journal.toml", CITES);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(gate_hits(&run), ["doc\\journal.toml"], "{}", run.output());
    let tip = commit(&repo, "обратная косая");
    let run = push(&repo, &tip, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(files_in(&run), ["doc\\journal.toml"], "{}", run.output());
}

#[test]
fn a_name_in_a_comment_of_the_listing_is_judged_in_both_places() {
    // Перечень судится по строкам `#`; строки путей, где имя стоит в названии,
    // не судятся.
    let repo = TempRepo::new("names-listing-comment");
    with_external_names(&repo);
    repo.write(
        "doc/names-boundary.txt",
        "# граница ZZVneshniy\ndoc/work/w-zzvneshniy-doc.rs\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        gate_hits(&run),
        ["doc/names-boundary.txt"],
        "{}",
        run.output()
    );
    let tip = commit(&repo, "имя в комментарии перечня");
    let run = push(&repo, &tip, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        files_in(&run),
        ["doc/names-boundary.txt"],
        "{}",
        run.output()
    );
}
