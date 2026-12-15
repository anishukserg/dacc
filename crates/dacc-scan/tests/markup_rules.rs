//! Атаки на контракты разметки кода (RFC-0001): применение к любому элементу
//! и отказ на ошибке записи разметки.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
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

/// Каталог с файлами исходников и каталог порождения рядом.
fn markup_case(name: &str, source: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("dacc-markup-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("src")).expect("каталог сценария создан");
    fs::write(root.join("src/a.rs"), source).expect("исходник записан");
    fs::create_dir_all(root.join("out")).expect("каталог порождения создан");
    root
}

/// Атака на инвариант «разметка применима к любому элементу»: разметка
/// вложенной функции, метода impl и метода трейта собирается сканом, и
/// пропавшая константа краснеет, а не уходит молча. Поле структуры — вне
/// границы: атрибут-макрос на поле язык не допускает, «элемент, допускающий
/// атрибут» поле не называет.
#[dacc_derive::doc_anchor(id = "markup-any-item-enforced")]
#[test]
fn markup_any_item_enforced() {
    let root = markup_case(
        "any-item",
        "#[doc_anchor(id = \"top-level\")]\npub struct Top;\n#[doc_anchor(id = \"in-fn\")]\npub fn outer() {\n    #[doc_anchor(id = \"nested\")]\n    fn inner() {}\n}\nimpl Top {\n    #[doc_anchor(id = \"in-impl\")]\n    pub fn method(&self) {}\n}\n#[doc_anchor(id = \"on-trait\")]\npub trait Shape {\n    #[doc_anchor(id = \"trait-method\")]\n    fn draw(&self);\n}\n",
    );
    let out = root.join("out");
    dacc_scan::emit_anchors(&[root.join("src").as_path()], &out).expect("разметка собрана");
    let generated = fs::read_to_string(out.join("anchors.rs")).expect("константы записаны");
    for ident in [
        "top_level",
        "in_fn",
        "nested",
        "in_impl",
        "on_trait",
        "trait_method",
    ] {
        assert!(
            generated.contains(&format!("pub const {ident}: AnchorId")),
            "константа {ident} не порождена: {generated}"
        );
    }
}

/// Атака на инвариант «ошибка разметки отвергается на месте»: опечатка в
/// ключе атрибута — отказ скана с именем причины, а не молчаливое снятие
/// разметки.
#[dacc_derive::doc_anchor(id = "markup-error-rejected-enforced")]
#[test]
fn markup_error_rejected_enforced() {
    let root = markup_case("error", "#[doc_anchor(idd = \"typo\")]\npub struct X;\n");
    let out = root.join("out");
    let error = dacc_scan::emit_anchors(&[root.join("src").as_path()], &out)
        .expect_err("разметка с опечаткой принята");
    assert!(
        error.to_string().contains("idd"),
        "причина отказа не называет ключ: {error}"
    );
}
