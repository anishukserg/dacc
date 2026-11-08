use super::super::grants::introduced;
use super::automatic::{empty_named_driver, merge_tree};
use super::*;
use std::path::PathBuf;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .expect("git");
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dacc-reference-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("каталог");
    git(&dir, &["init", "-q"]);
    for (key, value) in [("user.name", "t"), ("user.email", "t@t")] {
        git(&dir, &["config", key, value]);
    }
    dir
}

fn commit(dir: &Path, files: &[(&str, &str)], message: &str) {
    for (name, text) in files {
        std::fs::write(dir.join(name), text).expect("файл");
    }
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", message]);
}

/// Корень с файлами `f` (три строки) и `g`, ветвь `side` и основная.
fn forked(name: &str) -> (PathBuf, String) {
    let dir = scratch(name);
    commit(&dir, &[("f", "a\nb\nc\n"), ("g", "x\n")], "корень");
    let main = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(&dir, &["checkout", "-q", "-b", "side"]);
    (dir, main)
}

fn parents(dir: &Path) -> Vec<String> {
    git::parents(dir, "HEAD")
}

/// Опорное состояние слияния в `HEAD`, которое трогает файл `f`.
fn reference_at(dir: &Path) -> Reference {
    reference_of(dir, &parents(dir), &BTreeSet::from(["f".to_owned()]))
}

#[test]
fn an_object_name_is_forty_or_sixty_four_hex_digits() {
    assert!(is_oid(&"a".repeat(40)));
    assert!(is_oid(&"0".repeat(64)));
    assert!(!is_oid(&"a".repeat(39)));
    assert!(!is_oid(&"g".repeat(40)));
    assert!(!is_oid(""));
}

#[test]
fn the_scope_names_the_paths_of_its_knobs() {
    let config = Config::default();
    let doc = format!("{}/admission/a-x.rs", config.doc);
    assert!(Scope::Settings.admits("dacc.toml"));
    assert!(!Scope::Settings.admits(&doc));
    assert!(Scope::Grants(&config).admits(&doc));
    assert!(!Scope::Grants(&config).admits("dacc.rules"));
    for path in [
        "dacc.toml",
        "dacc.rules",
        "crates/a/dacc.allow",
        "CHANGELOG.md",
        &doc,
    ] {
        assert!(Scope::All(&config).admits(path), "{path}");
    }
    for path in [
        "src/lib.rs",
        "doc/journal.toml",
        "doc/work/w-x.rs",
        "doc/review/v-x.rs",
    ] {
        assert!(!Scope::All(&config).admits(path), "{path}");
    }
    assert!(Scope::All(&config).admits("doc/workspace.tsv"));
}

/// Чистое слияние: опорное дерево — автоматический результат, слияние от него не отличается.
#[test]
fn a_clean_merge_has_no_difference_from_its_reference() {
    let (dir, main) = forked("clean");
    commit(&dir, &[("f", "A\nb\nc\n")], "сторона");
    git(&dir, &["checkout", "-q", &main]);
    commit(&dir, &[("g", "y\n")], "основная");
    git(&dir, &["merge", "-q", "--no-ff", "-m", "слияние", "side"]);
    let reference = reference_at(&dir);
    assert!(reference.note().is_none());
    assert_eq!(reference.parts.len(), 1);
    assert!(reference
        .compared(&dir, "HEAD")
        .expect("разность")
        .is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Конфликт: файл в конфликте судится против каждого родителя, прочие — против опорного дерева.
#[test]
fn a_conflicting_file_is_compared_with_every_parent() {
    let (dir, main) = forked("conflict");
    commit(&dir, &[("f", "a\nS\nc\n")], "сторона");
    git(&dir, &["checkout", "-q", &main]);
    commit(&dir, &[("f", "a\nM\nc\n")], "основная");
    let status = Command::new("git")
        .current_dir(&dir)
        .args(["merge", "-q", "--no-ff", "--no-commit", "side"])
        .output()
        .expect("git");
    assert!(!status.status.success(), "контроль: конфликт");
    commit(&dir, &[("f", "a\nS\nM\nc\n"), ("h", "новый\n")], "слияние");
    let reference = reference_at(&dir);
    let kinds: Vec<_> = reference.parts.iter().map(|part| &part.paths).collect();
    assert!(matches!(kinds[0], Paths::Except(set) if set.contains("f")));
    assert!(kinds[1..]
        .iter()
        .all(|paths| matches!(paths, Paths::Only(set) if set.len() == 1)));
    assert_eq!(kinds.len(), 3);
    let compared = reference.compared(&dir, "HEAD").expect("разность");
    let names = |part: &Compared| part.changed.clone();
    // Против опорного дерева — только `h` (файл `f` в конфликте), против родителей — только `f`.
    assert_eq!(names(&compared[0]), ["h"]);
    assert!(compared[1..].iter().all(|part| names(part) == ["f"]));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Октопус: опорное дерево — слияние родителей по очереди.
#[test]
fn an_octopus_reference_folds_the_parents() {
    let (dir, main) = forked("octopus");
    let root = git(&dir, &["rev-parse", "HEAD"]);
    commit(&dir, &[("f", "A\nb\nc\n")], "первая");
    git(&dir, &["checkout", "-q", "-b", "second", &root]);
    commit(&dir, &[("f", "a\nb\nC\n")], "вторая");
    git(&dir, &["checkout", "-q", &main]);
    commit(&dir, &[("g", "y\n")], "основная");
    git(&dir, &["merge", "-q", "--no-edit", "side", "second"]);
    assert_eq!(parents(&dir).len(), 3);
    let reference = reference_at(&dir);
    assert!(reference.note().is_none());
    assert!(reference
        .compared(&dir, "HEAD")
        .expect("разность")
        .is_empty());
    assert_eq!(git(&dir, &["show", "HEAD:f"]), "A\nb\nC");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Родители без общей основы: `git merge-tree` слияния не даёт, судится каждый родитель.
#[test]
fn parents_without_a_base_are_compared_one_by_one() {
    let (dir, main) = forked("unrelated");
    git(&dir, &["checkout", "-q", "--orphan", "other"]);
    git(&dir, &["rm", "-rfq", "."]);
    commit(&dir, &[("z", "z\n")], "чужая история");
    git(&dir, &["checkout", "-q", &main]);
    git(
        &dir,
        &[
            "merge",
            "-q",
            "--allow-unrelated-histories",
            "-m",
            "слияние",
            "other",
        ],
    );
    let reference = reference_at(&dir);
    assert!(reference
        .note()
        .is_some_and(|note| note.contains("merge-tree")));
    assert_eq!(reference.parts.len(), 2);
    assert!(merge_tree(&dir, "HEAD^", "nonexistent").is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Граница одобренных выдач в слиянии: чистое слияние её не двигает; слияние, разрешившее
/// конфликт новым значением, шире каждой стороны, а разрешившее значением основной — шире стороны.
#[test]
fn a_boundary_in_a_conflicting_merge_is_judged_against_each_parent() {
    let (dir, main) = forked("boundary");
    let toml = |value: &str| format!("admission_approved_through = \"{value}\"\n");
    commit(&dir, &[("dacc.toml", &toml("aaaa111"))], "сторона");
    git(&dir, &["checkout", "-q", &main]);
    commit(&dir, &[("dacc.toml", &toml("bbbb222"))], "основная");
    let (conflict, resolved) = (["merge", "-q", "--no-ff", "--no-commit", "side"], |value| {
        commit(&dir, &[("dacc.toml", &toml(value))], "слияние");
        introduced(
            &dir,
            "HEAD",
            &Config::read_tree(&dir, "HEAD").expect("настройка"),
        )
        .expect("ручки")
    });
    let tip = git(&dir, &["rev-parse", "HEAD"]);
    let attempt = Command::new("git")
        .current_dir(&dir)
        .args(conflict)
        .output()
        .expect("git");
    assert!(!attempt.status.success(), "контроль: конфликт");
    let new_value = resolved("cccc333");
    assert_eq!(new_value.len(), 2, "{new_value:?}");
    assert!(new_value
        .iter()
        .all(|knob| knob.text().ends_with("→ cccc333)")));

    // Значение основной ветви: против основной нет ничего, против стороны — перенос.
    git(&dir, &["reset", "-q", "--hard", &tip]);
    let attempt = Command::new("git")
        .current_dir(&dir)
        .args(conflict)
        .output()
        .expect("git");
    assert!(!attempt.status.success(), "контроль: конфликт");
    let taken = resolved("bbbb222");
    assert_eq!(taken.len(), 1, "{taken:?}");
    assert!(taken[0].text().contains("aaaa111 → bbbb222"), "{taken:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Настройка слияния машины результат не меняет: переименование с правкой на другой стороне —
/// чистое слияние, хотя `merge.renames = false` сделал бы его конфликтом. Атрибуты и драйверы слияния
/// его тоже не меняют (находка 1 ревью v-merge-loosening): файл, который стороны правили в одном
/// месте, остаётся в конфликте, что бы ни объявили атрибут `merge` в выгрузке, в коммите,
/// `core.attributesFile`, `merge.default` и драйвер из настройки (`ours`, `text`). Атрибут из
/// `.git/info/attributes` отключить нечем: его называет `git check-attr` ([`attributed`]), и
/// опорное состояние такого файла судится против каждого родителя, как файла в конфликте.
#[test]
fn the_merge_settings_of_the_machine_do_not_change_the_reference() {
    let (dir, main) = forked("settings");
    git(&dir, &["mv", "f", "moved"]);
    git(&dir, &["commit", "-q", "-m", "переименование"]);
    git(&dir, &["checkout", "-q", &main]);
    commit(&dir, &[("f", "a\nb\nc\nd\n")], "правка");
    let control = Command::new("git")
        .current_dir(&dir)
        .args([
            "-c",
            "merge.renames=false",
            "merge-tree",
            "--write-tree",
            "HEAD",
            "side",
        ])
        .output()
        .expect("git");
    assert_eq!(
        control.status.code(),
        Some(1),
        "контроль: без переименований конфликт"
    );
    git(&dir, &["config", "merge.renames", "false"]);
    let merged = merge_tree(&dir, "HEAD", "side").expect("слияние");
    assert!(merged.conflicts.is_empty(), "{:?}", merged.conflicts);
    let _ = std::fs::remove_dir_all(&dir);
    attributes_leave_the_reference_alone();
}

/// Тело теста настройки: файл `f` в конфликте при любом атрибуте и драйвере, `check-attr` называет
/// путь с атрибутом в `.git/info/attributes`.
fn attributes_leave_the_reference_alone() {
    let (dir, main) = forked("attributes");
    commit(&dir, &[("f", "a\nS\nc\n")], "сторона");
    git(&dir, &["checkout", "-q", &main]);
    commit(&dir, &[("f", "a\nM\nc\n")], "основная");
    let conflicted = |label: &str| {
        let merged = merge_tree(&dir, "HEAD", "side").expect(label);
        let names: Vec<_> = merged.conflicts.iter().map(String::as_str).collect();
        assert_eq!(names, ["f"], "{label}: файл слит не git, а настройкой");
    };
    conflicted("без атрибута");
    let paths = BTreeSet::from(["f".to_owned()]);
    assert_eq!(attributed(&dir, &paths), Some(BTreeSet::new()), "контроль");

    let attributes = dir.join(".gitattributes");
    for (label, line) in [
        ("union в выгрузке", "f merge=union\n"),
        ("ours в выгрузке", "f merge=ours\n"),
    ] {
        git(&dir, &["config", "merge.ours.driver", "true"]);
        std::fs::write(&attributes, line).expect("атрибут");
        conflicted(label);
        git(&dir, &["add", ".gitattributes"]);
        git(&dir, &["commit", "-q", "-m", "атрибут"]);
        conflicted(&format!("{label}, в коммите"));
        git(&dir, &["rm", "-q", ".gitattributes"]);
        git(&dir, &["commit", "-q", "-m", "атрибут убран"]);
        git(&dir, &["config", "--unset", "merge.ours.driver"]);
    }

    let global = dir.join("global-attributes");
    std::fs::write(&global, "f merge=union\n").expect("атрибуты настройки");
    let global = global.to_str().expect("UTF-8");
    git(&dir, &["config", "core.attributesFile", global]);
    conflicted("core.attributesFile");
    assert_eq!(attributed(&dir, &paths), Some(BTreeSet::new()), "закреплён");
    git(&dir, &["config", "--unset", "core.attributesFile"]);

    git(&dir, &["config", "merge.default", "union"]);
    conflicted("merge.default=union");
    git(&dir, &["config", "merge.default", "text"]);
    git(&dir, &["config", "merge.text.driver", "true"]);
    conflicted("merge.text.driver при merge.default=text");
    git(&dir, &["config", "--unset", "merge.default"]);
    conflicted("merge.text.driver без merge.default");
    git(&dir, &["config", "--unset", "merge.text.driver"]);

    // `.git/info/attributes`: слияние читает его всегда, и опорное состояние пути не годится.
    std::fs::write(
        dir.join(".git/info/attributes"),
        "f merge=union\ng merge=ours\n",
    )
    .expect("info/attributes");
    let both = BTreeSet::from(["f".to_owned(), "g".to_owned(), "h".to_owned()]);
    let named = attributed(&dir, &both).expect("check-attr");
    assert_eq!(named, BTreeSet::from(["f".to_owned(), "g".to_owned()]));
    let tips = vec![
        git(&dir, &["rev-parse", "HEAD"]),
        git(&dir, &["rev-parse", "side"]),
    ];
    let reference = reference_of(&dir, &tips, &paths);
    assert!(reference.note().is_none());
    let kinds: Vec<_> = reference.parts.iter().map(|part| &part.paths).collect();
    assert!(
        matches!(kinds[0], Paths::Except(set) if set.contains("f")),
        "{kinds:?}"
    );
    assert_eq!(kinds.len(), 3, "{kinds:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Драйвер с пустым именем находит `git config --get merge..driver`; другие драйверы настройки без
/// атрибута не выбираются и запасного пути не дают. Негодная настройка — не ответ.
#[test]
fn only_a_driver_with_an_empty_name_is_found_in_the_configuration() {
    let (dir, _) = forked("empty-driver");
    assert_eq!(empty_named_driver(&dir), Some(false), "контроль");
    for key in [
        "merge.text.driver",
        "merge.dacc-journal.driver",
        "merge.default",
    ] {
        git(&dir, &["config", key, "true"]);
    }
    assert_eq!(empty_named_driver(&dir), Some(false), "прочие драйверы");
    git(&dir, &["config", "merge..driver", "true"]);
    assert_eq!(empty_named_driver(&dir), Some(true), "[merge \"\"]");
    git(&dir, &["config", "--unset", "merge..driver"]);
    assert_eq!(empty_named_driver(&dir), Some(false), "снят");
    std::fs::write(dir.join(".git/config"), "[core\n").expect("настройка");
    assert_eq!(empty_named_driver(&dir), None, "негодная настройка");
    let _ = std::fs::remove_dir_all(&dir);
}
