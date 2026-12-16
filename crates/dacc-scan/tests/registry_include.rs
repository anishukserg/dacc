//! Одна строка include на реестр (решение 76, работа w-registry-one-include): `emit_registry`
//! пишет `dacc-registry.rs`, который подключает все порождённые файлы. Новый порождаемый файл
//! входит в него сам, а `lib.rs` проекта остаётся одной строкой.
//!
//! Тест сверяет `dacc-registry.rs` с настоящим перечнем файлов `OUT_DIR`, а не с перечнем,
//! записанным здесь: забытый скану новый файл краснит тест.
#![expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 8 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_scan::{anchors, emit_registry, emit_registry_facade};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const REGISTRY_FILE: &str = "dacc-registry.rs";

const ACTIVE: &str = "dacc_knowledge::adr!(status: DocStatus::Active,);";

/// Реестр с каталогами записей и одним решением, исходник с разметкой и каталог выхода. Выход и
/// исходники лежат рядом с реестром, а не в нём: скан обхода читает все `.rs` каталога реестра.
struct Fixture {
    root: PathBuf,
    src: PathBuf,
    out: PathBuf,
}

fn fixture(tag: &str) -> Fixture {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-include")
        .join(format!("{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let root = base.join("registry");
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
    ] {
        fs::create_dir_all(root.join(dir)).expect("каталог создан");
    }
    fs::create_dir_all(base.join("src")).expect("каталог исходников создан");
    fs::create_dir_all(base.join("out")).expect("каталог выхода создан");
    fs::write(root.join("adr/adr-direct-plan.rs"), ACTIVE).expect("решение записано");
    fs::write(
        base.join("src/code.rs"),
        "#[dacc_derive::doc_anchor(id = \"first-anchor\")]\npub struct First;\n\n\
         #[dacc_derive::governed_by(\"adr-direct-plan\")]\npub struct Governed;\n",
    )
    .expect("исходник записан");
    Fixture {
        src: base.join("src"),
        out: base.join("out"),
        root,
    }
}

/// Файлы `.rs` каталога выхода, кроме самого `dacc-registry.rs`.
fn generated(out: &Path) -> BTreeSet<String> {
    fs::read_dir(out)
        .expect("каталог выхода читается")
        .map(|entry| {
            entry
                .expect("запись каталога")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.ends_with(".rs") && name != REGISTRY_FILE)
        .collect()
}

/// Имена, которые подключает `dacc-registry.rs`: строки точной формы `include!`. Любая другая
/// строка, кроме комментария и пустой, — отказ: файл не прячет в себе ничего, кроме подключений.
fn included(out: &Path) -> Result<BTreeSet<String>, String> {
    let text = fs::read_to_string(out.join(REGISTRY_FILE))
        .map_err(|error| format!("dacc-registry.rs не прочитан: {error}"))?;
    let mut names = BTreeSet::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with("//") && !l.is_empty())
    {
        let name = line
            .strip_prefix("include!(concat!(env!(\"OUT_DIR\"), \"/")
            .and_then(|rest| rest.strip_suffix("\"));"))
            .ok_or_else(|| format!("строка не подключение порождённого файла: {line}"))?;
        if !names.insert(name.to_owned()) {
            return Err(format!("{name} подключён дважды"));
        }
    }
    Ok(names)
}

/// Один `emit_registry`: в `dacc-registry.rs` каждый порождённый файл, и никакого лишнего.
#[test]
fn the_registry_file_includes_every_generated_file_of_one_emit_registry() {
    let f = fixture("registry-only");
    emit_registry(&f.root, &[f.src.as_path()], &f.out).expect("скан");
    let files = generated(&f.out);
    assert_eq!(
        included(&f.out).as_ref(),
        Ok(&files),
        "dacc-registry.rs и перечень OUT_DIR разошлись"
    );
    for name in [
        "adr.rs",
        "rfc.rs",
        "derived.rs",
        "plan.rs",
        "journal.rs",
        "commit.rs",
        "workspace.rs",
        "debt.rs",
        "anchors.rs",
        "governed.rs",
    ] {
        assert!(files.contains(name), "{name} не порождён: {files:?}");
    }
}

/// `emit_registry` плюс `emit_markup`: тот же перечень, а разметка — настоящая, не умолчание.
#[test]
fn the_registry_file_includes_every_generated_file_after_registry_and_markup() {
    let f = fixture("registry-markup");
    emit_registry(&f.root, &[f.src.as_path()], &f.out).expect("скан");
    anchors::emit_markup(&f.root, &[f.src.as_path()], &f.out).expect("разметка");
    assert_eq!(included(&f.out), Ok(generated(&f.out)));
    let anchors_rs = fs::read_to_string(f.out.join("anchors.rs")).expect("anchors.rs");
    assert!(anchors_rs.contains("first_anchor"), "{anchors_rs}");
    let governed = fs::read_to_string(f.out.join("governed.rs")).expect("governed.rs");
    assert!(governed.contains("adr_direct_plan"), "{governed}");
}

/// Без `emit_markup` разметки нет: умолчание — пустые модули, а не отсутствующие.
#[test]
fn without_the_markup_call_the_defaults_are_empty_modules() {
    let f = fixture("defaults");
    emit_registry(&f.root, &[f.src.as_path()], &f.out).expect("скан");
    let anchors_rs = fs::read_to_string(f.out.join("anchors.rs")).expect("anchors.rs");
    assert!(anchors_rs.contains("pub mod anchor {"), "{anchors_rs}");
    assert!(!anchors_rs.contains("first_anchor"), "{anchors_rs}");
    let governed = fs::read_to_string(f.out.join("governed.rs")).expect("governed.rs");
    assert!(
        governed.contains("pub const GOVERNED: &[(&str, AdrRef)] = &["),
        "{governed}"
    );
    assert!(!governed.contains("adr_direct_plan"), "{governed}");
}

/// Порядок вызовов не важен: `emit_markup`, вызванный раньше, не теряет разметку под умолчанием
/// `emit_registry`. Прежние build.rs звали их в любом порядке.
#[test]
fn the_markup_written_first_is_not_replaced_by_the_defaults() {
    let f = fixture("markup-first");
    anchors::emit_markup(&f.root, &[f.src.as_path()], &f.out).expect("разметка");
    emit_registry(&f.root, &[f.src.as_path()], &f.out).expect("скан");
    assert_eq!(included(&f.out), Ok(generated(&f.out)));
    let anchors_rs = fs::read_to_string(f.out.join("anchors.rs")).expect("anchors.rs");
    assert!(anchors_rs.contains("first_anchor"), "{anchors_rs}");
    let governed = fs::read_to_string(f.out.join("governed.rs")).expect("governed.rs");
    assert!(governed.contains("adr_direct_plan"), "{governed}");
}

/// Прежний `emit_anchors` вместо `emit_markup`: его `anchors.rs` тоже переживает умолчание.
#[test]
fn the_anchors_written_by_emit_anchors_are_not_replaced_by_the_defaults() {
    let f = fixture("anchors-first");
    dacc_scan::emit_anchors(&[f.src.as_path()], &f.out).expect("якоря");
    emit_registry(&f.root, &[f.src.as_path()], &f.out).expect("скан");
    assert_eq!(included(&f.out), Ok(generated(&f.out)));
    let anchors_rs = fs::read_to_string(f.out.join("anchors.rs")).expect("anchors.rs");
    assert!(anchors_rs.contains("first_anchor"), "{anchors_rs}");
}

/// Метка, по которой `emit_registry` узнаёт своё умолчание.
const DEFAULT_LABEL: &str = "// dacc: markup default";

/// Файл разметки, который проект записал сам, `emit_registry` не затирает: так писал
/// `examples/demo-doc/build.rs` (`fs::write` с `emit_anchor_refs`) до `emit_registry`, а
/// `emit_registry` этих файлов раньше не касался. Файл остаётся как есть и входит в
/// `dacc-registry.rs`, в прямом режиме и в режиме фасада.
#[test]
fn a_markup_file_written_by_the_project_itself_is_kept_and_included() {
    for facade in [false, true] {
        let f = fixture(&format!("own-markup-{facade}"));
        let anchors = dacc_scan::scan_anchors(&[f.src.as_path()]).expect("якоря");
        let own_anchors = dacc_scan::emit_anchor_refs(&anchors);
        let own_governed = "// governed by hand\n#[allow(unused_imports)]\npub mod governed {\n    pub const GOVERNED: &[(&str, ())] = &[];\n}\n";
        fs::write(f.out.join("anchors.rs"), &own_anchors).expect("свой anchors.rs");
        fs::write(f.out.join("governed.rs"), own_governed).expect("свой governed.rs");
        if facade {
            emit_registry_facade(&f.root, &[f.src.as_path()], &f.out).expect("скан");
        } else {
            emit_registry(&f.root, &[f.src.as_path()], &f.out).expect("скан");
        }
        assert_eq!(
            fs::read_to_string(f.out.join("anchors.rs")).expect("anchors.rs"),
            own_anchors,
            "facade={facade}: умолчание затёрло anchors.rs проекта"
        );
        assert_eq!(
            fs::read_to_string(f.out.join("governed.rs")).expect("governed.rs"),
            own_governed,
            "facade={facade}: умолчание затёрло governed.rs проекта"
        );
        let names = included(&f.out);
        assert!(
            names
                .as_ref()
                .is_ok_and(|n| n.contains("anchors.rs") && n.contains("governed.rs")),
            "{names:?}"
        );
        assert_eq!(names, Ok(generated(&f.out)));
    }
}

/// Умолчание несёт метку первой строкой, а настоящая разметка — нет: по метке `emit_registry`
/// отличает своё от чужого, и десять прежних файлов остаются побайтно теми же.
#[test]
fn only_the_default_carries_the_label() {
    let f = fixture("label");
    emit_registry(&f.root, &[f.src.as_path()], &f.out).expect("скан");
    for name in ["anchors.rs", "governed.rs"] {
        let text = fs::read_to_string(f.out.join(name)).expect(name);
        assert_eq!(text.lines().next(), Some(DEFAULT_LABEL), "{name}: {text}");
    }
    anchors::emit_markup(&f.root, &[f.src.as_path()], &f.out).expect("разметка");
    for name in ["anchors.rs", "governed.rs"] {
        let text = fs::read_to_string(f.out.join(name)).expect(name);
        assert!(
            !text.contains(DEFAULT_LABEL),
            "{name}: настоящая разметка с меткой: {text}"
        );
    }
}

/// Умолчание прежнего запуска в другом режиме имён заменяется: оно несёт метку, а имена слоёв в
/// нём — прямые или через фасад по режиму запуска.
#[test]
fn a_default_of_an_earlier_run_in_the_other_mode_is_replaced() {
    let f = fixture("mode-switch");
    emit_registry(&f.root, &[f.src.as_path()], &f.out).expect("прямой скан");
    let direct = fs::read_to_string(f.out.join("anchors.rs")).expect("anchors.rs");
    assert!(
        direct.contains("use dacc_core::AnchorId;") && !direct.contains("__layers"),
        "{direct}"
    );
    emit_registry_facade(&f.root, &[f.src.as_path()], &f.out).expect("скан фасада");
    let facade = fs::read_to_string(f.out.join("anchors.rs")).expect("anchors.rs");
    assert!(
        facade.contains("use ::dacc::__layers::dacc_core::AnchorId;"),
        "{facade}"
    );
    emit_registry(&f.root, &[f.src.as_path()], &f.out).expect("прямой скан");
    let back = fs::read_to_string(f.out.join("anchors.rs")).expect("anchors.rs");
    assert_eq!(back, direct);
}

/// Режим фасада пишет тот же перечень файлов и ту же одну строку на файл.
#[test]
fn the_facade_mode_writes_the_same_registry_file() {
    let f = fixture("facade");
    emit_registry_facade(&f.root, &[f.src.as_path()], &f.out).expect("скан");
    anchors::emit_markup_facade(&f.root, &[f.src.as_path()], &f.out).expect("разметка");
    assert_eq!(included(&f.out), Ok(generated(&f.out)));

    let direct = fixture("facade-direct");
    emit_registry(&direct.root, &[direct.src.as_path()], &direct.out).expect("скан");
    anchors::emit_markup(&direct.root, &[direct.src.as_path()], &direct.out).expect("разметка");
    assert_eq!(
        fs::read_to_string(f.out.join(REGISTRY_FILE)).expect("файл фасада"),
        fs::read_to_string(direct.out.join(REGISTRY_FILE)).expect("файл прямого режима"),
        "перечень подключений не зависит от режима"
    );
}

/// Новый порождаемый файл, записанный мимо перечня, краснит сверку: перечень — настоящий.
#[test]
fn a_generated_file_missing_from_the_registry_file_is_seen_by_the_comparison() {
    let f = fixture("forgotten");
    emit_registry(&f.root, &[f.src.as_path()], &f.out).expect("скан");
    fs::write(f.out.join("extra.rs"), "// новый файл\n").expect("лишний файл");
    let listed = included(&f.out);
    assert!(listed.is_ok(), "{listed:?}");
    assert_ne!(listed, Ok(generated(&f.out)));
}
