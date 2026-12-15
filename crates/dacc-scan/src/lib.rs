//! The decision-registry scan and the generation of the constants module.
//!
//! The key mechanism: a reference between documents is a path to a constant, not
//! a number. The constants are generated here, from the registry text, so removing
//! a document makes a reference to it fail to resolve — an ordinary compiler error.
//!
//! It works on file TEXT, not on the compiled crate, so there is no cycle of "the
//! registry generates the constants it itself uses". The cost of parsing text is a
//! second source of truth: the scan classifies a record by tokens, and the compiler
//! computes its value. The generated code therefore checks one against the other
//! with constant assertions, and a mismatch becomes a compile error instead of a
//! silently wrong constants module.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 29 мест на 2026-12-15"
)]
#![expect(clippy::as_conversions, reason = "LINT-DEBT: 6 мест на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::assert_is_empty, reason = "LINT-DEBT: 7 мест на 2026-12-15")
)]
#![cfg_attr(
    test,
    expect(
        clippy::assertions_on_result_states,
        reason = "LINT-DEBT: 8 мест на 2026-12-15"
    )
)]
#![expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::cast_possible_truncation,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")
)]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 17 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 68 мест на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 9 мест на 2026-12-15"
)]
#![expect(clippy::map_err_ignore, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(
    clippy::missing_errors_doc,
    reason = "LINT-DEBT: 14 мест на 2026-12-15"
)]
#![expect(
    clippy::must_use_candidate,
    reason = "LINT-DEBT: 16 мест на 2026-12-15"
)]
#![expect(clippy::print_stdout, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::renamed_function_params,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(
    clippy::semicolon_if_nothing_returned,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 13 мест на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 11 мест на 2026-12-15")]
#![expect(clippy::too_many_lines, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "LINT-DEBT: 26 мест на 2026-12-15"
)]
#![cfg_attr(
    test,
    expect(let_underscore_drop, reason = "LINT-DEBT: 8 мест на 2026-12-15")
)]
#![expect(
    missing_debug_implementations,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(missing_docs, reason = "LINT-DEBT: 39 мест на 2026-12-15")]
#![expect(unused_qualifications, reason = "LINT-DEBT: 3 места на 2026-12-15")]

// Правила о форме дерева проверяются при сборке крейта (решение 60, работа w-file-size-rule).
dacc_rules_macro::check_crate!();

pub mod anchors;
mod bypass;
mod component;
mod debt;
mod derived;
mod error;
mod graph;
mod inline_links;
pub mod journal;
mod layers;
mod output;
pub mod plan;
mod refs;
mod rerun;
pub mod rules;
mod slug_scan;
mod workspace;
pub use anchors::{emit_anchor_refs, emit_anchors, scan_anchors, AnchorMode, ScannedAnchor};
pub use derived::emit_derived;
pub use error::{Position, ScanError};
pub use inline_links::{check_inline_links, extract_inline_links};
#[doc(hidden)]
pub use layers::LAYER_CRATES;
pub use refs::{emit_refs, emit_spec_refs};
pub use slug_scan::{
    parse_decision, parse_slug_entry, scan_decisions, scan_specs, ScannedSlug, Status,
};
// Сканирование каталога по имени макроса нужно разбору плана.
pub(crate) use slug_scan::{scan_slug_dir, Presence};

use layers::Layers;
use output::Output;
use std::{collections::HashSet, path::Path};

/// Anti-vacuity: скан-паттерн, у которого ноль сырых совпадений, неотличим от
/// чистого дерева. Положительный контроль держит паттерн живым: конструктор,
/// который скан ищет как обход, обязан по-прежнему порождаться самим сканом.
/// Если порождённый код перестал нести это имя, поиск протух — ошибка сборки,
/// а не тихо чистое дерево.
fn check_bypass_patterns_live(generated: &str) -> Result<(), ScanError> {
    // Скан сам порождает `__from_scan` в каждом модуле ссылок; `__new_unchecked`
    // порождается макросами объявления dacc-core и жив, пока те компилируются.
    // Скан держит положительный контроль за тем именем, которое сам наблюдает.
    if !generated.contains("__from_scan") {
        return Err(ScanError::DeadPattern {
            ident: "__from_scan".to_owned(),
        });
    }
    Ok(())
}
/// Библиотечная точка входа раскладки реестра (решение 27): скан решений,
/// спецификаций, плана и журнала, порождение и запись всех файлов в `out_dir`.
/// build.rs потребителя сводится к одному вызову; каталоги реестра ожидаются в
/// корне `registry_dir` — он же корень крейта документов.
///
/// Сверх файлов модулей пишет `dacc-registry.rs`: `include!` каждого порождённого файла, так что
/// `lib.rs` реестра подключает всё одной строкой и не меняется, когда скан порождает новый файл.
/// Файлы разметки `anchors.rs` и `governed.rs` пишет `emit_markup`; если файла нет, скан пишет
/// умолчание — пустые модули с меткой, — и `dacc-registry.rs` собирается при одном `emit_registry`.
/// Файл без метки — разметка `emit_markup` или файл проекта — скан не трогает.
/// Порождённый код называет слои своими крейтами (`dacc_core`, `dacc_work`, `dacc_knowledge`):
/// реестру с единственной зависимостью от `dacc` нужен `dacc::emit_registry`.
pub fn emit_registry(
    registry_dir: &Path,
    src_dirs: &[&Path],
    out_dir: &Path,
) -> Result<(), ScanError> {
    emit_with(Layers::Direct, registry_dir, src_dirs, out_dir)
}

/// Точка входа раскладки для реестра на одном фасаде `dacc`: то же порождение, но порождённый
/// текст называет слои через `::dacc::__layers::…`. Зовёт её `dacc::emit_registry`; прямой
/// `emit_registry` остаётся прямым.
#[doc(hidden)]
pub fn emit_registry_facade(
    registry_dir: &Path,
    src_dirs: &[&Path],
    out_dir: &Path,
) -> Result<(), ScanError> {
    emit_with(Layers::Facade, registry_dir, src_dirs, out_dir)
}

fn emit_with(
    layers: Layers,
    registry_dir: &Path,
    src_dirs: &[&Path],
    out_dir: &Path,
) -> Result<(), ScanError> {
    let mut out = Output::new(out_dir, layers);
    bypass::check_registry_modules(registry_dir)?;
    // Разметка кода нужна раньше: по ней сверяются инлайн-ссылки прозы (решение 24).
    let anchors = anchors::scan_anchors(src_dirs)?;
    let anchor_ids: HashSet<&str> = anchors.iter().map(|a| a.id.as_str()).collect();
    inline_links::check_dir(&registry_dir.join("adr"), &anchor_ids, Presence::Required)?;
    inline_links::check_dir(&registry_dir.join("rfc"), &anchor_ids, Presence::Optional)?;

    let decisions = scan_decisions(&registry_dir.join("adr"))?;
    let adr_refs = emit_refs(&decisions);
    check_bypass_patterns_live(&adr_refs)?;
    out.write("adr.rs", &adr_refs)?;

    let specs = scan_specs(&registry_dir.join("rfc"))?;
    out.write("rfc.rs", &emit_spec_refs(&specs))?;

    // Выводимое порождается, а не пишется руками (работа w-derived-prose).
    out.write("derived.rs", &emit_derived(&decisions, &specs))?;

    let thrusts = plan::scan_plan(&registry_dir.join("thrust"), &plan::THRUSTS)?;
    let slices = plan::scan_plan(&registry_dir.join("slice"), &plan::SLICES)?;
    let work = plan::scan_plan(&registry_dir.join("work"), &plan::WORK)?;
    let obligations = plan::scan_plan(&registry_dir.join("obligation"), &plan::OBLIGATIONS)?;
    let limitations = plan::scan_plan(&registry_dir.join("limitation"), &plan::LIMITATIONS)?;
    let upgrades = plan::scan_plan(&registry_dir.join("upgrade"), &plan::UPGRADES)?;
    let invariants = plan::scan_plan(&registry_dir.join("invariant"), &plan::INVARIANTS)?;
    let reviews = plan::scan_plan(&registry_dir.join("review"), &plan::REVIEWS)?;
    let guarantees = plan::scan_plan(&registry_dir.join("guarantee"), &plan::GUARANTEES)?;
    let levels = plan::scan_plan(&registry_dir.join("level"), &plan::LEVELS)?;
    let admissions = plan::scan_plan(&registry_dir.join("admission"), &plan::ADMISSIONS)?;
    let components = component::scan(registry_dir)?;
    let intakes = plan::scan_intakes(registry_dir)?;
    let mut code = plan::emit_plan(&thrusts, &plan::THRUSTS);
    code.push_str(&plan::emit_plan(&slices, &plan::SLICES));
    code.push_str(&plan::emit_plan(&work, &plan::WORK));
    code.push_str(&plan::emit_plan(&obligations, &plan::OBLIGATIONS));
    code.push_str(&plan::emit_plan(&limitations, &plan::LIMITATIONS));
    code.push_str(&plan::emit_plan(&upgrades, &plan::UPGRADES));
    code.push_str(&plan::emit_plan(&invariants, &plan::INVARIANTS));
    code.push_str(&plan::emit_plan(&reviews, &plan::REVIEWS));
    code.push_str(&plan::emit_review_links(&reviews));
    code.push_str(&plan::emit_plan(&guarantees, &plan::GUARANTEES));
    code.push_str(&plan::emit_plan(&levels, &plan::LEVELS));
    code.push_str(&plan::emit_plan(&admissions, &plan::ADMISSIONS));
    code.push_str(&plan::emit_plan(&components, &plan::COMPONENTS));
    code.push_str(&plan::emit_plan(&intakes, &plan::INTAKES));
    code.push_str(&plan::emit_work_checks(&work));
    code.push_str(&plan::emit_unsettled_toil_checks(&work));
    code.push_str(&plan::emit_obligation_checks(&obligations));
    code.push_str(&plan::emit_limitation_checks(&limitations));
    code.push_str(&plan::emit_accepted_limitation_checks(&limitations));
    code.push_str(&plan::emit_limitation_lifecycle_checks(&limitations));
    code.push_str(&plan::emit_intake_checks(&intakes));
    code.push_str(&plan::emit_norm_checks(
        !work.is_empty() || !obligations.is_empty(),
    ));
    code.push_str(&rules::emit(registry_dir)?);
    out.write("plan.rs", &code)?;

    let journal = journal::scan_journal(
        &registry_dir.join("journal.toml"),
        &registry_dir.join("journal"),
        &work,
    )?;
    out.write("journal.rs", &journal)?;

    out.write("commit.rs", &rerun::commit_constant(registry_dir))?;
    out.write("workspace.rs", &workspace::emit(registry_dir)?)?;
    // Долг продукта (решение 62); объявлено должно быть всё, от чего зависит порождение (см. `rerun`).
    debt::emit(registry_dir, &mut out)?;
    // Разметка кода — работа `emit_markup`; здесь только умолчание, чтобы `dacc-registry.rs` собирался и без него.
    anchors::write_markup_defaults(registry_dir, &mut out)?;
    out.write_registry_file()?;
    for path in rerun::registry_rerun_paths(registry_dir, src_dirs) {
        rerun::declare_rerun(&path);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
