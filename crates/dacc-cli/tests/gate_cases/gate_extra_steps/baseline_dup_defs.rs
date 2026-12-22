//! Адаптер `find-dup-defs` у шага с базой (работа w-gate-dup-defs): калитка читает один JSON-документ
//! `find-dup-defs --json`, берёт членов кластеров ERROR и сверяет их с файлом базы; код 1 инструмента
//! (есть ERROR) для этого адаптера — отчёт, а не отказ шага.

use super::baseline::{scripted, BASE};
use crate::common::extra_steps::gate;
use crate::common::{tools, TempRepo};

const ADAPTER: &str = "step_t_adapter = \"find-dup-defs\"\n";

/// Функция, которую сценарий кладёт в два файла.
const TWIN: &str = "pub fn total(items: &[u32]) -> u32 {\n    let mut sum = 0;\n    for item in items {\n        if *item > 3 {\n            sum += item * 2;\n        } else {\n            sum += item;\n        }\n    }\n    sum\n}\n";

const KNOWN_PAIR: &str =
    "FUNCTION|total|fx/a.rs\ttotal: also in fx/b.rs\nFUNCTION|total|fx/b.rs\ttotal: also in fx/a.rs\n";

/// Сценарий с настоящим инструментом: шаг запускает `find-dup-defs` по каталогу `fx` с двумя копиями
/// функции и выходит его кодом.
fn real(name: &str, base: &str) -> TempRepo {
    tools::require_tool("find-dup-defs");
    let body = "find-dup-defs --only rs --json --error-thickness 0.3 fx";
    let repo = scripted(name, body, Some(base), ADAPTER);
    repo.write("fx/a.rs", TWIN);
    repo.write("fx/b.rs", TWIN);
    repo
}

/// Сценарий с готовым выводом: шаг печатает `stdout`, пишет `stderr` и выходит с `code`; в файлах
/// `fx/a.rs` и `fx/b.rs` на каждой строке определена `fn total`.
fn printing(name: &str, output: (&str, &str, i32), base: &str) -> TempRepo {
    with_adapter(name, output, base, ADAPTER)
}

/// То же с ключами шага `keys` вместо адаптера `find-dup-defs`.
fn with_adapter(
    name: &str,
    (stdout, stderr, code): (&str, &str, i32),
    base: &str,
    keys: &str,
) -> TempRepo {
    let body = format!("cat <<'JSON'\n{stdout}JSON\necho '{stderr}' >&2\nexit {code}");
    let repo = scripted(name, &body, Some(base), keys);
    // Адаптер читает имя члена со строки определения: на каждой из тридцати строк файла оно есть.
    for file in ["fx/a.rs", "fx/b.rs"] {
        repo.write(file, &"fn total() {}\n".repeat(30));
    }
    repo
}

/// Отчёт с одним ERROR-кластером из `fx/a.rs` и `fx/b.rs`.
const PAIR: &str = r#"{"groups": [{"kind": "FUNCTION", "name": "total", "severity": "ERROR", "members": [{"file": "fx/a.rs", "line": 1}, {"file": "fx/b.rs", "line": 1}]}], "summary": {"total": 1}}
"#;

/// Отчёт из трёх кластеров: ERROR из `a.rs` (строки 30 и 10), WARNING и ERROR из `a.rs` (строка 20) и `b.rs`.
const NUMBERED: &str = r#"{"groups": [
{"kind": "FUNCTION", "name": "total", "severity": "ERROR", "members": [{"file": "fx/a.rs", "line": 30}, {"file": "fx/a.rs", "line": 10}]},
{"kind": "FUNCTION", "name": "w", "severity": "WARNING", "members": [{"file": "fx/a.rs", "line": 50}, {"file": "fx/b.rs", "line": 50}]},
{"kind": "FUNCTION", "name": "total", "severity": "ERROR", "members": [{"file": "fx/a.rs", "line": 20}, {"file": "fx/b.rs", "line": 20}]}
], "summary": {"total": 3}}
"#;

const NO_GROUPS: &str = "{\"groups\": [], \"summary\": {\"total\": 0}}\n";

/// Настоящий инструмент: новый член кластера — отказ с ключом в обоих прогонах, хотя инструмент вышел
/// с кодом 1; база с ним проходит.
#[test]
fn the_find_dup_defs_adapter_refuses_a_new_cluster_member_by_key() {
    let repo = real("dup-defs-real", "");
    for run in [gate(&repo, &[]), gate(&repo, &["--full"])] {
        assert_eq!(run.code, 1, "{}", run.output());
        let out = run.output();
        assert!(out.contains("baseline: 2 not in tools/base.txt: "), "{out}");
        assert!(
            out.contains("FUNCTION|total|fx/a.rs\ttotal: also in fx/b.rs"),
            "{out}"
        );
    }

    repo.write(BASE, KNOWN_PAIR);
    for run in [gate(&repo, &[]), gate(&repo, &["--full"])] {
        assert_eq!(run.code, 0, "{}", run.output());
    }
}

/// Код 1 — отчёт адаптера, иной ненулевой — отказ шага; у прочего адаптера и код 1 — отказ.
#[test]
fn only_the_find_dup_defs_adapter_takes_exit_code_one_as_a_report() {
    let passes = printing("dup-defs-code1", (PAIR, "", 1), KNOWN_PAIR);
    let run = gate(&passes, &[]);
    assert_eq!(run.code, 0, "{}", run.output());

    let failed = printing("dup-defs-code2", (PAIR, "", 2), KNOWN_PAIR);
    let out = gate(&failed, &[]).output();
    assert!(out.contains("extra step t: failed (code 2)"), "{out}");

    let other = with_adapter(
        "dup-defs-other",
        (PAIR, "", 1),
        KNOWN_PAIR,
        "step_t_adapter = \"cargo-dupes\"\n",
    );
    let out = gate(&other, &[]).output();
    assert!(out.contains("extra step t: failed (code 1)"), "{out}");
}

/// Берутся только ERROR: WARNING и INFO в базу не идут, а одноимённые члены одного файла нумеруются
/// по порядку строк.
#[test]
fn only_error_clusters_give_lines_and_same_name_members_of_a_file_are_numbered() {
    let repo = printing("dup-defs-numbers", (NUMBERED, "", 1), "");
    let out = gate(&repo, &[]).output();
    assert!(out.contains("baseline: 4 not in tools/base.txt: "), "{out}");
    for key in [
        "FUNCTION|total|fx/a.rs\t",
        "FUNCTION|total|fx/a.rs|#2\t",
        "FUNCTION|total|fx/a.rs|#3\t",
    ] {
        assert!(out.contains(key), "{key}: {out}");
    }
    assert!(!out.contains("|w|"), "{out}");
}

/// Отчёт, которому нельзя верить, — отказ шага, хотя база уже содержит все строки.
#[test]
fn a_report_that_cannot_be_trusted_refuses_the_step() {
    let wrong = PAIR.replace("\"total\": 1", "\"total\": 2");
    let cases = [
        ("dup-defs-empty", (NO_GROUPS, "", 0), "`summary.total` is 0"),
        (
            "dup-defs-wrong",
            (wrong.as_str(), "", 1),
            "`summary.total` is 2",
        ),
        (
            "dup-defs-stderr",
            (PAIR, "Warning: odd", 1),
            "wrote to stderr",
        ),
        (
            "dup-defs-text",
            ("not json\n", "", 1),
            "baseline: find-dup-defs output",
        ),
    ];
    for (name, output, reason) in cases {
        let run = gate(&printing(name, output, KNOWN_PAIR), &[]);
        let out = run.output();
        assert_eq!(run.code, 1, "{name}: {out}");
        assert!(out.contains(reason), "{name}: {reason}: {out}");
        assert!(!out.contains("extra step t: ok"), "{name}: {out}");
    }
}
