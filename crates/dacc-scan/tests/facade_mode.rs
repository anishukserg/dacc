//! Режим фасада (решение 76, работа w-registry-one-include): реестр с единственной зависимостью
//! от `dacc` собирается, потому что порождённый текст называет слои через
//! `::dacc::__layers::<слой>`. Прямой `dacc_scan::emit_registry` остаётся прямым и не
//! переписывает ничего.
//!
//! Что собирается, доказывает образец `examples/frozen-facade`: он член рабочего пространства.
//! Здесь — что порождено: все шаблоны назвали только слои из таблицы, перепись меняет одни
//! имена, проза цела.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 10 мест на 2026-12-15")]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 1 место на 2026-12-15")]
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
use proc_macro2::{Spacing, TokenStream, TokenTree};
use std::fs;
use std::path::{Path, PathBuf};

#[path = "support/registry_build.rs"]
mod registry_build;
use registry_build::{fixture, line, rule, HEADER};

const GROUP: &str = "dacc-scan-facade-mode";

/// Что порождает точка входа в режиме `facade` (`true`) или прямом, и куда: порождённые файлы.
fn emit(registry: &Path, src: &[&Path], facade: bool, out: &Path) -> Vec<(String, String)> {
    let _ = fs::remove_dir_all(out);
    fs::create_dir_all(out).expect("каталог выхода");
    if facade {
        emit_registry_facade(registry, src, out).expect("скан фасада");
        anchors::emit_markup_facade(registry, src, out).expect("разметка фасада");
    } else {
        emit_registry(registry, src, out).expect("скан");
        anchors::emit_markup(registry, src, out).expect("разметка");
    }
    let mut files: Vec<(String, String)> = fs::read_dir(out)
        .expect("каталог выхода читается")
        .map(|entry| {
            let path = entry.expect("запись").path();
            (
                path.file_name()
                    .expect("имя")
                    .to_string_lossy()
                    .into_owned(),
                fs::read_to_string(&path).expect("файл читается"),
            )
        })
        .collect();
    files.sort();
    files
}

fn frozen_registry() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/frozen-registry")
}

fn out_dir(tag: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(GROUP)
        .join(format!("{tag}-{}", std::process::id()))
}

/// Плоский ряд знаков текста без литералов и комментариев: идентификаторы и знаки, скобки — как
/// знаки. Литерал в ряд не входит, поэтому проза в нём не ищется.
fn atoms(stream: TokenStream, out: &mut Vec<String>) {
    for token in stream {
        match token {
            TokenTree::Group(group) => {
                out.push("(".to_owned());
                atoms(group.stream(), out);
                out.push(")".to_owned());
            }
            TokenTree::Ident(ident) => out.push(ident.to_string()),
            TokenTree::Punct(punct) => out.push(if punct.spacing() == Spacing::Joint {
                format!("{}~", punct.as_char())
            } else {
                punct.as_char().to_string()
            }),
            TokenTree::Literal(_) => out.push("\"\"".to_owned()),
        }
    }
}

/// Имена крейтов `dacc_*`, которыми путь в тексте начинается, — то, что режим фасада обязан был
/// переписать. Путь через `__layers::dacc_core` не начинается этим именем: перед ним `::` после имени.
fn paths_started_by_a_dacc_crate(text: &str) -> Vec<String> {
    let stream = text
        .parse::<TokenStream>()
        .expect("порождённый текст лексируется");
    let mut atoms_out = Vec::new();
    atoms(stream, &mut atoms_out);
    let colons = |at: usize| {
        atoms_out.get(at).is_some_and(|a| a == ":~")
            && atoms_out.get(at + 1).is_some_and(|a| a == ":")
    };
    let mut found = Vec::new();
    for (at, atom) in atoms_out.iter().enumerate() {
        if !atom.starts_with("dacc_") || !colons(at + 1) {
            continue;
        }
        let continues = at >= 3
            && colons(at - 2)
            && atoms_out[at - 3]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '>');
        if !continues {
            found.push(atom.clone());
        }
    }
    found
}

/// Прямой режим оставляет прежние имена: в `adr.rs` и `plan.rs` — `dacc_core::` и `dacc_work::`,
/// пути к фасаду нет нигде.
#[test]
fn the_direct_mode_keeps_the_layer_names() {
    let registry = frozen_registry();
    let files = emit(&registry, &[registry.as_path()], false, &out_dir("direct"));
    let all: String = files.iter().map(|(_, text)| text.as_str()).collect();
    for name in [
        "dacc_core::AdrRef",
        "dacc_work::WorkItem",
        "::dacc_knowledge::DocStatus",
    ] {
        assert!(all.contains(name), "прямой режим потерял {name}");
    }
    assert!(
        !all.contains("__layers"),
        "прямой режим переписал имена слоёв"
    );
    assert!(!all.contains("::dacc::"), "прямой режим назвал фасад");
}

/// Режим фасада: ни один порождённый файл не начинает путь именем слоя, а имена идут через `__layers`.
#[test]
fn the_facade_mode_leaves_no_layer_path_unrewritten() {
    let registry = frozen_registry();
    let files = emit(&registry, &[registry.as_path()], true, &out_dir("facade"));
    let mut named = 0;
    for (name, text) in &files {
        let left = paths_started_by_a_dacc_crate(text);
        assert!(left.is_empty(), "{name}: пути названы прямо: {left:?}");
        named += text.matches("::dacc::__layers::dacc_").count();
    }
    assert!(
        named > 50,
        "в порождённом коде слои названы {named} раз: перепись не сработала"
    );
}

/// Перепись меняет одни имена: убрать путь к фасаду и ведущее `::` — и текст равен прямому.
#[test]
fn the_rewrite_changes_only_the_layer_names() {
    let registry = frozen_registry();
    let direct = emit(
        &registry,
        &[registry.as_path()],
        false,
        &out_dir("same-direct"),
    );
    let facade = emit(
        &registry,
        &[registry.as_path()],
        true,
        &out_dir("same-facade"),
    );
    let plain = |text: &str| {
        text.replace("::dacc::__layers::", "")
            .replace("::dacc_", "dacc_")
    };
    assert_eq!(
        direct.iter().map(|(name, _)| name).collect::<Vec<_>>(),
        facade.iter().map(|(name, _)| name).collect::<Vec<_>>(),
        "режимы порождают разный набор файлов"
    );
    for ((name, direct_text), (_, facade_text)) in direct.iter().zip(&facade) {
        assert_eq!(plain(direct_text), plain(facade_text), "{name}");
    }
}

/// Шаблоны графа — отдельные от записей: каждая проверка названа слоем из таблицы. Член снимка
/// с именем слоя (`dacc-core`) — константа и модуль, а не путь: его перепись не трогает, как и
/// прозу причины запрета, где названы слои.
#[test]
fn the_graph_templates_name_only_listed_layers_and_the_prose_is_kept() {
    const REASON: &str = "dacc_core::Foo must not reach dacc_work::Bar";
    let members = [
        line("dacc-core", "crates/dacc-core", "workspace", "no", ""),
        line(
            "dacc-work",
            "crates/dacc-work",
            "workspace",
            "no",
            "dacc-core:normal",
        ),
        line(
            "app",
            "crates/app",
            "own",
            "yes",
            "dacc-work:normal,dacc-core:build",
        ),
    ];
    let snapshot = format!("{HEADER}{}", members.concat());
    let rules = [
        (
            "r-acyclic.rs",
            rule("r-acyclic", "dacc_rules::Measure::Acyclic { kinds: &[] }", &[]),
        ),
        (
            "r-ban.rs",
            rule(
                "r-ban",
                &format!(
                    "dacc_rules::Measure::BannedEdges {{ from: \"app\", to: \"dacc-core\", kinds: &[\"build\"], reason: {REASON:?} }}"
                ),
                &[],
            ),
        ),
        (
            "r-scripts.rs",
            rule("r-scripts", "dacc_rules::Measure::BuildScripts { allowed: &[\"app\"] }", &[]),
        ),
        (
            "r-lints.rs",
            rule("r-lints", "dacc_rules::Measure::LintsInherited", &[("crates/app/Cargo.toml", 1)]),
        ),
    ];
    let root = fixture(GROUP, "graph", Some(&snapshot), &rules);
    let registry = root.join("registry");
    let out = out_dir("graph-out");
    let facade = emit(&registry, &[], true, &out);
    let plan = &facade
        .iter()
        .find(|(name, _)| name == "plan.rs")
        .expect("plan.rs")
        .1;
    for template in [
        "graph_is_acyclic",
        "edge_not_banned",
        "build_script_allowed",
        "lints_inherited_or_known",
    ] {
        assert!(
            plan.contains(&format!("::dacc::__layers::dacc_work::{template}")),
            "нет проверки {template}"
        );
    }
    for (name, text) in &facade {
        let left = paths_started_by_a_dacc_crate(text);
        assert!(left.is_empty(), "{name}: пути названы прямо: {left:?}");
    }
    // Проза причины в строковом литерале цела, и константа члена осталась константой.
    assert!(plan.contains(REASON), "проза причины изменена");
    let workspace = &facade
        .iter()
        .find(|(name, _)| name == "workspace.rs")
        .expect("workspace.rs")
        .1;
    assert!(
        workspace.contains("pub const dacc_core: MemberRef"),
        "{workspace}"
    );
    assert!(
        !workspace.contains("__layers::dacc_core: MemberRef"),
        "{workspace}"
    );
}

/// Пустой реестр порождается в обоих режимах: переписывать нечего, `dacc-registry.rs` есть.
#[test]
fn an_empty_registry_is_emitted_in_both_modes() {
    let root = fixture(GROUP, "empty", None, &[]);
    let registry = root.join("registry");
    for (facade, tag) in [(false, "empty-direct-out"), (true, "empty-facade-out")] {
        let files = emit(&registry, &[], facade, &out_dir(tag));
        assert!(files.iter().any(|(name, _)| name == "dacc-registry.rs"));
    }
}
