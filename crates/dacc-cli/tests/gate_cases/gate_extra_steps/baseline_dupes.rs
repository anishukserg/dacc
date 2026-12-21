//! Адаптер `cargo-dupes` у шага с базой (работа w-gate-dupes): скрипт шага печатает вывод
//! `cargo dupes --format json` по файлам фикстуры дерева, калитка читает тела членов из дерева и
//! сверяет подгруппы точных дублей с файлом базы.

use super::baseline::{scripted, BASE};
use crate::common::extra_steps::gate;
use crate::common::TempRepo;

const KEYS: &str = "step_t_adapter = \"cargo-dupes\"\n";

/// Функция с пятью непустыми строками тела.
const BODY: &str = "fn f() {\n    let a = 1;\n    let b = 2;\n    let c = 3;\n    let d = 4;\n    a + b + c + d\n}\n";

/// Вывод `cargo dupes`: счётчики и одна точная группа из `fx/a.rs` и `fx/b.rs`.
fn output(second: &str) -> String {
    let member = |file: &str, name: &str| {
        format!(
            r#"{{"name": "{name}", "kind": "function", "file": "./{file}", "line_start": 1, "line_end": 7}}"#
        )
    };
    format!(
        "{{\"exact_duplicate_groups\": 1}}\n\n[{{\"fingerprint\": \"fp1\", \"similarity\": 1.0, \"members\": [{}, {}]}}]\n",
        member("fx/a.rs", "f"),
        member("fx/b.rs", second),
    )
}

/// Сценарий: шаг печатает `stdout`, пишет `stderr` и выходит с кодом 0; в дереве два файла
/// с телом `BODY`, `second` — второй файл (его текст).
fn scenario(name: &str, stdout: &str, stderr: &str, second: &str, base: &str) -> TempRepo {
    let body = format!("cat <<'JSON'\n{stdout}JSON\necho '{stderr}' >&2\n");
    let repo = scripted(name, &body, Some(base), KEYS);
    repo.write("fx/a.rs", BODY);
    repo.write("fx/b.rs", second);
    repo
}

const KNOWN: &str = "fp1|fx/a.rs|f\tgroup of 2\nfp1|fx/b.rs|f\tgroup of 2\n";

/// Новая подгруппа — отказ с ключом, и в обоих прогонах; база с ней проходит; те же члены с
/// иным телом — не подгруппа.
#[test]
fn the_cargo_dupes_adapter_refuses_a_new_subgroup_by_key() {
    let repo = scenario("dupes-new", &output("f"), "", BODY, "");
    for run in [gate(&repo, &[]), gate(&repo, &["--full"])] {
        assert_eq!(run.code, 1, "{}", run.output());
        let out = run.output();
        assert!(out.contains("baseline: 2 not in tools/base.txt: "), "{out}");
        assert!(
            out.contains("fp1|fx/a.rs|f\tgroup of 2: fx/a.rs:1-7, fx/b.rs:1-7"),
            "{out}"
        );
    }

    repo.write(BASE, KNOWN);
    for run in [gate(&repo, &[]), gate(&repo, &["--full"])] {
        assert_eq!(run.code, 0, "{}", run.output());
    }

    // Тело второго члена изменилось: подгруппы нет, строк нет — новых ключей нет.
    let other = scenario(
        "dupes-other",
        &output("f"),
        "",
        &BODY.replace("= 4", "= 5"),
        "",
    );
    let run = gate(&other, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// `Failed to parse` в stderr шага при коде 0 — отказ шага, хотя база уже содержит все строки.
#[test]
fn a_failed_to_parse_line_in_the_step_stderr_refuses_even_with_exit_zero() {
    let stderr = "Warning: Failed to parse fx/c.rs: cannot parse string into token stream";
    let repo = scenario("dupes-failed-parse", &output("f"), stderr, BODY, KNOWN);
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    let out = run.output();
    assert!(
        out.contains("extra step t: baseline: cargo dupes did not read a file"),
        "{out}"
    );
    assert!(out.contains("Failed to parse fx/c.rs"), "{out}");
    assert!(!out.contains("extra step t: ok"), "{out}");
}
