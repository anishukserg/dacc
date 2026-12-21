//! База добавочного шага (ADR-2026-082, работа w-gate-baseline): калитка сверяет строки
//! `ключ<TAB>описание` из stdout шага с файлом базы дерева. Новый ключ — отказ; исчезнувший — отказ
//! только при полном прогоне (`--full`); описание в сверке не участвует.

use crate::common::extra_steps::{gate, project, script, step};
use crate::common::{Run, TempRepo};

pub(super) const BASE: &str = "tools/base.txt";

/// Сценарий: шаг яруса commit печатает `stdout` (формат `printf`) и выходит с `code`, у него база
/// `base` (`None` — файла базы нет).
fn scenario(name: &str, stdout: &str, code: i32, base: Option<&str>) -> TempRepo {
    let body = format!("printf '{stdout}'\nprintf 'warning: not a line\\n' >&2\nexit {code}");
    scripted(name, &body, base, "")
}

/// То же со своим телом скрипта шага и добавочными ключами шага `t` (например `step_t_adapter`).
pub(super) fn scripted(name: &str, body: &str, base: Option<&str>, keys: &str) -> TempRepo {
    let repo = project(name, "");
    let tool = script(&repo, "tool.sh", body);
    let rest = format!("step_t_baseline = \"{BASE}\"\n{keys}");
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nextra_steps = \"t\"\n{}",
            step("t", &format!("sh {tool}"), "commit", &rest)
        ),
    );
    if let Some(base) = base {
        repo.write(BASE, base);
    }
    repo
}

/// Прогон без `--full` и с ним: частичный и полный.
fn both(repo: &TempRepo) -> (Run, Run) {
    (gate(repo, &[]), gate(repo, &["--full"]))
}

#[test]
fn matching_lines_pass_whatever_their_description() {
    let repo = scenario(
        "base-same",
        "a\\tone\\nb\\ttwo\\n",
        0,
        Some("b\told\na\tone\n\n"),
    );
    let (partial, full) = both(&repo);
    assert_eq!(partial.code, 0, "{}", partial.output());
    assert_eq!(full.code, 0, "{}", full.output());
    // Stderr шага в строки базы не попадает: `warning: …` без TAB не отказ.
    assert!(
        partial.verdict().contains("extra 1 of 1"),
        "{}",
        partial.output()
    );
}

#[test]
fn a_new_line_refuses_in_both_runs_and_names_its_key() {
    let repo = scenario(
        "base-new",
        "a\\tone\\nnewkey\\tbrand new\\n",
        0,
        Some("a\told\n"),
    );
    let (partial, full) = both(&repo);
    for run in [partial, full] {
        assert_eq!(run.code, 1, "{}", run.output());
        let out = run.output();
        assert!(
            out.contains("baseline: 1 not in tools/base.txt: newkey"),
            "{out}"
        );
        assert!(out.contains("newkey\tbrand new"), "{out}");
    }
}

#[test]
fn a_gone_line_refuses_only_a_full_run() {
    let repo = scenario(
        "base-gone",
        "a\\tone\\n",
        0,
        Some("a\told\nfixed\tgone now\n"),
    );
    let (partial, full) = both(&repo);
    assert_eq!(partial.code, 0, "частичный прогон: {}", partial.output());
    assert_eq!(full.code, 1, "{}", full.output());
    let out = full.output();
    assert!(
        out.contains("baseline: 1 gone from the output, still in tools/base.txt: fixed"),
        "{out}"
    );
    assert!(
        out.contains("delete them from the baseline in this commit"),
        "{out}"
    );
    // Калитка базу не пишет.
    let text = std::fs::read_to_string(repo.path(BASE)).unwrap_or_default();
    assert_eq!(text, "a\told\nfixed\tgone now\n");
}

#[test]
fn a_new_and_a_gone_line_are_both_named() {
    let repo = scenario("base-both", "n\\tx\\n", 0, Some("o\ty\n"));
    let full = gate(&repo, &["--full"]);
    assert_eq!(full.code, 1, "{}", full.output());
    let out = full.output();
    assert!(out.contains("1 not in tools/base.txt: n; 1 gone"), "{out}");
    // Частичный прогон отказывает на новом и молчит об исчезнувшем.
    let partial = gate(&repo, &[]);
    assert_eq!(partial.code, 1, "{}", partial.output());
    assert!(!partial.output().contains("gone"), "{}", partial.output());
}

#[test]
fn a_long_list_names_a_few_keys_and_counts_the_rest() {
    let lines = (0..25)
        .map(|n| format!("k{n:02}\\td{n}\\n"))
        .collect::<Vec<_>>()
        .concat();
    let repo = scenario("base-long", &lines, 0, Some(""));
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    let out = run.output();
    assert!(
        out.contains("25 not in tools/base.txt: k00, k01, k02, and 22 more"),
        "{out}"
    );
    assert!(out.contains("k19\td19"), "{out}");
    assert!(!out.contains("k20\td20"), "{out}");
    assert!(out.contains("and 5 more"), "{out}");
}

#[test]
fn a_malformed_line_or_base_is_refused_with_its_place() {
    let repo = scenario("base-shape-out", "a\\tone\\nplain\\n", 0, Some("a\tx\n"));
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output().contains("baseline: output line 2 is not"),
        "{}",
        run.output()
    );

    let repo = scenario("base-shape-base", "a\\tone\\n", 0, Some("a\tx\nplain\n"));
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output().contains("baseline tools/base.txt:2 is not"),
        "{}",
        run.output()
    );

    let repo = scenario("base-repeat", "a\\tone\\n", 0, Some("a\tx\nb\ty\na\tz\n"));
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output()
            .contains("tools/base.txt: key \"a\" is repeated (entries 1 and 3)"),
        "{}",
        run.output()
    );
}

#[test]
fn a_missing_baseline_file_is_refused_and_an_empty_one_is_an_empty_baseline() {
    let repo = scenario("base-missing", "", 0, None);
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output()
            .contains("baseline file not found: tools/base.txt"),
        "{}",
        run.output()
    );
    repo.write(BASE, "");
    let (partial, full) = both(&repo);
    assert_eq!(partial.code, 0, "{}", partial.output());
    assert_eq!(full.code, 0, "{}", full.output());
}

#[test]
fn a_failed_step_keeps_its_own_refusal_and_the_baseline_is_not_read() {
    // Новая строка и нет файла базы: сверка дала бы свой отказ, но шаг упал сам.
    let repo = scenario("base-failed", "newkey\\tx\\n", 3, None);
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    let out = run.output();
    assert!(out.contains("extra step t: failed (code 3)"), "{out}");
    assert!(!out.contains("baseline"), "{out}");
}

/// Шаг, у которого пропал каталог сборки или файл его stdout, вывода не прячет: калитка читает
/// stdout из своего дескриптора, а не пустую строку по имени файла.
fn deleted_output_is_still_read(name: &str, delete: &str, args: &[&str]) {
    let body = format!("printf 'new\\tx\\n'\n{delete}");
    let repo = scripted(name, &body, Some(""), "");
    let run = gate(&repo, args);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output().contains("1 not in tools/base.txt: new"),
        "{}",
        run.output()
    );
}

#[test]
fn a_step_that_removes_the_target_directory_still_hands_over_its_lines() {
    deleted_output_is_still_read(
        "base-rm-target",
        "rm -rf \"$CARGO_TARGET_DIR\"",
        &["--full"],
    );
}

#[test]
fn a_step_that_removes_its_stdout_file_still_hands_over_its_lines() {
    deleted_output_is_still_read(
        "base-rm-out",
        "rm -f \"$CARGO_TARGET_DIR/extra-t.out\"",
        &[],
    );
}

/// Отказ базы открывает ответ по шагу и укладывается в предел ответа калитки (8 КБ), как и любой
/// другой вывод шага: длинные описания не раздувают его, строки `ok` перед отказом нет.
#[test]
fn a_baseline_refusal_opens_the_step_answer_within_the_limit() {
    let long = "d".repeat(1000);
    let lines = (0..25)
        .map(|n| format!("k{n:02}\\t{long}\\n"))
        .collect::<Vec<_>>()
        .concat();
    let repo = scenario("base-limit", &lines, 0, Some(""));
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    let out = run.output();
    let start = out.find("extra step t: ").expect("ответ по шагу");
    assert!(
        out[start..].starts_with(
            "extra step t: baseline: 25 not in tools/base.txt: k00, k01, k02, and 22 more"
        ),
        "{out}"
    );
    assert!(!out.contains("extra step t: ok"), "{out}");
    let end = out[start..].find("full output:").expect("подвал") + start;
    assert!(
        end - start <= 8 * 1024,
        "ответ по шагу {} байт",
        end - start
    );
}

/// Метаданные: член `m` зависит от `direct`, тот — от `deep`; `direct` прямая, `deep` транзитивная.
const METADATA: &str = r#"{"packages": [
{"id": "m 0.1.0", "name": "m", "source": null, "dependencies": [
  {"name": "direct", "kind": null, "source": "registry+https://github.com/rust-lang/crates.io-index"}]},
{"id": "direct 1.0.0", "name": "direct", "source": "registry+https://github.com/rust-lang/crates.io-index",
 "dependencies": [{"name": "deep", "kind": null, "source": "registry+https://github.com/rust-lang/crates.io-index"}]},
{"id": "deep 1.0.0", "name": "deep", "source": "registry+https://github.com/rust-lang/crates.io-index", "dependencies": []}
], "workspace_members": ["m 0.1.0"], "resolve": {}}"#;

/// Строка базы для `deep` из реестра.
const KNOWN: &str = "deep:registry\ttransitive\n";

/// Шаг с адаптером `cargo-metadata` печатает JSON: новая транзитивная зависимость — отказ с её
/// именем, прямая и член в строки не попадают, база с ней проходит.
#[test]
fn the_cargo_metadata_adapter_refuses_a_new_transitive_dependency_by_name() {
    let body = format!("cat <<'JSON'\n{METADATA}\nJSON\n");
    let keys = "step_t_adapter = \"cargo-metadata\"\n";
    let repo = scripted("base-adapter", &body, Some(""), keys);
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    let out = run.output();
    assert!(
        out.contains("baseline: 1 not in tools/base.txt: deep"),
        "{out}"
    );
    assert!(out.contains("deep:registry\ttransitive"), "{out}");
    assert!(!out.contains("direct:registry"), "{out}");

    repo.write(BASE, KNOWN);
    let (partial, full) = both(&repo);
    assert_eq!(partial.code, 0, "{}", partial.output());
    assert_eq!(full.code, 0, "{}", full.output());

    // Без адаптера тот же вывод — не строки `ключ<TAB>описание`: отказ.
    let plain = scripted("base-no-adapter", &body, Some(""), "");
    let run = gate(&plain, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output().contains("output line 1 is not"),
        "{}",
        run.output()
    );
}

/// Нечитаемый вывод шага с адаптером — отказ и на ярусе коммита, без `--full`: пустой список
/// строк дал бы там молчаливое прохождение, а исчезнувшие строки видит только полный прогон.
#[test]
fn the_cargo_metadata_adapter_refuses_an_unreadable_output_in_the_commit_tier() {
    let keys = "step_t_adapter = \"cargo-metadata\"\n";
    let repo = scripted("base-adapter-bad", "echo 'not json'\n", Some(KNOWN), keys);
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output().contains("extra step t: baseline: "),
        "{}",
        run.output()
    );
    assert!(
        !run.output().contains("extra step t: ok"),
        "{}",
        run.output()
    );

    // Вывод `cargo metadata --no-deps` (`"resolve": null`) — тоже отказ, а не пустой список.
    let no_deps = METADATA.replace(r#""resolve": {}"#, r#""resolve": null"#);
    let body = format!("cat <<'JSON'\n{no_deps}\nJSON\n");
    let repo = scripted("base-adapter-no-deps", &body, Some(KNOWN), keys);
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output()
            .contains("extra step t: baseline: cargo metadata: no dependency graph"),
        "{}",
        run.output()
    );
}

/// Источник часть ключа: тот же пакет из другого источника (`[patch]` на git) — новая строка
/// в обоих прогонах, а прежняя исчезла — отказ при `--full`.
#[test]
fn a_changed_source_of_a_known_transitive_package_is_a_new_line() {
    let from_git = METADATA.replace(
        r#"{"id": "deep 1.0.0", "name": "deep", "source": "registry+https://github.com/rust-lang/crates.io-index""#,
        r#"{"id": "deep 1.0.0", "name": "deep", "source": "git+https://example.org/d#1""#,
    );
    let body = format!("cat <<'JSON'\n{from_git}\nJSON\n");
    let keys = "step_t_adapter = \"cargo-metadata\"\n";
    let repo = scripted("base-adapter-source", &body, Some(KNOWN), keys);
    let (partial, full) = both(&repo);
    assert_eq!(partial.code, 1, "{}", partial.output());
    assert!(
        partial
            .output()
            .contains("1 not in tools/base.txt: deep:git"),
        "{}",
        partial.output()
    );
    assert_eq!(full.code, 1, "{}", full.output());
    assert!(
        full.output()
            .contains("1 gone from the output, still in tools/base.txt: deep:registry"),
        "{}",
        full.output()
    );
}
