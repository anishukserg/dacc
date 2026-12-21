//! Места свёрнутого сообщения digest (RFC-0004, решение 73, работа
//! w-access-budgets, круг 2): обычный ответ называет до трёх различных мест и
//! число остальных, `--full` называет каждое, JSON с `--full` даёт по записи на
//! место прежней формы, а если в ответе есть запись, чьих мест названо меньше, чем
//! есть, перед вердиктом стоит строка, как получить все. Формы журналов — как их
//! пишет настоящий rustc: короткая и JSON cargo, снятые с rustc 1.98.
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;

use common::json::{parse, Json};
use common::{tool_at, Run, TempRepo};

/// Сообщение компилятора, как его печатает cargo с `--message-format=json`
/// (поля и порядок настоящие, длинное объяснение кода сокращено): место — `@L@`.
const REAL_JSON: &str = r#"{"reason":"compiler-message","package_id":"path+file:///work/probe#0.1.0","manifest_path":"/work/probe/Cargo.toml","target":{"kind":["lib"],"crate_types":["lib"],"name":"probe","src_path":"/work/probe/src/lib.rs","edition":"2021","doc":true,"doctest":true,"test":true},"message":{"rendered":"error[E0425]: cannot find value `missing` in this scope\n --> src/lib.rs:@L@:13\n  |\n@L@ |     let _ = missing;\n  |             ^^^^^^^ not found in this scope\n\n","$message_type":"diagnostic","children":[],"level":"error","message":"cannot find value `missing` in this scope","spans":[{"byte_end":32,"byte_start":25,"column_end":20,"column_start":13,"expansion":null,"file_name":"src/lib.rs","is_primary":true,"label":"not found in this scope","line_end":@L@,"line_start":@L@,"suggested_replacement":null,"suggestion_applicability":null,"text":[{"highlight_end":20,"highlight_start":13,"text":"    let _ = missing;"}]}],"code":{"code":"E0425","explanation":"An unresolved name was used."}}}"#;

const HEAD: &str = "cannot find value `missing` in this scope";

fn json_log(lines: &[usize]) -> String {
    let mut log: String = lines
        .iter()
        .map(|line| REAL_JSON.replace("@L@", &line.to_string()) + "\n")
        .collect();
    log.push_str("{\"reason\":\"build-finished\",\"success\":false}\n");
    log
}

/// Короткая форма `--message-format=short`, как её печатает настоящий cargo.
fn short_log(lines: &[usize]) -> String {
    let mut log = String::from("    Checking probe v0.1.0 (/work/probe)\n");
    for line in lines {
        log.push_str(&format!(
            "src/lib.rs:{line}:13: error[E0425]: {HEAD}: not found in this scope\n"
        ));
    }
    log.push_str("error: could not compile `probe` (lib) due to previous errors\n");
    log
}

fn digest(repo: &TempRepo, log: &str, extra: &[&str]) -> Run {
    repo.write("run.log", log);
    let mut args = vec!["digest", "run.log"];
    args.extend_from_slice(extra);
    repo.tool(&args)
}

/// Места `src/lib.rs:строка:13` через запятую.
fn at(lines: &[usize]) -> String {
    lines
        .iter()
        .map(|line| format!("src/lib.rs:{line}:13"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Журналы одних и тех же ошибок в обеих формах: ответ не зависит от формы.
fn forms(lines: &[usize]) -> [(&'static str, String); 2] {
    [("short", short_log(lines)), ("json", json_log(lines))]
}

/// Заголовок так, как его печатает форма: короткая несёт метку спана.
fn head_of(form: &str) -> String {
    if form == "short" {
        format!("{HEAD}: not found in this scope")
    } else {
        HEAD.to_owned()
    }
}

fn digest_of(outcome: &Json) -> &Json {
    outcome.get("data").get("digest")
}

#[test]
fn six_places_are_three_named_and_the_count_of_the_rest() {
    let repo = TempRepo::new("places-six");
    for (form, log) in forms(&[2, 3, 4, 5, 6, 7]) {
        let run = digest(&repo, &log, &[]);
        assert_eq!(run.code, 1, "{form}: {}", run.output());
        let line = format!(
            "error[E0425] {} (×6, at {}, +3 more)",
            head_of(form),
            at(&[2, 3, 4])
        );
        assert!(
            run.stdout.contains(&line),
            "{form}: {line}\n{}",
            run.output()
        );
        // Усечения нет, но всех мест ответ не назвал: об этом строка перед вердиктом.
        assert!(!run.stdout.contains("shown "), "{form}: {}", run.output());
        let lines: Vec<&str> = run.stdout.lines().collect();
        let hint = lines[lines.len() - 2];
        assert!(hint.starts_with("places: "), "{form}: {hint}");
        assert!(
            hint.ends_with("cargo dacc digest run.log --full"),
            "{form}: {hint}"
        );
        assert_eq!(run.verdict(), "DIGEST FAILED: 6 errors", "{form}");
    }
}

#[test]
fn full_names_every_place_and_json_gives_a_record_per_place() {
    let repo = TempRepo::new("places-full");
    for (form, log) in forms(&[2, 3, 4, 5, 6, 7]) {
        let run = digest(&repo, &log, &["--full"]);
        assert!(
            run.stdout
                .contains(&format!("(×6, at {})", at(&[2, 3, 4, 5, 6, 7]))),
            "{form}: {}",
            run.output()
        );
        assert!(
            !run.stdout.contains("places: ") && !run.stdout.contains("more)"),
            "{form}"
        );

        let json = digest(&repo, &log, &["--full", "--format", "json"]);
        let outcome = parse(&json.stdout);
        let digest = digest_of(&outcome);
        let errors = digest.get("messages").get("errors").list();
        assert_eq!(errors.len(), 6, "{form}");
        for (index, record) in errors.iter().enumerate() {
            // Прежняя форма записи: те же шесть полей, место одно, число — на месте.
            assert_eq!(
                record.keys(),
                ["code", "file", "line", "column", "head", "count"]
            );
            assert_eq!(record.get("count").number(), Some(1));
            assert_eq!(record.get("file").text(), "src/lib.rs");
            assert_eq!(record.get("line").number(), Some(2 + index));
            assert_eq!(record.get("column").number(), Some(13));
            assert_eq!(record.get("head").text(), head_of(form));
        }
        assert_eq!(digest.get("errors").number(), Some(6));
        assert_eq!(digest.get("shown").number(), Some(6));
        assert_eq!(digest.get("total").number(), Some(6));
        assert!(!digest.get("truncated").flag());

        // Без `--full` JSON свёрнут: одна запись, первое место и число.
        let json = digest_json(&repo, &log);
        let outcome = parse(&json.stdout);
        let folded = digest_of(&outcome).get("messages").get("errors").list();
        assert_eq!(folded.len(), 1, "{form}");
        assert_eq!(folded[0].get("count").number(), Some(6));
        assert_eq!(folded[0].get("line").number(), Some(2));
    }
}

fn digest_json(repo: &TempRepo, log: &str) -> Run {
    digest(repo, log, &["--format", "json"])
}

#[test]
fn two_and_three_places_are_all_named_and_need_no_hint() {
    let repo = TempRepo::new("places-few");
    for lines in [&[2usize, 3][..], &[2, 3, 4]] {
        for (form, log) in forms(lines) {
            let run = digest(&repo, &log, &[]);
            let named = format!("(×{}, at {})", lines.len(), at(lines));
            assert!(
                run.stdout.contains(&named),
                "{form}: {named}\n{}",
                run.output()
            );
            assert!(
                !run.stdout.contains("places: ") && !run.stdout.contains("more)"),
                "{form}"
            );
        }
    }
    // Одно место на двух целях (lib и lib test печатают одну ошибку дважды): мест
    // два, оба названы, лишней подсказки нет, а JSON с `--full` помнит повтор.
    let log = short_log(&[2, 2, 3, 3]);
    let twice = digest(&repo, &log, &[]);
    assert!(
        twice.stdout.contains(&format!("(×4, at {})", at(&[2, 3]))),
        "{}",
        twice.output()
    );
    assert!(!twice.stdout.contains("places: "), "{}", twice.output());
    let json = digest(&repo, &log, &["--full", "--format", "json"]);
    let outcome = parse(&json.stdout);
    let counts: Vec<Option<usize>> = digest_of(&outcome)
        .get("messages")
        .get("errors")
        .list()
        .iter()
        .map(|record| record.get("count").number())
        .collect();
    assert_eq!(counts, [Some(2), Some(2)]);
}

#[test]
fn a_single_message_keeps_its_line_and_warnings_fold_too() {
    let repo = TempRepo::new("places-single");
    let mut log = short_log(&[2]);
    for line in 10..16 {
        log.push_str(&format!(
            "src/lib.rs:{line}:5: warning: unused variable: `x`\n"
        ));
    }
    let run = digest(&repo, &log, &[]);
    assert!(
        run.stdout.contains(&format!(
            "error[E0425] src/lib.rs:2 {HEAD}: not found in this scope\n"
        )),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("warning[-] unused variable: `x` (×6, at src/lib.rs:10:5, src/lib.rs:11:5, src/lib.rs:12:5, +3 more)"),
        "{}",
        run.output()
    );
}

/// Настоящий cargo: шесть мест одной ошибки в `cargo dacc run check` — три названы,
/// подсказка называет журнал прогона, а `digest <журнал> --full` даёт все шесть.
#[test]
fn a_real_run_names_the_log_that_holds_every_place() {
    let repo = TempRepo::new("places-real-run");
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    let body: String = (0..6).map(|_| "    let _ = missing;\n").collect();
    repo.write("src/lib.rs", &format!("pub fn f() {{\n{body}}}\n"));
    let run = tool_at(&repo.root, &["run", "check"], &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    let first = run.stdout.lines().next().unwrap_or_default();
    let log = first
        .strip_prefix("log: ")
        .expect("первая строка")
        .to_owned();
    assert!(
        run.stdout
            .contains(&format!("(×6, at {}, +3 more)", at(&[2, 3, 4]))),
        "{}",
        run.output()
    );
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(
        lines[lines.len() - 2],
        format!("places: 1 entry names fewer places than it repeats; every place: cargo dacc digest {log} --full")
    );
    let all = tool_at(&repo.root, &["digest", &log, "--full"], &[]);
    assert!(
        all.stdout
            .contains(&format!("(×6, at {})", at(&[2, 3, 4, 5, 6, 7]))),
        "{}",
        all.output()
    );
}

/// Повтор без места не теряется: JSON с `--full` даёт ему запись без файла, и
/// сумма чисел записей остаётся числом сообщения.
#[test]
fn a_repeat_with_no_place_keeps_the_sum_of_the_counts() {
    let repo = TempRepo::new("places-bare");
    let at = |spans: &str| {
        format!(
            "{{\"reason\":\"compiler-message\",\"message\":{{\"level\":\"error\",\"code\":{{\"code\":\"E0425\"}},\"rendered\":\"error[E0425]: {HEAD}\\n\",\"spans\":{spans}}}}}\n"
        )
    };
    let placed =
        r#"[{"file_name":"src/lib.rs","line_start":4,"column_start":9,"is_primary":true}]"#;
    let log = format!("{}{}{}", at("[]"), at(placed), at(placed));
    let json = digest(&repo, &log, &["--full", "--format", "json"]);
    let outcome = parse(&json.stdout);
    let records = digest_of(&outcome).get("messages").get("errors").list();
    let counts: Vec<(String, Option<usize>)> = records
        .iter()
        .map(|r| (r.get("file").text().to_owned(), r.get("count").number()))
        .collect();
    assert_eq!(
        counts,
        [("src/lib.rs".to_owned(), Some(2)), (String::new(), Some(1))]
    );
    assert_eq!(digest_of(&outcome).get("errors").number(), Some(3));
    // Место одно, оно названо, и подсказки нет: нечего получать.
    let text = digest(&repo, &log, &[]);
    assert!(
        text.stdout.contains("(×3, at src/lib.rs:4:9)"),
        "{}",
        text.output()
    );
    assert!(!text.stdout.contains("places: "), "{}", text.output());
}
