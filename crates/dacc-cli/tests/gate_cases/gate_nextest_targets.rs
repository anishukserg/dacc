//! Цели `harness = false` под `cargo nextest run` (решение 74, работа
//! w-gate-nextest): nextest опрашивает бинарь через `--list --format terse`
//! прежде, чем что-то запустит, и то, что цель ответила, решает исход. Простой
//! `main`, печатающий строку, и `main`, выходящий с кодом, отказывают громко, а
//! digest называет цель. `main`, молча отвечающий на `--list`, nextest не запускает
//! вовсе (запись l-nextest-harness-silent), поэтому цель `harness = false`, не названная в ключе
//! `harness_false_targets`, отказывает шагом тестов (работа w-nextest-harness-silent), а названная
//! проходит, и граница — молчащая названная цель — зафиксирована тестом.

use crate::common;

use common::gate_probe::{
    probe_with_config, refused_at_the_test_step, refused_by_the_target_check,
};
use common::{Run, TempRepo};
use std::fs;

/// Цели `harness = false`: nextest опрашивает бинарь через `--list`. Простой
/// `main`, печатающий строку, и `main`, выходящий с кодом, отказывают громко на
/// шаге тестов, и digest называет бинарь.
const HARNESS_FREE: &str = "\n[[test]]\nname = \"plain\"\nharness = false\n";

/// `main`, молча отвечающий на `--list` и падающий, если его запустили как тест.
const SILENT_MAIN: &str = "fn main() {\n    if std::env::args().any(|arg| arg == \"--list\") {\n        return;\n    }\n    std::process::exit(3);\n}\n";

/// `main`, отвечающий на `--list` строкой протокола libtest: один тест `ok`, который проходит (в
/// опросе игнорируемых тестов он молчит).
const LISTING_MAIN: &str = "fn main() {\n    let args: Vec<String> = std::env::args().collect();\n    if args.iter().any(|arg| arg == \"--list\") && !args.iter().any(|arg| arg == \"--ignored\") {\n        println!(\"ok: test\");\n    }\n}\n";

/// Ключ, называющий цель `plain`.
const NAMED: &str = "harness_false_targets = \"plain\"\n";

/// Дерево с целью `plain` (`harness = false`), телом `main` и настройкой `keys` в `dacc.toml`.
fn tree(name: &str, main: &str, keys: &str) -> TempRepo {
    probe_with_config(name, HARNESS_FREE, &[("tests/plain.rs", main)], keys)
}

/// Калитка на дереве `tree(…)` прошла; возвращаются дерево и прогон.
fn passed(name: &str, main: &str, keys: &str) -> (TempRepo, Run) {
    let repo = tree(name, main, keys);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 0, "{}", run.output());
    (repo, run)
}

/// Простой `main`, печатающий строку, и `main`, выходящий с кодом, — названные в ключе — отказывают
/// громко на шаге тестов, и digest называет цель или код.
#[test]
fn a_plain_main_that_prints_or_exits_refuses_loudly_and_the_digest_names_it() {
    for (name, main, text) in [
        (
            "print",
            "fn main() {\n    println!(\"plain ran\");\n}\n",
            "creating test list failed: for `probe::plain`",
        ),
        (
            "exit",
            "fn main() {\n    eprintln!(\"plain broke\");\n    std::process::exit(3);\n}\n",
            "exited with exit code 3 (stderr: plain broke)",
        ),
    ] {
        let run = tree(&format!("gate-nextest-harness-{name}"), main, NAMED).tool(&["gate"]);
        refused_at_the_test_step(&run);
        assert!(run.stdout.contains(text), "{}", run.output());
    }
}

/// Молчащая на `--list` цель, не названная в ключе, отказывает шагом тестов: вердикт называет цель
/// (`член/цель`), ключ и оба выхода — научить цель `--list` или `gate_command`. До работы
/// w-nextest-harness-silent калитка здесь была зелёной с нулём тестов.
#[test]
fn a_main_that_answers_list_silently_is_refused_unless_named() {
    let run = tree("gate-nextest-harness-silent", SILENT_MAIN, "").tool(&["gate"]);
    refused_by_the_target_check(&run);
    for word in [
        "probe/plain",
        "harness_false_targets",
        "--list",
        "gate_command",
    ] {
        assert!(run.verdict().contains(word), "{word}: {}", run.output());
    }
}

/// Цель, что отвечает на `--list`, названная в ключе, проходит как тест: nextest её запустил. Имя в
/// ключе — и `цель`, и `член/цель`.
#[test]
fn a_named_target_that_answers_list_runs_as_a_test() {
    for (name, key) in [
        ("name", NAMED),
        ("member", "harness_false_targets = \"probe/plain\"\n"),
    ] {
        let (_, run) = passed(&format!("gate-nextest-harness-{name}"), LISTING_MAIN, key);
        assert!(
            run.verdict().contains("; tests passed 1;"),
            "{}",
            run.output()
        );
    }
}

/// Граница (запись l-harness-named-silent): названная цель, молчащая на `--list`, не запускается, и
/// калитка зелёная с нулём тестов — имя в ключе выдаёт владелец дерева, и ловит такую цель только пол
/// `tests_floor`, если её тесты уже входили в число. Исчезнет граница — тест покраснеет.
#[test]
fn a_named_target_that_answers_list_silently_is_not_run_known_limitation() {
    let (repo, _) = passed("gate-nextest-harness-boundary", SILENT_MAIN, NAMED);
    let log = fs::read_to_string(repo.path("target/gate-tree/test.log")).expect("журнал шага");
    assert!(log.contains("0 tests run"), "{log}");
}

/// Имя в ключе без такой цели отказывает: оставленное имя разрешило бы вернувшуюся цель молча.
#[test]
fn a_name_in_the_key_without_a_target_is_refused() {
    let repo = probe_with_config(
        "gate-nextest-harness-stale",
        "",
        &[],
        "harness_false_targets = \"gone\"\n",
    );
    let run = repo.tool(&["gate"]);
    refused_by_the_target_check(&run);
    assert!(run.verdict().contains("`gone`"), "{}", run.output());
}

/// Дерево из двух членов, у каждого цель `t` с `harness = false`, и ключ `keys`.
fn two_members(name: &str, keys: &str) -> TempRepo {
    let member = "[package]\nname = \"other\"\nversion = \"0.1.0\"\nedition = \"2021\"\nlicense = \"MIT\"\n\n[[test]]\nname = \"t\"\nharness = false\n";
    let lock = "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"other\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"probe\"\nversion = \"0.1.0\"\n";
    probe_with_config(
        name,
        "members = [\"other\"]\n\n[[test]]\nname = \"t\"\nharness = false\n",
        &[
            ("tests/t.rs", LISTING_MAIN),
            ("other/Cargo.toml", member),
            ("other/src/lib.rs", "//! Other.\n"),
            ("other/tests/t.rs", LISTING_MAIN),
            ("Cargo.lock", lock),
        ],
        keys,
    )
}

/// Голое имя, что носят две цели, не называет ни одной: отказ сверки с именем, числом и целями, и
/// слово `member/target`. Так одноимённая цель нового члена не проходит молча под прежним именем.
#[test]
fn a_bare_name_that_two_targets_carry_is_refused_and_member_and_name_pass() {
    let bare = two_members(
        "gate-nextest-harness-shared",
        "harness_false_targets = \"t\"\n",
    )
    .tool(&["gate"]);
    refused_by_the_target_check(&bare);
    for word in [
        "`t` names 2 targets (other/t (test), probe/t (test))",
        "write member/target",
    ] {
        assert!(bare.verdict().contains(word), "{word}: {}", bare.output());
    }
    let exact = two_members(
        "gate-nextest-harness-exact",
        "harness_false_targets = \"probe/t other/t\"\n",
    )
    .tool(&["gate"]);
    assert_eq!(exact.code, 0, "{}", exact.output());
    assert!(
        exact.verdict().contains("; tests passed 2;"),
        "{}",
        exact.output()
    );
}

/// Пакет `probe` с двумя целями одного имени и разного вида, обе `harness = false`: `[[test]] t`
/// отвечает на `--list`, `[[bench]] t` молчит. Cargo такое пускает.
fn same_name_two_kinds(name: &str, keys: &str) -> TempRepo {
    probe_with_config(
        name,
        "\n[[test]]\nname = \"t\"\nharness = false\n\n[[bench]]\nname = \"t\"\nharness = false\n",
        &[("tests/t.rs", LISTING_MAIN), ("benches/t.rs", SILENT_MAIN)],
        keys,
    )
}

/// Ключ `член/цель`, которому подходят две цели одного члена (тест и бенч одного имени), отказывает
/// сверку, как голое имя двух целей: молчащий бенч не проходит под именем теста. Слово с видом,
/// `член/вид/цель`, называет каждую цель, и сверка проходит. Что шаг тестов дальше сделает с молчащей
/// названной целью, — граница l-harness-named-silent: проверяется только, что сверка не отказала.
#[test]
fn a_member_and_name_that_a_test_and_a_bench_share_is_refused_and_the_kind_tells_them_apart() {
    let shared = same_name_two_kinds(
        "gate-nextest-harness-kinds",
        "harness_false_targets = \"probe/t\"\n",
    )
    .tool(&["gate"]);
    refused_by_the_target_check(&shared);
    for word in [
        "`probe/t` names 2 targets (probe/t (test), probe/t (bench))",
        "write member/kind/target (probe/test/t probe/bench/t)",
    ] {
        assert!(
            shared.verdict().contains(word),
            "{word}: {}",
            shared.output()
        );
    }
    let exact = same_name_two_kinds(
        "gate-nextest-harness-kinds-exact",
        "harness_false_targets = \"probe/test/t probe/bench/t\"\n",
    )
    .tool(&["gate"]);
    assert!(
        !exact.verdict().contains("harness_false_targets"),
        "{}",
        exact.output()
    );
}
