//! Долг линтов как ручка ослабления (стандарт линтов портфеля, работа
//! w-lints-standard): число строк с меткой долга и корневых `#![expect(` /
//! `#![cfg_attr(` в `*.rs` не растёт. Рост — ручка и требует `Dacc-Loosen`;
//! уменьшение и равенство свободны; ручка включена, когда в родителе уже есть
//! `[workspace.lints.clippy]`; записи реестра (`doc/`) не считаются.

mod common;

use common::{Run, TempRepo};

/// Метка долга собрана из частей: строка этого файла не должна попадать в счёт.
const LABEL: &str = concat!("LINT", "-DEBT");
const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";
const ARMED: &str = "[workspace.lints.clippy]\nall = { level = \"deny\", priority = -1 }\n";
const PLAIN: &str = "[workspace]\nmembers = [\"crates/*\"]\n";

/// `count` корневых исключений; с меткой долга или с другой причиной.
fn lib(count: usize, labelled: bool) -> String {
    let reason = if labelled {
        format!("{LABEL}: 3 места на 2026-12-15")
    } else {
        "причина без метки".to_owned()
    };
    let mut lines = Vec::new();
    for index in 0..count {
        lines.push(format!(
            "#![expect(clippy::lint_{index}, reason = \"{reason}\")]\n"
        ));
    }
    let mut text = lines.concat();
    text.push_str("pub fn f() {}\n");
    text
}

/// Репозиторий с базовым коммитом: манифест `manifest` и `lib` в `src/lib.rs`.
fn base(name: &str, manifest: &str, lib: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    // Дерево закрепляет dacc-work 1.0.0: инструмент той же версии (ADR-2026-076).
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", "doctest_floor = \"47\"\n");
    repo.write("Cargo.toml", manifest);
    repo.write("src/lib.rs", lib);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    repo
}

/// Хук commit-msg над индексом, где `path` заменён на `text`.
fn judged(repo: &TempRepo, path: &str, text: &str, trailer: Option<&str>) -> Run {
    repo.write(path, text);
    repo.git(&["add", "-A"]);
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let message = repo.outside(
        "message.txt",
        &format!("[CHORE](cli): долг\n\nDacc-Work: w-dec\n{extra}"),
    );
    repo.tool(&["hook", "commit-msg", &message.to_string_lossy()])
}

fn loosens(name: &str, from: &str, to: &str, knob: &str) {
    let bare = base(&format!("{name}-bare"), ARMED, from);
    let refused = judged(&bare, "src/lib.rs", to, None);
    assert_eq!(refused.code, 1, "{}", refused.output());
    let out = refused.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains(knob), "{out}");
    let repo = base(&format!("{name}-stated"), ARMED, from);
    let run = judged(
        &repo,
        "src/lib.rs",
        to,
        Some("Dacc-Loosen: осознанное решение"),
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

fn free(name: &str, manifest: &str, from: &str, to: &str) {
    let repo = base(name, manifest, from);
    let run = judged(&repo, "src/lib.rs", to, None);
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn a_grown_debt_label_count_is_a_loosening() {
    loosens(
        "debt-grew",
        &lib(1, true),
        &lib(2, true),
        "lint debt grew (1 → 2)",
    );
}

#[test]
fn a_root_expect_without_the_label_is_a_loosening_too() {
    let repo = base("root-grew", ARMED, &lib(1, false));
    let run = judged(&repo, "src/lib.rs", &lib(2, false), None);
    assert_eq!(run.code, 1, "{}", run.output());
    let out = run.output();
    assert!(out.contains("root expects grew (1 → 2)"), "{out}");
    assert!(!out.contains("lint debt grew"), "{out}");
}

#[test]
fn a_wrapped_attribute_counts_like_a_one_line_one() {
    let wrapped = format!(
        "#![cfg_attr(\n    test,\n    expect(clippy::x, reason = \"{LABEL}: 1 место на 2026-12-15\")\n)]\npub fn f() {{}}\n"
    );
    loosens(
        "wrapped",
        "pub fn f() {}\n",
        &wrapped,
        "root expects grew (0 → 1)",
    );
}

#[test]
fn a_smaller_or_equal_count_is_free() {
    free("debt-fell", ARMED, &lib(2, true), &lib(1, true));
    free("debt-same", ARMED, &lib(2, true), &lib(2, true));
    free("debt-gone", ARMED, &lib(2, true), "pub fn f() {}\n");
}

/// До введения раздела линтов долгу не с чем сравниваться: коммит, который
/// заводит долг, ужесточает.
#[test]
fn the_knob_waits_for_the_lints_section_in_the_parent() {
    free("unarmed", PLAIN, &lib(0, true), &lib(5, true));
}

/// Записи реестра пишут о долге прозой: они не считаются.
#[test]
fn registry_records_are_not_counted() {
    let repo = base("records", ARMED, &lib(1, true));
    let note = format!("//! Запись о {LABEL}.\n");
    let run = judged(&repo, "doc/note.rs", &note, None);
    assert_eq!(run.code, 0, "{}", run.output());
}
