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
pub use refs::{emit_refs, emit_spec_refs};
pub use slug_scan::{
    parse_decision, parse_slug_entry, scan_decisions, scan_specs, ScannedSlug, Status,
};
// Сканирование каталога по имени макроса нужно разбору плана.
pub(crate) use slug_scan::scan_slug_dir;

use std::{collections::HashSet, fs, path::Path};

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
pub fn emit_registry(
    registry_dir: &Path,
    src_dirs: &[&Path],
    out_dir: &Path,
) -> Result<(), ScanError> {
    bypass::check_registry_modules(registry_dir)?;
    // Разметка кода нужна раньше: по ней сверяются инлайн-ссылки прозы (решение 24).
    let anchors = anchors::scan_anchors(src_dirs)?;
    let anchor_ids: HashSet<&str> = anchors.iter().map(|a| a.id.as_str()).collect();
    inline_links::check_dir(&registry_dir.join("adr"), &anchor_ids)?;
    inline_links::check_dir(&registry_dir.join("rfc"), &anchor_ids)?;

    let decisions = scan_decisions(&registry_dir.join("adr"))?;
    let adr_refs = emit_refs(&decisions);
    check_bypass_patterns_live(&adr_refs)?;
    write_file(out_dir, "adr.rs", &adr_refs)?;

    let specs = scan_specs(&registry_dir.join("rfc"))?;
    write_file(out_dir, "rfc.rs", &emit_spec_refs(&specs))?;

    // Выводимое порождается, а не пишется руками (работа w-derived-prose).
    write_file(out_dir, "derived.rs", &emit_derived(&decisions, &specs))?;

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
    code.push_str(&plan::emit_toil_checks(&work));
    code.push_str(&plan::emit_obligation_checks(&obligations));
    code.push_str(&plan::emit_limitation_checks(&limitations));
    code.push_str(&plan::emit_intake_checks(&intakes));
    code.push_str(&plan::emit_norm_checks(
        !work.is_empty() || !obligations.is_empty(),
    ));
    code.push_str(&rules::emit(registry_dir)?);
    write_file(out_dir, "plan.rs", &code)?;

    let journal = journal::scan_journal(
        &registry_dir.join("journal.toml"),
        &registry_dir.join("journal"),
        &work,
    )?;
    write_file(out_dir, "journal.rs", &journal)?;

    write_file(out_dir, "commit.rs", &rerun::commit_constant(registry_dir))?;
    write_file(out_dir, "workspace.rs", &workspace::emit(registry_dir)?)?;
    // Долг продукта (решение 62); объявлено должно быть всё, от чего зависит порождение (см. `rerun`).
    debt::emit(registry_dir, out_dir)?;
    for path in rerun::registry_rerun_paths(registry_dir, src_dirs) {
        rerun::declare_rerun(&path);
    }
    Ok(())
}

#[cfg(test)]
mod tests;

fn write_file(out_dir: &Path, name: &str, text: &str) -> Result<(), ScanError> {
    fs::write(out_dir.join(name), text).map_err(|error| ScanError::Io(format!("{name}: {error}")))
}
