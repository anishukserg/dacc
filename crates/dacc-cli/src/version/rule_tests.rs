//! Версии ввода правил (`LOOSENING_SINCE` и соседи): каждая не меняется никогда, и
//! каждое правило судит по своей константе, а не по общей, которую поднимал бы выпуск.

use super::*;
use std::collections::BTreeMap;

/// Версия выпуска: `(major, minor, patch)`.
type Release = (u64, u64, u64);

/// Правила, судящие коммит по закреплению дерева: имя константы, её значение и
/// выпуск, в котором правило введено. Строку дописывает тот, кто вводит правило, а у
/// введённого её не правят: поднятая версия ввода снимает правило с деревьев, которые оно
/// уже судило.
const RULES: [(&str, Release, Release); 4] = [
    ("LOOSENING_SINCE", LOOSENING_SINCE, (1, 0, 0)),
    (
        "LOOSENING_1_2_KNOBS_SINCE",
        LOOSENING_1_2_KNOBS_SINCE,
        (1, 2, 0),
    ),
    ("INQUIRY_NO_CODE_SINCE", INQUIRY_NO_CODE_SINCE, (1, 0, 0)),
    ("JOURNAL_RANGE_SINCE", JOURNAL_RANGE_SINCE, (1, 0, 0)),
];

/// Версия ввода правила — выпуск, в котором оно введено: выпуск её не поднимает.
#[test]
fn a_rule_keeps_the_version_it_was_introduced_in() {
    for (name, value, introduced) in RULES {
        assert_eq!(value, introduced, "{name}");
    }
}

/// Объявления в `version.rs` и строки таблицы — одни и те же константы: правило без строки
/// остаётся без доказательства, строка без константы — мёртвая.
#[test]
fn the_table_lists_every_declared_constant() {
    let mut declared: Vec<&str> = include_str!("../version.rs")
        .lines()
        .filter_map(|line| line.strip_prefix("pub(crate) const "))
        .filter_map(|rest| rest.split_once(": (u64, u64, u64)"))
        .map(|(name, _)| name)
        .collect();
    let mut listed: Vec<&str> = RULES.iter().map(|(name, _, _)| *name).collect();
    declared.sort_unstable();
    listed.sort_unstable();
    assert_eq!(declared, listed);
}

/// Третий аргумент вызова: `args` — текст после открывающей скобки; запятые и скобки внутри
/// аргументов не считаются границами.
fn third_argument(args: &str) -> &str {
    let (mut depth, mut start, mut commas) = (0_usize, 0, 0);
    for (at, ch) in args.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth > 0 => depth -= 1,
            ',' if depth == 0 => {
                commas += 1;
                if commas == 2 {
                    start = at + 1;
                }
            }
            ')' => return args[start..at].trim().trim_end_matches(','),
            _ => {}
        }
    }
    ""
}

/// Пары «файл, константа» всех вызовов `commit_pins_tool_below` в `dir`, кроме самой версии.
fn calls(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).expect("каталог исходников") {
        let path = entry.expect("запись каталога").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() && name != "version" {
            calls(&path, out);
        } else if Path::new(name).extension().is_some_and(|ext| ext == "rs") && name != "version.rs"
        {
            let text: String = fs::read_to_string(&path)
                .expect("исходник")
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n");
            for (at, _) in text.match_indices("commit_pins_tool_below(") {
                let rest = &text[at + "commit_pins_tool_below(".len()..];
                out.push((name.to_owned(), third_argument(rest).to_owned()));
            }
        }
    }
}

/// Каждое правило зовёт проверку закрепления со своей константой: не с буквой, не с версией
/// инструмента и не с константой, общей для двух файлов.
#[test]
fn every_rule_calls_the_pin_check_with_its_own_constant() {
    let mut found = Vec::new();
    calls(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    let mut files: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (file, argument) in &found {
        let name = argument
            .strip_prefix("crate::version::")
            .unwrap_or_else(|| {
                panic!("{file}: версия правила не константа version.rs: {argument}")
            });
        files.entry(name).or_default().push(file);
    }
    let mut listed: Vec<&str> = RULES.iter().map(|(name, _, _)| *name).collect();
    listed.sort_unstable();
    assert_eq!(
        files.keys().copied().collect::<Vec<_>>(),
        listed,
        "{found:?}"
    );
    for (name, in_files) in &files {
        assert_eq!(
            in_files.len(),
            1,
            "{name} в нескольких файлах: {in_files:?}"
        );
    }
}

/// Разбор вызова держится на скобках: вложенный вызов и запятая в нём не сдвигают границу.
#[test]
fn the_third_argument_is_read_through_nested_calls() {
    assert_eq!(
        third_argument("dir, tree, crate::version::X)"),
        "crate::version::X"
    );
    assert_eq!(third_argument("&self.root,\n commit,\n X,\n) {"), "X");
    assert_eq!(third_argument("a, b, f(c, d).g(e))"), "f(c, d).g(e)");
    assert_eq!(third_argument("a, f(b, c))"), "a, f(b, c)");
}
