//! Примеры трейлеров в публичных документах (работа w-docs-truth): участник
//! учится форме основания по CONTRIBUTING.md и соседним документам, поэтому
//! каждый пример `Dacc-Work:` и `Dacc-Slice:` имеет форму, которую инструмент
//! принимает, — slug `w-…` и `s-…` (решение 31), а не прежний номер `wNNNN`.
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use std::fs;
use std::path::Path;

const DOCUMENTS: [&str; 4] = ["README.md", "DACC.md", "GUARANTEES.md", "CONTRIBUTING.md"];

/// Значение трейлера — slug с нужным префиксом: строчные латинские буквы,
/// цифры и дефисы после `w-` или `s-`.
fn is_slug(value: &str, prefix: &str) -> bool {
    value.strip_prefix(prefix).is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    })
}

#[test]
fn trailer_examples_in_public_documents_have_the_accepted_form() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut seen = 0;
    let mut problems = Vec::new();
    for document in DOCUMENTS {
        let text = fs::read_to_string(root.join(document)).expect("документ читается");
        for (key, prefix) in [("Dacc-Work: ", "w-"), ("Dacc-Slice: ", "s-")] {
            for (at, _) in text.match_indices(key) {
                seen += 1;
                let value: String = text[at + key.len()..]
                    .chars()
                    .take_while(|c| !c.is_whitespace() && *c != '`')
                    .collect();
                if !is_slug(&value, prefix) {
                    problems.push(format!("{document}: {key}{value}"));
                }
            }
        }
    }
    assert!(seen > 0, "ни одного примера трейлера — проверять нечего");
    assert!(
        problems.is_empty(),
        "примеры трейлеров в форме, которую инструмент не принимает:\n{}",
        problems.join("\n")
    );
}
