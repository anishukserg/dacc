//! Долг линтов как ручка ослабления (стандарт линтов портфеля, работа
//! w-lints-standard): число строк с меткой долга и корневых `#![expect(` /
//! `#![allow(` / `#![cfg_attr(` в `*.rs` не растёт. Рост — ручка и требует
//! `Dacc-Loosen`; уменьшение и равенство свободны; ручка включена, когда в
//! родителе уже есть таблица линтов clippy (рабочего пространства или члена)
//! вне каталога реестра; записи реестра (`doc/`) не считаются.

use crate::common;

use common::{Run, TempRepo};

/// Метка долга собрана из частей: строка этого файла не должна попадать в счёт.
const LABEL: &str = concat!("LINT", "-DEBT");
const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";
const ARMED: &str = "[workspace.lints.clippy]\nall = { level = \"deny\", priority = -1 }\n";
/// Линты заданы по крейтам, а не в рабочем пространстве.
const MEMBER: &str = "[package]\nname = \"a\"\n\n[lints.clippy]\nall = \"deny\"\n";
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

/// Репозиторий с базовым коммитом: манифесты `manifests` (путь, текст) и `lib` в `src/lib.rs`.
fn base(name: &str, manifests: &[(&str, &str)], lib: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    // Дерево закрепляет dacc-work 1.0.0: инструмент той же версии (ADR-2026-076).
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", "doctest_floor = \"47\"\n");
    for (path, text) in manifests {
        repo.write(path, text);
    }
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

fn message(trailer: Option<&str>) -> String {
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    format!("[CHORE](cli): долг\n\nDacc-Work: w-dec\n{extra}")
}

/// Хук commit-msg над индексом, где записаны `files` (путь, текст).
fn judged(repo: &TempRepo, files: &[(&str, &str)], trailer: Option<&str>) -> Run {
    for (path, text) in files {
        repo.write(path, text);
    }
    repo.git(&["add", "-A"]);
    let file = repo.outside("message.txt", &message(trailer));
    repo.tool(&["hook", "commit-msg", &file.to_string_lossy()])
}

const WS: [(&str, &str); 1] = [("Cargo.toml", ARMED)];

fn loosens(name: &str, manifests: &[(&str, &str)], from: &str, to: &str, knob: &str) {
    let bare = base(&format!("{name}-bare"), manifests, from);
    let refused = judged(&bare, &[("src/lib.rs", to)], None);
    assert_eq!(refused.code, 1, "{}", refused.output());
    let out = refused.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains(knob), "{out}");
    let stated = base(&format!("{name}-stated"), manifests, from);
    let allowed = judged(
        &stated,
        &[("src/lib.rs", to)],
        Some("Dacc-Loosen: осознанное решение"),
    );
    assert_eq!(allowed.code, 0, "{}", allowed.output());
}

fn free(name: &str, manifests: &[(&str, &str)], from: &str, to: &str) {
    let repo = base(name, manifests, from);
    let run = judged(&repo, &[("src/lib.rs", to)], None);
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn a_grown_debt_label_count_is_a_loosening() {
    loosens(
        "debt-grew",
        &WS,
        &lib(1, true),
        &lib(2, true),
        "lint debt grew (1 → 2)",
    );
}

#[test]
fn a_root_expect_without_the_label_is_a_loosening_too() {
    let repo = base("root-grew", &WS, &lib(1, false));
    let run = judged(&repo, &[("src/lib.rs", &lib(2, false))], None);
    assert_eq!(run.code, 1, "{}", run.output());
    let out = run.output();
    assert!(out.contains("root lint attributes grew (1 → 2)"), "{out}");
    assert!(!out.contains("lint debt grew"), "{out}");
}

/// `allow_attributes` не ловит внутренний `#![allow(`: небрежный путь вокруг clippy.
#[test]
fn a_root_allow_is_a_loosening() {
    let allow = "#![allow(clippy::unwrap_used, reason = \"r\")]\npub fn f() {}\n";
    loosens(
        "root-allow",
        &WS,
        "pub fn f() {}\n",
        allow,
        "root lint attributes grew (0 → 1)",
    );
}

#[test]
fn a_wrapped_attribute_counts_like_a_one_line_one() {
    let wrapped = format!(
        "#![cfg_attr(\n    test,\n    expect(clippy::x, reason = \"{LABEL}: 1 место на 2026-12-15\")\n)]\npub fn f() {{}}\n"
    );
    loosens(
        "wrapped",
        &WS,
        "pub fn f() {}\n",
        &wrapped,
        "root lint attributes grew (0 → 1)",
    );
}

#[test]
fn a_smaller_or_equal_count_is_free() {
    free("debt-fell", &WS, &lib(2, true), &lib(1, true));
    free("debt-same", &WS, &lib(2, true), &lib(2, true));
    free("debt-gone", &WS, &lib(2, true), "pub fn f() {}\n");
}

/// Линты по крейтам (`[lints.clippy]` в манифесте члена) включают ручку так же.
#[test]
fn lints_set_per_member_arm_the_knob() {
    let manifests = [("Cargo.toml", PLAIN), ("crates/a/Cargo.toml", MEMBER)];
    loosens(
        "member",
        &manifests,
        &lib(1, true),
        &lib(2, true),
        "lint debt grew (1 → 2)",
    );
}

/// Без таблицы линтов clippy долгу не с чем сравниваться: коммит, который заводит
/// долг, ужесточает; ненулевой счёт ручку не включает.
#[test]
fn the_knob_waits_for_a_clippy_lints_table_in_the_parent() {
    free(
        "unarmed",
        &[("Cargo.toml", PLAIN)],
        &lib(0, true),
        &lib(5, true),
    );
    free(
        "unarmed-debt",
        &[("Cargo.toml", PLAIN)],
        &lib(2, true),
        &lib(5, true),
    );
}

/// Манифест каталога реестра ручку не включает: у каждого проекта он свой.
#[test]
fn the_registry_manifest_does_not_arm_the_knob() {
    let manifests = [("Cargo.toml", PLAIN), ("doc/Cargo.toml", MEMBER)];
    free(
        "registry-manifest",
        &manifests,
        &lib(1, true),
        &lib(4, true),
    );
}

/// Запись реестра с меткой долга не считается, и счёт доходит до сравнения:
/// файл вне `doc/` тоже меняется, но число в нём не растёт.
#[test]
fn registry_records_are_not_counted() {
    let repo = base("records", &WS, &lib(1, true));
    let note = format!("//! Запись о {LABEL}.\n#![expect(clippy::x, reason = \"{LABEL}: 9\")]\n");
    let changed = format!("{}pub fn g() {{}}\n", lib(1, true));
    let run = judged(
        &repo,
        &[("doc/note.rs", &note), ("src/lib.rs", &changed)],
        None,
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Диапазонная проверка судит коммит по ревизии, а не по индексу.
#[test]
fn a_range_check_judges_a_commit_by_its_revision() {
    for (name, trailer, code) in [
        ("range-bare", None, 1),
        ("range-stated", Some("Dacc-Loosen: осознанное решение"), 0),
    ] {
        let repo = base(name, &WS, &lib(1, true));
        repo.write("src/lib.rs", &lib(2, true));
        repo.git(&["add", "-A"]);
        let file = repo.outside("message.txt", &message(trailer));
        repo.git(&["commit", "-q", "-F", &file.to_string_lossy()]);
        // Индекс уже расходится с коммитом: счёт меньше. Ответ по индексу промолчал бы.
        repo.write("src/lib.rs", &lib(0, true));
        repo.git(&["add", "-A"]);
        let run = repo.tool(&["msg-check", "--range", "HEAD~1..HEAD"]);
        assert_eq!(run.code, code, "{}", run.output());
        if trailer.is_none() {
            assert!(
                run.output().contains("lint debt grew (1 → 2)"),
                "{}",
                run.output()
            );
        }
    }
}

/// Любая запись линтов clippy в манифесте родителя включает ручку.
#[test]
fn every_form_of_the_clippy_lints_arms_the_knob() {
    let rust_only = "[package]\nname = \"a\"\n\n[lints.rust]\nunsafe_code = \"forbid\"\n";
    let forms = [
        (
            "dotted-key",
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/*\"]\n\n[workspace.lints]\nclippy.all = \"deny\"\n",
        ),
        (
            "inline-table",
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\n\n[lints]\nclippy = { all = \"deny\" }\n",
        ),
        (
            "root-key",
            "crates/a/Cargo.toml",
            "lints.clippy.all = \"deny\"\n\n[package]\nname = \"a\"\n",
        ),
        (
            "member-subtable",
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\n\n[lints.clippy.all]\nlevel = \"deny\"\n",
        ),
        (
            "indented-key",
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\n\n[lints]\n  clippy.all = \"deny\"\n",
        ),
        (
            "tab-inline-table",
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\n\n[lints]\n\tclippy = { all = \"deny\" }\n",
        ),
        (
            "indented-header",
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\n\n  [lints.clippy]\nall = \"deny\"\n",
        ),
        (
            "spaced-header",
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\n\n[ lints . clippy ]\nall = \"deny\"\n",
        ),
        (
            "spaced-workspace-header",
            "Cargo.toml",
            "[workspace]\nmembers = []\n\n[ workspace . lints . clippy ]\nall = \"deny\"\n",
        ),
        (
            "quoted-key",
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\n\n[lints]\n\"clippy\".all = \"deny\"\n",
        ),
        (
            "single-quoted-key",
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\n\n[lints]\n'clippy' = { all = \"deny\" }\n",
        ),
    ];
    for (name, path, text) in forms {
        let manifests = [("Cargo.toml", PLAIN), (path, text)];
        loosens(
            name,
            &manifests,
            &lib(1, true),
            &lib(2, true),
            "lint debt grew (1 → 2)",
        );
    }
    // Только линты rustc: clippy не заведён, долгу не с чем сравниваться.
    let ws = "[workspace.lints.rust]\nunsafe_code = \"forbid\"\n";
    for (name, manifest) in [("rust-member", rust_only), ("rust-workspace", ws)] {
        let manifests = [("Cargo.toml", PLAIN), ("crates/a/Cargo.toml", manifest)];
        free(name, &manifests, &lib(1, true), &lib(4, true));
    }
    free(
        "rust-root",
        &[("Cargo.toml", ws)],
        &lib(1, true),
        &lib(4, true),
    );
    // Похожие строки, которые линтами clippy не являются.
    let lookalikes = [
        ("rust-dotted", "[lints]\nrust.unsafe_code = \"forbid\"\n"),
        (
            "indented-rust",
            "  [lints.rust]\nunsafe_code = \"forbid\"\n",
        ),
        ("clippy-utils", "[dependencies]\nclippy-utils = \"1\"\n"),
        ("clippy-lints", "[dependencies]\nclippy_lints = \"1\"\n"),
        ("clippyx", "[lints.clippyx]\nall = \"deny\"\n"),
    ];
    for (name, body) in lookalikes {
        let text = format!("[package]\nname = \"a\"\n\n{body}");
        let manifests = [("Cargo.toml", PLAIN), ("crates/a/Cargo.toml", &text)];
        free(name, &manifests, &lib(1, true), &lib(4, true));
    }
}
