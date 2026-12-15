//! Пограничные случаи лексера production-строк, проверенные при ревью работы
//! w-rules-core: поле под cfg(test), cfg(test) внутри строки, сырая строка,
//! вложенный комментарий, all и any, незакрытая строка.
#![expect(
    clippy::assertions_on_result_states,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

use dacc_rules::production_lines;

#[test]
fn production_lines_survive_edge_cases() {
    let field = "struct S {\n    a: u8,\n    #[cfg(test)]\n    b: u8,\n}\n\nfn f() {}\nfn g() {}\n";
    assert_eq!(production_lines(field).unwrap(), 6, "cfg(test) поле");
    let s =
        "fn f() { let x = \"#[cfg(test)] mod t {\"; }\n#[cfg(test)]\nmod t {\n    fn a() {}\n}\n";
    assert_eq!(production_lines(s).unwrap(), 1, "строка с cfg(test)");
    let r = "fn f() { let x = r#\"}\"#; }\n#[cfg(test)]\nfn t() {}\n";
    assert_eq!(production_lines(r).unwrap(), 1, "сырая строка");
    let c = "/* /* } */ */\nfn f() {}\n#[cfg(all(test, unix))]\nmod t { }\n";
    assert_eq!(
        production_lines(c).unwrap(),
        2,
        "вложенный комментарий и all"
    );
    let anyx = "#[cfg(any(test, feature = \"x\"))]\nfn f() {}\n";
    assert_eq!(
        production_lines(anyx).unwrap(),
        2,
        "any(test, x) — production"
    );
    assert!(production_lines("fn f() { \"unterminated }\n").is_err());
}
