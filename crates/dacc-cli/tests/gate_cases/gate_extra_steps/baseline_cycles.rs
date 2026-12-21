//! Адаптер `rustqual-cycles` у шага с базой (работа w-gate-cycles): скрипт шага печатает
//! документы `{"member", "report"}` по членам снимка `doc/workspace.tsv` дерева (один член,
//! крейт `probe` сценария), калитка читает модули в циклах и сверяет их с файлом базы.

use super::baseline::{scripted, BASE};
use crate::common::extra_steps::gate;
use crate::common::TempRepo;

const KEYS: &str = "step_t_adapter = \"rustqual-cycles\"\n";

/// Документ члена: `cycles` — текст массива циклов.
fn document(member: &str, cycles: &str) -> String {
    format!("{{\"member\":\"{member}\",\"report\":{{\"coupling\":{{\"cycles\":{cycles}}}}}}}\n")
}

/// Сценарий: шаг печатает `stdout`, пишет `stderr` и выходит с кодом 0; в дереве свежий снимок
/// рабочего пространства.
fn scenario_with_stderr(name: &str, stdout: &str, stderr: &str, base: &str) -> TempRepo {
    let body = format!("cat <<'JSON'\n{stdout}JSON\necho '{stderr}' >&2\n");
    let repo = scripted(name, &body, Some(base), KEYS);
    let emitted = repo.tool(&["emit", "workspace"]);
    assert_eq!(emitted.code, 0, "{}", emitted.output());
    repo
}

/// Сценарий без stderr.
fn scenario(name: &str, stdout: &str, base: &str) -> TempRepo {
    scenario_with_stderr(name, stdout, "", base)
}

const KNOWN: &str = "probe::a\tcycle of 2\nprobe::b\tcycle of 2\n";

/// Новый модуль в цикле — отказ с ключом в обоих прогонах; база с ним проходит; вышедший из цикла
/// модуль — отказ только полного прогона.
#[test]
fn the_rustqual_cycles_adapter_refuses_a_module_new_to_a_cycle_by_key() {
    let repo = scenario(
        "cycles-new",
        &document("probe", r#"[["a","b","c"]]"#),
        KNOWN,
    );
    for run in [gate(&repo, &[]), gate(&repo, &["--full"])] {
        assert_eq!(run.code, 1, "{}", run.output());
        let out = run.output();
        assert!(out.contains("baseline: 1 not in tools/base.txt: "), "{out}");
        assert!(out.contains("probe::c\tcycle of 3: a, b, c"), "{out}");
    }

    repo.write(BASE, &format!("{KNOWN}probe::c\told\n"));
    for run in [gate(&repo, &[]), gate(&repo, &["--full"])] {
        assert_eq!(run.code, 0, "{}", run.output());
    }

    let shrunk = scenario(
        "cycles-gone",
        &document("probe", r#"[["a","b"]]"#),
        &format!("{KNOWN}probe::c\told\n"),
    );
    let partial = gate(&shrunk, &[]);
    assert_eq!(partial.code, 0, "{}", partial.output());
    let full = gate(&shrunk, &["--full"]);
    assert_eq!(full.code, 1, "{}", full.output());
    assert!(full.output().contains("probe::c"), "{}", full.output());
}

/// Член снимка без документа и документ члена вне снимка — отказ шага, хотя новых строк нет.
#[test]
fn a_member_without_a_document_or_outside_the_snapshot_refuses() {
    let repo = scenario("cycles-missing", &document("other", "[]"), KNOWN);
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    let out = run.output();
    assert!(
        out.contains(
            "extra step t: baseline: rustqual output: no document for the workspace members: probe"
        ),
        "{out}"
    );
    assert!(!out.contains("extra step t: ok"), "{out}");

    let stdout = document("probe", "[]") + &document("other", "[]");
    let extra = gate(&scenario("cycles-extra", &stdout, KNOWN), &[]);
    assert_eq!(extra.code, 1, "{}", extra.output());
    assert!(
        extra
            .output()
            .contains("outside the workspace snapshot: other"),
        "{}",
        extra.output()
    );
}

/// Отчёт без `coupling` (анализ связей выключен) — отказ, а не «ноль циклов».
#[test]
fn a_report_without_coupling_refuses() {
    let stdout = "{\"member\":\"probe\",\"report\":{\"summary\":{}}}\n";
    let repo = scenario("cycles-no-coupling", stdout, KNOWN);
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output()
            .contains("rustqual output for probe: no object `coupling`"),
        "{}",
        run.output()
    );
}

/// `Warning:` в stderr шага при коде 0 — отказ шага, хотя вывод годен и новых строк нет; пробелы
/// перед словом не мешают.
#[test]
fn a_warning_line_in_the_step_stderr_refuses_even_with_exit_zero() {
    for (index, place) in ["crates/m/src/a.rs", "crates/m/src/b.rs"]
        .iter()
        .enumerate()
    {
        let stderr = format!("{}Warning: Failed to parse {place}", " ".repeat(index * 3));
        let name = format!("cycles-warning-{index}");
        let repo = scenario_with_stderr(&name, &document("probe", "[]"), &stderr, KNOWN);
        let run = gate(&repo, &[]);
        assert_eq!(run.code, 1, "{}", run.output());
        let out = run.output();
        for wanted in [
            "extra step t: baseline: rustqual did not read a file, its cycles are unknown",
            &format!("Failed to parse {place}"),
        ] {
            assert!(out.contains(wanted), "{out}");
        }
        assert!(!out.contains("extra step t: ok"), "{out}");
    }
}
