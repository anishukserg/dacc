//! Советы двух отказов скана, найденные пробным переводом пилота B (работа w-trial-refusals).
//! Отказ остаётся строгим: те же файлы отвергаются теми же ошибками, меняется только то, что
//! совет называет.
//!
//! Скан вызван той же функцией, что зовёт `build.rs` реестра (`emit_registry`); настоящую
//! сборку реестра с этими отказами работа проверила вручную в копии дерева, см. отчёт.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 5 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use std::fs;
use std::path::{Path, PathBuf};

const ACTIVE: &str = "dacc_knowledge::adr!(status: DocStatus::Active,);";

/// Каталог реестра с пустыми каталогами записей, одной записью решения и заданными файлами.
fn fixture(tag: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("dacc-advice-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in [
        "adr",
        "rfc",
        "thrust",
        "slice",
        "work",
        "obligation",
        "limitation",
        "upgrade",
        "invariant",
        "review",
        "guarantee",
        "level",
        "admission",
        "journal",
        "out",
    ] {
        fs::create_dir_all(root.join(dir)).expect("каталог создан");
    }
    fs::write(root.join("adr/adr-direct-plan.rs"), ACTIVE).expect("запись создана");
    for (name, text) in files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().expect("родитель есть")).expect("каталог создан");
        fs::write(path, text).expect("файл записан");
    }
    root
}

fn refusal(root: &Path) -> String {
    dacc_scan::emit_registry(root, &[], &root.join("out"))
        .expect_err("скан принял дерево")
        .to_string()
}

/// Имя таблицы TOML в кодовом спане с квадратными скобками читается как ссылка, и проверка
/// отказывает. Совет называет и второй выход: слово без скобок.
#[test]
fn a_prose_link_that_is_a_toml_table_name_advises_dropping_the_brackets() {
    let root = fixture(
        "link",
        &[(
            "adr/adr-grants.rs",
            "// The table `[grants]` lists the rights.\ndacc_knowledge::adr!(status: DocStatus::Active,);",
        )],
    );
    let text = refusal(&root);
    assert!(
        text.ends_with(
            "prose link `[grants]` references an anchor that is not marked with `#[doc_anchor]` — fix: mark the referenced symbol with #[doc_anchor]; if it is not a link (a TOML table name in a code span, for example), write the word without the brackets"
        ),
        "{text}"
    );
    // Без скобок проза проходит.
    fs::write(
        root.join("adr/adr-grants.rs"),
        "// The table grants lists the rights.\ndacc_knowledge::adr!(status: DocStatus::Active,);",
    )
    .expect("запись исправлена");
    dacc_scan::emit_registry(&root, &[], &root.join("out")).expect("исправленная проза отвергнута");
}

/// `#[path]` в реестре: совет называет оба способа — убрать атрибут, когда имя файла совпадает с
/// путём по умолчанию, и что такой модуль остаётся вне скана.
#[test]
fn a_path_attribute_advises_removing_it_and_names_the_cost() {
    let root = fixture(
        "path",
        &[(
            "taxonomy.rs",
            "#[path = \"taxonomy_data.rs\"]\nmod taxonomy_data;\n",
        )],
    );
    let text = refusal(&root);
    assert!(
        text.ends_with(
            "`#[path]` imports code into the registry crate outside the scan — fix: remove the construct: only generated code is imported; if the file name equals the default path of the module, removing the attribute is enough, but such a module stays outside the scan, and the tool does not see it"
        ),
        "{text}"
    );
}

/// Прочие подключения кода мимо скана получают совет без добавки о пути по умолчанию.
#[test]
fn other_imports_keep_the_plain_advice() {
    let root = fixture(
        "include",
        &[("taxonomy.rs", "include!(\"elsewhere.rs\");\n")],
    );
    let text = refusal(&root);
    assert!(
        text.ends_with("— fix: remove the construct: only generated code is imported"),
        "{text}"
    );
}
