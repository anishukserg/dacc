//! Атаки на невыразимость подделки ссылки в самом крейте реестра
//! (работа w-registry-bypass): конструктор скана не должен попадать в крейт
//! ни из ручного модуля, ни через `include!` или `#[path]` в файле записи.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 3 места на 2026-12-15")]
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
const LIB: &str = "include!(concat!(env!(\"OUT_DIR\"), \"/adr.rs\"));\nmod taxonomy;\n";

/// Каталог реестра с пустыми каталогами записей, одной записью решения и
/// заданными ручными файлами: имя относительно корня реестра → содержимое.
fn fixture(tag: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("dacc-bypass-{tag}-{}", std::process::id()));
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

fn emit(root: &Path) -> Result<(), dacc_scan::ScanError> {
    dacc_scan::emit_registry(root, &[], &root.join("out"))
}

/// Ошибка скана обязана назвать файл и конструкцию.
fn assert_refused(root: &Path, file: &str, construct: &str) {
    let err = emit(root).expect_err("обход принят сканом");
    let text = err.to_string();
    assert!(text.contains(file), "нет имени файла {file}: {text}");
    assert!(
        text.contains(construct),
        "нет конструкции {construct}: {text}"
    );
}

/// Положительный контроль: чистый реестр с обычным `lib.rs` принимается.
#[test]
fn clean_registry_with_lib_include_is_accepted() {
    let root = fixture(
        "clean",
        &[
            ("lib.rs", LIB),
            ("taxonomy.rs", "pub const KIND: &str = \"adr\";\n"),
            ("build.rs", "fn main() { let _ = X::__from_scan(\"a\"); }\n"),
        ],
    );
    emit(&root).expect("чистый реестр отвергнут");
}

/// Проза в литерале и комментарии ручного модуля конструктор называть может.
#[test]
fn prose_mention_in_a_module_is_not_a_bypass() {
    let root = fixture(
        "prose",
        &[(
            "taxonomy.rs",
            "//! вызов __from_scan запрещён\npub const S: &str = \"__from_scan\";\n",
        )],
    );
    emit(&root).expect("упоминание в прозе отвергнуто");
}

/// Дефект 1: ручной модуль реестра подделывает ссылку через скрытый конструктор.
#[test]
fn hand_written_module_naming_the_constructor_is_refused() {
    let root = fixture(
        "forge",
        &[(
            "taxonomy.rs",
            "pub const fn forge(s: &'static str) -> dacc_core::AdrRef { dacc_core::AdrRef::__from_scan(s) }\n",
        )],
    );
    assert_refused(&root, "taxonomy.rs", "__from_scan");
}

/// То же для второго конструктора и для ручного модуля в подкаталоге.
#[test]
fn nested_module_naming_the_unchecked_constructor_is_refused() {
    let root = fixture(
        "nested",
        &[(
            "taxonomy/forge.rs",
            "fn f() { let _ = X::__new_unchecked(1); }\n",
        )],
    );
    assert_refused(&root, "forge.rs", "__new_unchecked");
}

/// Сырой идентификатор `r#__from_scan` — тот же конструктор.
#[test]
fn raw_identifier_is_the_same_constructor() {
    let root = fixture(
        "raw",
        &[("taxonomy.rs", "fn f() { X::r#__from_scan(\"a\"); }\n")],
    );
    assert_refused(&root, "taxonomy.rs", "__from_scan");
}

/// Дефект 2: файл записи подключает код через `include!`.
#[test]
fn record_with_include_is_refused() {
    let root = fixture(
        "include",
        &[(
            "adr/adr-evil.rs",
            "dacc_knowledge::adr!(status: DocStatus::Active,);\ninclude!(\"../taxonomy.rs\");\n",
        )],
    );
    assert_refused(&root, "adr-evil.rs", "include!");
}

/// `include!` с путём из OUT_DIR в записи тоже запрещён: запись не подключает код.
#[test]
fn record_with_out_dir_include_is_refused() {
    let root = fixture(
        "include-out",
        &[(
            "work/w-evil.rs",
            "dacc_work::work!(\"w-evil\",);\ninclude!(concat!(env!(\"OUT_DIR\"), \"/adr.rs\"));\n",
        )],
    );
    assert_refused(&root, "w-evil.rs", "include!");
}

/// Переименование макроса через `use ... as` не прячет `include!`.
#[test]
fn record_with_aliased_include_is_refused() {
    let root = fixture(
        "alias",
        &[(
            "adr/adr-evil.rs",
            "use core::include as inc;\ndacc_knowledge::adr!(status: DocStatus::Active,);\ninc!(\"../taxonomy.rs\");\n",
        )],
    );
    assert_refused(&root, "adr-evil.rs", "include");
}

/// Дефект 2: файл записи подключает модуль атрибутом `#[path]`.
#[test]
fn record_with_path_attribute_is_refused() {
    let root = fixture(
        "path",
        &[(
            "adr/adr-evil.rs",
            "dacc_knowledge::adr!(status: DocStatus::Active,);\n#[path = \"../taxonomy.rs\"]\nmod forged;\n",
        )],
    );
    assert_refused(&root, "adr-evil.rs", "#[path]");
}

/// `#[path]` под `cfg_attr` — тот же атрибут.
#[test]
fn record_with_cfg_attr_path_is_refused() {
    let root = fixture(
        "cfg-attr-path",
        &[(
            "adr/adr-evil.rs",
            "dacc_knowledge::adr!(status: DocStatus::Active,);\n#[cfg_attr(all(), path = \"../taxonomy.rs\")]\nmod forged;\n",
        )],
    );
    assert_refused(&root, "adr-evil.rs", "#[path]");
}

/// В ручном модуле `include!` допустим только из OUT_DIR.
#[test]
fn module_include_outside_out_dir_is_refused() {
    let root = fixture(
        "mod-include",
        &[("taxonomy.rs", "include!(\"forge.rs\");\n")],
    );
    assert_refused(&root, "taxonomy.rs", "include!");
}

/// Выход из OUT_DIR через `..` — не та форма.
#[test]
fn module_include_escaping_out_dir_is_refused() {
    let root = fixture(
        "mod-escape",
        &[(
            "taxonomy.rs",
            "include!(concat!(env!(\"OUT_DIR\"), \"/../forge.rs\"));\n",
        )],
    );
    assert_refused(&root, "taxonomy.rs", "include!");
}

/// Ручной модуль не подключает чужой файл атрибутом `#[path]`.
#[test]
fn module_path_attribute_is_refused() {
    let root = fixture(
        "mod-path",
        &[("taxonomy.rs", "#[path = \"../x/forge.rs\"]\nmod forge;\n")],
    );
    assert_refused(&root, "taxonomy.rs", "#[path]");
}

/// Подмена встроенного `concat!` ломает «точную форму» `include!`: определение
/// макроса с этим именем в ручном модуле запрещено.
#[test]
fn module_shadowing_a_builtin_macro_is_refused() {
    let root = fixture(
        "shadow",
        &[(
            "taxonomy.rs",
            "macro_rules! concat { ($($t:tt)*) => { \"forge.rs\" }; }\n",
        )],
    );
    assert_refused(&root, "taxonomy.rs", "macro_rules!");
}

/// Запись не объявляет файловый модуль: `mod x;` подтянул бы непросмотренный файл.
#[test]
fn record_declaring_a_file_module_is_refused() {
    let root = fixture(
        "mod-decl",
        &[(
            "adr/adr-evil.rs",
            "dacc_knowledge::adr!(status: DocStatus::Active,);\nmod forged;\n",
        )],
    );
    assert_refused(&root, "adr-evil.rs", "mod forged;");
}

/// `mod.rs` каталога записей скан записей пропускает, поэтому его проверяет
/// обход ручных модулей.
#[test]
fn mod_rs_in_a_record_dir_is_checked() {
    let root = fixture(
        "mod-rs",
        &[("adr/mod.rs", "fn f() { X::__from_scan(\"a\"); }\n")],
    );
    assert_refused(&root, "mod.rs", "__from_scan");
}
