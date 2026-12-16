use super::*;

fn edited(manifest: &str, member: &str) -> String {
    match plan(Some(manifest), member) {
        Ok(Planned::Edited(text)) => text,
        other => panic!("правка ожидалась: {other:?}"),
    }
}

/// Формы списка `members`: каждая прежняя строка остаётся, член появляется один раз и в том месте,
/// где его ставит человек.
#[test]
fn a_member_is_appended_to_every_form_of_the_list() {
    let cases: [(&str, &str, &str); 11] = [
        (
            "one line",
            "[workspace]\nmembers = [\"crates/*\", \"tools\"]\n",
            "[workspace]\nmembers = [\"crates/*\", \"tools\", \"doc\"]\n",
        ),
        (
            "empty",
            "[workspace]\nmembers = []\n",
            "[workspace]\nmembers = [\"doc\"]\n",
        ),
        (
            "trailing comma",
            "[workspace]\nmembers = [\"a\",]\n",
            "[workspace]\nmembers = [\"a\", \"doc\",]\n",
        ),
        (
            "comment after the list",
            "[workspace]\nmembers = [\"a\"] # the crates\n",
            "[workspace]\nmembers = [\"a\", \"doc\"] # the crates\n",
        ),
        (
            "multi line",
            "[workspace]\nmembers = [\n    \"a\",\n    \"b\",\n]\n",
            "[workspace]\nmembers = [\n    \"a\",\n    \"b\",\n    \"doc\",\n]\n",
        ),
        (
            "multi line without the last comma",
            "[workspace]\nmembers = [\n  \"a\",\n  \"b\" # last\n]\n",
            "[workspace]\nmembers = [\n  \"a\",\n  \"b\", # last\n  \"doc\",\n]\n",
        ),
        (
            "multi line with comments inside",
            "[workspace]\nmembers = [\n    # the library\n    \"a\",\n    # the tools\n]\n",
            "[workspace]\nmembers = [\n    # the library\n    \"a\",\n    \"doc\",\n    # the tools\n]\n",
        ),
        (
            "multi line, empty",
            "[workspace]\nmembers = [\n]\n",
            "[workspace]\nmembers = [\n    \"doc\",\n]\n",
        ),
        (
            "no members key",
            "[workspace]\nresolver = \"2\"\n\n[workspace.package]\nversion = \"1.0.0\"\n",
            "[workspace]\nmembers = [\"doc\"]\nresolver = \"2\"\n\n[workspace.package]\nversion = \"1.0.0\"\n",
        ),
        (
            "members under another table later",
            "[workspace]\nresolver = \"2\"\nmembers = [\"a\"]\n\n[profile.dev]\ndebug = 1\n",
            "[workspace]\nresolver = \"2\"\nmembers = [\"a\", \"doc\"]\n\n[profile.dev]\ndebug = 1\n",
        ),
        (
            "windows line ends",
            "[workspace]\r\nmembers = [\r\n    \"a\",\r\n]\r\n",
            "[workspace]\r\nmembers = [\r\n    \"a\",\r\n    \"doc\",\r\n]\r\n",
        ),
    ];
    for (name, manifest, expected) in cases {
        assert_eq!(edited(manifest, "doc"), expected, "{name}");
    }
}

/// Манифест пакета без раздела `[workspace]` получает раздел в конец; виртуальный манифест без
/// пакета — ещё и `resolver`; манифеста нет — пишется виртуальное рабочее пространство.
#[test]
fn a_package_gets_a_workspace_section_and_a_missing_manifest_a_virtual_one() {
    let package =
        "[package]\nname = \"p\"\nversion = \"0.1.0\"\n\n[dependencies]\nchrono = \"0.4\"\n";
    assert_eq!(
        edited(package, "doc"),
        format!("{package}\n[workspace]\nmembers = [\"doc\"]\n")
    );
    let no_newline = "[package]\nname = \"p\"";
    assert_eq!(
        edited(no_newline, "docs"),
        "[package]\nname = \"p\"\n\n[workspace]\nmembers = [\"docs\"]\n"
    );
    let tables = "[patch.crates-io]\ndacc = { path = \"x\" }\n";
    assert_eq!(
        edited(tables, "doc"),
        format!("{tables}\n[workspace]\nresolver = \"2\"\nmembers = [\"doc\"]\n")
    );
    assert_eq!(
        plan(None, "tools/registry"),
        Ok(Planned::Created(
            "[workspace]\nresolver = \"2\"\nmembers = [\"tools/registry\"]\n".to_owned()
        ))
    );
}

/// Знаки структуры в комментариях и строках — текст: `#` в строке не начинает комментарий,
/// `[workspace]` и `members` в комментарии и в многострочном значении не считаются.
#[test]
fn structure_characters_in_comments_and_strings_are_text() {
    let manifest = "# [workspace]\n# members = [\"x\"]\n[package]\nname = \"p\"\n\
        description = \"a # b ] [workspace]\"\n\
        readme = \"\"\"\n[workspace]\nmembers = [\"inside\"]\n\"\"\"\n";
    let text = edited(manifest, "doc");
    assert!(text.starts_with(manifest), "{text}");
    assert!(
        text.ends_with("\n[workspace]\nmembers = [\"doc\"]\n"),
        "{text}"
    );
    let one_line = "[workspace]\nmembers = [\"a#b\", \"c]d\"] # [\"x\"]\n";
    assert_eq!(
        edited(one_line, "doc"),
        "[workspace]\nmembers = [\"a#b\", \"c]d\", \"doc\"] # [\"x\"]\n"
    );
    let literal = "[workspace]\nmembers = ['a', 'b#']\n";
    assert_eq!(
        edited(literal, "doc"),
        "[workspace]\nmembers = ['a', 'b#', \"doc\"]\n"
    );
}

/// Член, уже названный в списке, правки не требует: повторное добавление дало бы дубль.
#[test]
fn a_listed_member_needs_no_edit() {
    for manifest in [
        "[workspace]\nmembers = [\"a\", \"doc\"]\n",
        "[workspace]\nmembers = [\n    \"doc\",\n    \"a\",\n]\n",
    ] {
        assert_eq!(
            plan(Some(manifest), "doc"),
            Ok(Planned::Unchanged),
            "{manifest}"
        );
    }
}

/// Форма, которую правка не узнаёт, — отказ с причиной; ничего не пишется.
#[test]
fn an_unknown_form_is_refused_with_a_reason() {
    let cases: [(&str, &str); 7] = [
        (
            "[workspace]\nmembers = [\"a\"]\n[workspace]\nmembers = [\"b\"]\n",
            "more than once",
        ),
        ("workspace = { members = [\"a\"] }\n", "named workspace"),
        (
            "[package]\nname = \"p\"\nworkspace = \"..\"\n",
            "named workspace",
        ),
        (
            "[workspace]\nmembers = [\"a\"\n]\n",
            "list starts on a line",
        ),
        (
            "[workspace]\nmembers = [\n    \"a\",\n    \"b\"]\n",
            "ends on a line that also holds an element",
        ),
        ("[workspace]\nmembers = \"a\"\n", "not a list"),
        (
            "[workspace]\nmembers = [\"a\"]\nmembers = [\"b\"]\n",
            "more than one members key",
        ),
    ];
    for (manifest, reason) in cases {
        match plan(Some(manifest), "doc") {
            Err(error) => assert!(error.reason.contains(reason), "{manifest}: {error:?}"),
            other => panic!("форма принята: {manifest}: {other:?}"),
        }
    }
}

/// Строка, добавленная человеком после отказа, узнаётся в любой форме списка: повторный запуск
/// не отказывает снова. Имя пакета, равное члену, строкой списка не считается.
#[test]
fn a_line_added_by_hand_is_recognized_in_an_unknown_form() {
    let by_hand = "workspace = { members = [\"a\", \"doc\"] }\n";
    assert_eq!(plan(Some(by_hand), "doc"), Ok(Planned::Unchanged));
    let by_hand = "[workspace]\nmembers = [\n    \"a\",\n    \"b\", \"doc\"]\n";
    assert_eq!(plan(Some(by_hand), "doc"), Ok(Planned::Unchanged));
    let package_named_doc = "[package]\nname = \"doc\"\nworkspace = \"..\"\n";
    plan(Some(package_named_doc), "doc").expect_err("пакет с именем doc принят за участника");
}
