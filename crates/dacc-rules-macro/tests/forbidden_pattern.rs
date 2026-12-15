//! `check_crate!()` и мера `ForbiddenPattern` на настоящем крейте-фикстуре (работа
//! w-rule-forbidden-pattern).
//!
//! Это пары «атака — контроль» уровня компиляции: запрещённый токен в production-коде роняет
//! сборку с сообщением, где названы файл, строка, правило и шаблон; тот же токен в комментарии,
//! в строке и в тестовом коде сборку не роняет. Известный долг принимает ровно записанное число
//! вхождений. Ожидаемый текст вердикта тест берёт у самого `dacc-rules`, как и остальные тесты
//! макроса, а точные строки сверяет литералами.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use std::fs;
use std::path::Path;

#[path = "support/workspace.rs"]
mod workspace;
use workspace::{
    assert_builds_quietly, assert_refused_with_verdict, cargo_check, fixture_root, stderr,
    write_workspace, HEADER,
};

const LIB: &str = "dacc_rules_macro::check_crate!();\npub mod bad;\n";

/// Проекция с правилом: `std::env::var` запрещён в `src/`.
fn rules(production_only: bool) -> String {
    format!(
        "{HEADER}r-no-env\tforbidden-pattern\tpattern=std::env::var,scope=src/**,production_only={production_only}\n"
    )
}

fn write_rules(root: &Path, text: &str) {
    fs::write(root.join("dacc.rules"), text).expect("dacc.rules записан");
}

fn write_bad(root: &Path, text: &str) {
    fs::write(root.join("member/src/bad.rs"), text).expect("bad.rs записан");
}

fn write_allow(root: &Path, entries: &str) {
    fs::write(root.join("member/dacc.allow"), format!("{HEADER}{entries}"))
        .expect("dacc.allow записан");
}

const READS_THE_ENVIRONMENT: &str =
    "//! Reads the environment.\npub fn home() -> Option<String> {\n    std::env::var(\"HOME\").ok()\n}\n";

/// Атака: запрещённый токен в production-коде. Контроль: тот же токен в комментарии, в строке
/// и в документации — сборка проходит тихо.
#[test]
fn a_forbidden_token_in_production_code_fails_the_build_and_the_same_token_elsewhere_passes() {
    let root = fixture_root("forbidden-attack");
    write_workspace(&root, LIB);
    write_rules(&root, &rules(true));
    write_bad(&root, READS_THE_ENVIRONMENT);

    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(true), &output);
    assert_eq!(
        expected,
        ["src/bad.rs: r-no-env: pattern `std::env::var` forbidden at line 3 — fix the violation or record known debt"]
    );
    let text = stderr(&output);
    assert!(
        text.contains("error: src/bad.rs: r-no-env: pattern `std::env::var` forbidden at line 3"),
        "{text}"
    );

    write_bad(
        &root,
        "//! Reads std::env::var only in the settings route.\n\
         // std::env::var(\"HOME\")\n\
         /* std::env::var(\"HOME\") */\n\
         /// std::env::var in a doc comment\n\
         pub const NOTE: &str = \"std::env::var is forbidden here\";\n\
         pub const RAW: &str = r#\"std::env::var(\"HOME\")\"#;\n",
    );
    assert_builds_quietly(&cargo_check(&root));
    let _ = fs::remove_dir_all(&root);
}

/// Тестовый код пропускается при `production_only` и ловится без него: правка флага в проекции
/// перезапускает проверку.
#[test]
fn the_same_token_in_test_code_passes_when_production_only() {
    let root = fixture_root("forbidden-test-code");
    write_workspace(&root, LIB);
    write_rules(&root, &rules(true));
    write_bad(
        &root,
        "pub fn prod() {}\n#[cfg(test)]\nmod tests {\n    fn t() {\n        let _ = std::env::var(\"X\");\n    }\n}\n",
    );
    assert_builds_quietly(&cargo_check(&root));

    write_rules(&root, &rules(false));
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(false), &output);
    assert_eq!(
        expected,
        ["src/bad.rs: r-no-env: pattern `std::env::var` forbidden at line 5 — fix the violation or record known debt"]
    );
    let _ = fs::remove_dir_all(&root);
}

/// Известный долг — число вхождений: ровно столько собирается, на одно больше или меньше — нет.
#[test]
fn known_debt_allows_exactly_n_occurrences() {
    let root = fixture_root("forbidden-known-debt");
    write_workspace(&root, LIB);
    write_rules(&root, &rules(true));
    write_bad(
        &root,
        "pub fn a() {\n    let _ = std::env::var(\"A\");\n    let _ = std::env::var(\"B\");\n}\n",
    );

    write_allow(&root, "r-no-env\tsrc/bad.rs\t2\tw-settings\n");
    assert_builds_quietly(&cargo_check(&root));

    write_allow(&root, "r-no-env\tsrc/bad.rs\t1\tw-settings\n");
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(true), &output);
    assert_eq!(
        expected,
        ["src/bad.rs: r-no-env: pattern `std::env::var` forbidden at lines 2, 3 — measure 2 is above the recorded 1; fix the violation"]
    );

    write_allow(&root, "r-no-env\tsrc/bad.rs\t3\tw-settings\n");
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(true), &output);
    assert_eq!(
        expected,
        ["src/bad.rs: r-no-env: measure 2 is below the recorded 3 — lower the allow entry to 2"]
    );

    write_allow(&root, "");
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(true), &output);
    assert!(expected[0].contains("at lines 2, 3 — fix the violation or record known debt"));
    let _ = fs::remove_dir_all(&root);
}

/// Атака (работа w-walk-all-targets): запрещённое имя лежит только в `benches/` и `examples/`
/// члена. Раньше макрос обходил `src/` и `tests/`, и сборка проходила; теперь она падает с
/// вердиктом `dacc-rules` дословно. Контроль: правило с областью `src/**` целей не выбирает.
#[test]
fn a_forbidden_token_in_benches_or_examples_fails_the_build() {
    let root = fixture_root("forbidden-targets");
    write_workspace(&root, LIB);
    write_bad(&root, "pub const OK: u32 = 1;\n");
    for dir in ["benches", "examples"] {
        let dir = root.join("member").join(dir);
        fs::create_dir_all(&dir).expect("каталог цели создан");
        fs::write(dir.join("zz.rs"), "pub fn facade_v1() {}\n").expect("цель записана");
    }
    let wide = format!(
        "{HEADER}r-no-facade\tforbidden-pattern\tpattern=facade_v1,scope=**,production_only=true\n"
    );
    write_rules(&root, &wide);
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &wide, &output);
    assert_eq!(
        expected,
        [
            "benches/zz.rs: r-no-facade: pattern `facade_v1` forbidden at line 1 — fix the violation or record known debt",
            "examples/zz.rs: r-no-facade: pattern `facade_v1` forbidden at line 1 — fix the violation or record known debt",
        ]
    );

    let narrow = format!(
        "{HEADER}r-no-facade\tforbidden-pattern\tpattern=facade_v1,scope=src/**,production_only=true\n"
    );
    write_rules(&root, &narrow);
    assert_builds_quietly(&cargo_check(&root));
    let _ = fs::remove_dir_all(&root);
}
