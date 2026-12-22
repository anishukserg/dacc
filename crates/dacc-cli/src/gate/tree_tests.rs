use super::*;

fn names() -> Vec<String> {
    vec!["zzname".to_owned()]
}

fn judged(text: &str, listing: &str) -> bool {
    has_external_name(
        text.as_bytes(),
        &names(),
        Scope::Identifiers,
        &parse_boundary(listing),
    )
}

#[test]
fn identifiers_are_the_hyphenated_components_of_listed_paths_in_two_forms() {
    let boundary = parse_boundary(
        "# comment\ndoc/journal.toml\ndoc/work/W-Zzname-Doc.rs\ndoc/journal/s_zzname_doc/20260101T000000Z-note.toml\n",
    );
    assert_eq!(
        boundary.identifiers,
        [
            "20260101t000000z-note",
            "20260101t000000z_note",
            "s-zzname-doc",
            "s_zzname_doc",
            "w-zzname-doc",
            "w_zzname_doc",
        ]
    );
}

#[test]
fn a_word_without_a_separator_is_not_an_identifier() {
    // `doc` и `journal` — общие слова: их вырезание скрыло бы имя, в котором они стоят.
    assert!(parse_boundary("doc/journal.toml\n").identifiers.is_empty());
}

#[test]
fn only_the_identifier_occurrences_are_cut() {
    let listing = "doc/work/w-zzname-doc.rs\n";
    assert!(!judged("см. w-zzname-doc и W_ZZNAME_DOC\n", listing));
    assert!(judged("см. w-zzname-doc и zzname\n", listing));
    assert!(judged("w-zzname-docs zzname\n", listing));
    // Склейка остатков вырезанного места не рождает имя.
    assert!(!judged("zzn-w-zzname-doc-ame\n", listing));
}

#[test]
fn the_key_follows_the_identifiers_not_the_other_lines() {
    let one = parse_boundary("# a\ndoc/w-zzname-a.rs\n");
    let same = parse_boundary("# b\n\ndoc/w-zzname-a.rs\n");
    let other = parse_boundary("doc/w-zzname-b.rs\n");
    assert_eq!(one.identifiers_key(), same.identifiers_key());
    assert_ne!(one.identifiers_key(), other.identifiers_key());
}
