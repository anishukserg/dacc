use super::*;

fn record(to: &str) -> UpgradeRecord {
    let text = format!(
        "dacc_work::upgrade!(\"u-x\",\n    from: NonEmptyStr::new(\"0.0.1\"),\n    to: NonEmptyStr::new(\"{to}\"),\n    subject: NonEmptyStr::new(\"s\"),\n    how: NonEmptyStr::new(\"h\"),\n);"
    );
    UpgradeRecord::parse(&text, "u-x.rs").expect("запись разобрана")
}

fn marked(versions: &[&str]) -> Vec<Block> {
    let text: String = versions
        .iter()
        .map(|version| format!("{OPEN_PREFIX}{version}{OPEN_SUFFIX}\n{CLOSE}\n"))
        .collect();
    blocks(&text).expect("метки разобраны")
}

/// Строка ровно в 80 знаков умещается, на 81-м слово уходит на строку с
/// отступом; слово длиннее строки остаётся целым на своей строке.
#[test]
fn an_item_breaks_the_line_after_the_80th_column() {
    let fits = "a".repeat(80 - "- `s`: ".len());
    assert_eq!(item("s", &fits), format!("- `s`: {fits}\n"));
    let over = format!("{fits} b");
    assert_eq!(item("s", &over), format!("- `s`: {fits}\n  b\n"));
    let long = "x".repeat(120);
    assert_eq!(
        item("s", &format!("a {long} b")),
        format!("- `s`: a\n  {long}\n  b\n")
    );
}

/// Длина считается в знаках, а не в байтах, и цепочки пробелов сжимаются.
#[test]
fn width_counts_characters_and_whitespace_collapses() {
    let word = "я".repeat(30);
    let text = item("s", &format!("{word}   {word}\n{word}"));
    assert_eq!(text, format!("- `s`: {word} {word}\n  {word}\n"));
}

/// Блоки читаются по порядку, границы — строки между метками.
#[test]
fn blocks_are_read_in_order_with_their_bounds() {
    let text = format!("# T\n{OPEN_PREFIX}1.1.0{OPEN_SUFFIX}\nold\n{CLOSE}\nprose\n{OPEN_PREFIX}1.0.0{OPEN_SUFFIX}\n{CLOSE}");
    let found = blocks(&text).expect("метки разобраны");
    let shown: Vec<(&str, &str)> = found
        .iter()
        .map(|block| (block.version.as_str(), &text[block.start..block.end]))
        .collect();
    assert_eq!(shown, [("1.1.0", "old\n"), ("1.0.0", "")]);
}

/// Негодные метки называют строку.
#[test]
fn broken_markers_name_their_line() {
    let cases = [
        (
            format!("a\n{OPEN_PREFIX}1.0.0{OPEN_SUFFIX}\n"),
            "line 2: the block of 1.0.0 is never closed",
        ),
        (
            format!("{CLOSE}\n"),
            "line 1: a closing marker with no opening one",
        ),
        (
            format!("{OPEN_PREFIX}1.0.0{OPEN_SUFFIX}\n{OPEN_PREFIX}1.1.0{OPEN_SUFFIX}\n"),
            "line 2: the block of 1.1.0 opens inside the block of 1.0.0 (line 1)",
        ),
        (
            format!("{OPEN_PREFIX}1.0.0{OPEN_SUFFIX}\n{CLOSE}\n{OPEN_PREFIX}1.0.0{OPEN_SUFFIX}\n"),
            "line 3: a second block for 1.0.0",
        ),
        (
            "<!-- dacc:upgrade-notes -->\n".to_owned(),
            "line 1: a malformed opening marker",
        ),
        (
            "<!-- /dacc:upgrade-notes 1.0.0 -->\n".to_owned(),
            "line 1: a malformed closing marker",
        ),
    ];
    for (text, expected) in cases {
        let error = blocks(&text).err().expect("негодные метки");
        assert!(error.starts_with(expected), "{error}");
    }
}

/// Метка в середине строки или с отступом метка не считается.
#[test]
fn a_marker_must_start_the_line() {
    let text = format!("  {OPEN_PREFIX}1.0.0{OPEN_SUFFIX}\ntext {CLOSE}\n");
    assert_eq!(blocks(&text).map(|found| found.len()), Ok(0));
}

/// Выпуск новее самого старого блока обязан иметь свой; старше — история.
#[test]
fn only_releases_from_the_oldest_block_on_need_a_block() {
    let found = marked(&["1.1.0", "1.0.0"]);
    let records = [record("0.6.0"), record("1.0.0"), record("1.1.0")];
    assert_eq!(require_blocks(&records, &found), Ok(()));
    let records = [record("1.0.0"), record("1.0.5"), record("1.2.0")];
    let (refusal, text) = require_blocks(&records, &found).expect_err("нужен блок 1.0.5");
    assert_eq!(refusal, code::CHANGELOG_BLOCK);
    assert!(
        text.contains("no block for 1.0.5 (1 upgrade! records"),
        "{text}"
    );
    assert_eq!(require_blocks(&[record("1.2.0")], &[]), Ok(()));
}

/// Без содержимого блоков остаются проза и метки: тексты, различающиеся только
/// содержимым блока, равны, различающиеся прозой или меткой — нет; файл с
/// метками, которые не разобрать, не равен ничему.
#[test]
fn without_blocks_keeps_prose_and_markers() {
    let wrap = |inner: &str, tail: &str| {
        format!("p\n{OPEN_PREFIX}1.0.0{OPEN_SUFFIX}\n{inner}{CLOSE}\n{tail}")
    };
    let bare = Some(wrap("", "q\n"));
    assert_eq!(without_blocks(&wrap("- x\n", "q\n")), bare);
    assert_eq!(without_blocks(&wrap("- y\n- z\n", "q\n")), bare);
    assert_ne!(without_blocks(&wrap("- x\n", "r\n")), bare);
    let renamed = wrap("- x\n", "q\n").replace("1.0.0", "1.0.1");
    assert_ne!(without_blocks(&renamed), bare);
    assert_eq!(without_blocks(&format!("{CLOSE}\n")), None);
    assert_eq!(
        without_blocks(&format!("{OPEN_PREFIX}1.0.0{OPEN_SUFFIX}\n")),
        None
    );
    // Нет меток — текст как есть.
    assert_eq!(without_blocks("p\nq\n").as_deref(), Some("p\nq\n"));
}

/// Версии блоков идут в порядке файла.
#[test]
fn versions_follow_the_order_of_the_file() {
    let text: String = ["1.1.0", "1.0.0"]
        .iter()
        .map(|version| format!("{OPEN_PREFIX}{version}{OPEN_SUFFIX}\n{CLOSE}\n"))
        .collect();
    assert_eq!(
        versions(&text),
        Some(vec!["1.1.0".to_owned(), "1.0.0".to_owned()])
    );
    assert_eq!(versions(&format!("{CLOSE}\n")), None);
}
