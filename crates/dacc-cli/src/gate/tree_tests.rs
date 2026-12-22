use super::*;

/// Судит `text` в файле перечня `listing` по именам `names`.
fn judged(names: &[&str], text: &str, listing: &str) -> bool {
    let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    has_external_name(
        text.as_bytes(),
        &names,
        Scope::Identifiers,
        &parse_boundary(listing),
    )
}

#[test]
fn identifiers_are_the_hyphenated_file_names_without_extension_in_two_forms() {
    let boundary = parse_boundary(
        "# comment\ndoc/journal.toml\ndoc/work/W-Zzname-Doc.rs\ndoc/journal/s_zzname_doc/20260101T000000Z-note.toml\n",
    );
    assert_eq!(
        boundary.identifiers,
        [
            "20260101t000000z-note",
            "20260101t000000z_note",
            "w-zzname-doc",
            "w_zzname_doc",
        ]
    );
}

#[test]
fn a_directory_is_not_an_identifier() {
    let boundary = parse_boundary("crates/dacc-cli/src/lib.rs\ndoc/s_zzname_doc/events.toml\n");
    assert!(boundary.identifiers.is_empty());
}

#[test]
fn a_word_without_a_separator_is_not_an_identifier() {
    // `doc` и `journal` — общие слова: их вхождение освободило бы имя, в котором они стоят.
    assert!(parse_boundary("doc/journal.toml\n").identifiers.is_empty());
}

#[test]
fn a_name_inside_an_identifier_occurrence_is_free() {
    let listing = "doc/work/w-zzname-doc.rs\n";
    assert!(!judged(
        &["zzname"],
        "см. w-zzname-doc и W_ZZNAME_DOC\n",
        listing
    ));
    assert!(!judged(&["zzname"], "(w-zzname-doc.)\n", listing));
    assert!(!judged(&["zzname"], "w-zzname-doc", listing));
}

#[test]
fn a_name_outside_an_identifier_occurrence_is_judged() {
    let listing = "doc/work/w-zzname-doc.rs\n";
    assert!(judged(&["zzname"], "см. w-zzname-doc и zzname\n", listing));
    assert!(judged(&["zzname"], "zzname w-zzname-doc\n", listing));
}

#[test]
fn a_name_continued_past_the_end_of_an_identifier_is_judged() {
    let listing = "doc/slice/s-pilot-zzname.rs\n";
    assert!(judged(&["zzname", "zznamex"], "s-pilot-zznamex\n", listing));
}

#[test]
fn a_name_begun_with_the_tail_of_an_identifier_is_judged() {
    assert!(judged(&["zz-name"], "w-zz-name\n", "doc/w-zz.rs\n"));
}

#[test]
fn a_name_crossing_the_edge_of_a_standalone_identifier_is_judged() {
    // Идентификатор сам по себе (рядом точка), имя заходит за его край.
    assert!(judged(&["zz.name"], "w-zz.name\n", "doc/w-zz.rs\n"));
    assert!(judged(
        &["zzname.x"],
        "s-pilot-zzname.x\n",
        "doc/s-pilot-zzname.rs\n"
    ));
    assert!(judged(
        &["x.zzname"],
        "x.zzname-doc\n",
        "doc/zzname-doc.rs\n"
    ));
}

#[test]
fn an_identifier_glued_to_a_word_does_not_free_the_name() {
    let listing = "doc/work/w-zzname-doc.rs\n";
    for text in [
        "xw-zzname-docx\n",
        "w-zzname-doc-2\n",
        "w-zzname-doc_2\n",
        "2w-zzname-doc\n",
        "-w-zzname-doc\n",
    ] {
        assert!(judged(&["zzname"], text, listing), "{text}");
    }
}

#[test]
fn an_identifier_next_to_other_characters_frees_the_name() {
    let listing = "doc/work/w-zzname-doc.rs\n";
    for text in [
        "см. w-zzname-doc.\n",
        "`w-zzname-doc`\n",
        "w-zzname-doc/\n",
        "тест:w-zzname-doc,ещё\n",
    ] {
        assert!(!judged(&["zzname"], text, listing), "{text}");
    }
}

#[test]
fn a_name_at_the_very_edge_of_an_identifier_is_free() {
    assert!(!judged(&["zzname"], "zzname-doc\n", "doc/zzname-doc.rs\n"));
    assert!(!judged(
        &["zzdoc"],
        "zzname-zzdoc\n",
        "doc/zzname-zzdoc.rs\n"
    ));
    assert!(!judged(&["w-zz"], "w-zz\n", "doc/w-zz.rs\n"));
}

#[test]
fn overlapping_occurrences_of_a_name_are_all_judged() {
    // `p.p` стоит в идентификаторе `q-p.p` (2..5) и перекрывается с вхождением
    // за его краем (4..7): первое свободно, второе — нет.
    assert!(judged(&["p.p"], "q-p.p.p\n", "doc/q-p.p.rs\n"));
}

#[test]
fn the_name_is_found_in_the_text_without_any_listed_path() {
    assert!(judged(&["zzname"], "zzname\n", "doc/journal.toml\n"));
    assert!(!judged(&["zzname"], "ничего\n", "doc/journal.toml\n"));
}

#[test]
fn the_key_follows_the_identifiers_not_the_other_lines() {
    let one = parse_boundary("# a\ndoc/w-zzname-a.rs\n");
    let same = parse_boundary("# b\n\ndoc/w-zzname-a.rs\n");
    let other = parse_boundary("doc/w-zzname-b.rs\n");
    assert_eq!(one.identifiers_key(), same.identifiers_key());
    assert_ne!(one.identifiers_key(), other.identifiers_key());
}
