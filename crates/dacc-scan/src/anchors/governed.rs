//! Маркер `#[governed_by("adr-…")]`: код называет решение, которое им
//! управляет (решение 56, работа w-governed-by).
//!
//! Маркер собирается тем же проходом по исходникам, что и `#[doc_anchor]`
//! (см. [`super::scan_markup`]): второго обхода дерева нет. Сверка с реестром
//! решений — здесь: несуществующее или замещённое решение — ошибка сборки
//! реестрового крейта, поэтому ссылка из кода на решение не протухает молча.
//!
//! Форму слага проверяет сам атрибут (`dacc-derive`) при сборке продукта; скан
//! форму не повторяет: слаг не формы решения не найдётся в реестре и будет
//! отвергнут как несуществующее решение.

use crate::layers::Layers;
use crate::output::Output;
use crate::{ScanError, ScannedSlug, Status};
use dacc_core::anchor_rules::slug_ident;
use proc_macro2::TokenTree;
use std::{fs, path::Path};
use syn::spanned::Spanned;

/// Место, где код называет управляющее им решение.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedGoverned {
    /// Слаг решения в исходном виде: `adr-2026-060`.
    pub adr: String,
    pub file: String,
    /// Строка атрибута.
    pub line: u32,
}

/// Собирает маркеры `governed_by` дерева исходников; решения с реестром не
/// сверяются — это делает [`emit_markup`].
///
/// # Errors
///
/// Каталог или файл не читается либо исходник не разбирается.
pub fn scan_governed(roots: &[&Path]) -> Result<Vec<ScannedGoverned>, ScanError> {
    super::scan_markup(roots).map(|markup| markup.governed)
}

/// Маркеры `governed_by` одного элемента: у элемента их может быть несколько.
/// Ошибка возвращается со строкой атрибута.
pub(super) fn governed_attrs(
    attrs: &[syn::Attribute],
) -> Result<Vec<(String, usize)>, (usize, String)> {
    let mut found = Vec::new();
    for attr in attrs.iter().filter(|a| {
        a.path()
            .segments
            .last()
            .is_some_and(|s| s.ident == "governed_by")
    }) {
        let line = attr.span().start().line;
        let slug = attr.parse_args::<syn::LitStr>().map_err(|_| {
            (
                line,
                "governed_by expects the decision slug as one double-quoted string".to_owned(),
            )
        })?;
        found.push((slug.value(), line));
    }
    Ok(found)
}

/// Файлы разметки, которые пишет `emit_markup`: якоря и таблица маркеров. `emit_registry` пишет
/// им умолчание, поэтому имена заданы один раз.
pub(crate) const ANCHORS_FILE: &str = "anchors.rs";
pub(crate) const GOVERNED_FILE: &str = "governed.rs";

/// Точка входа разметки кода с сверкой маркеров (решение 56): один проход по
/// исходникам даёт и константы якорей (`anchors.rs`), и таблицу маркеров
/// (`governed.rs`). Маркер, называющий несуществующее, замещённое или не
/// действующее решение, — ошибка. Перезапуск build.rs объявляется по каждому
/// сканируемому каталогу и по каталогу решений.
///
/// Файлы перекрывают умолчание, которое пишет `emit_registry`, в любом порядке вызовов.
/// Порождённый код называет слои своими крейтами; реестру с единственной зависимостью от
/// `dacc` нужен `dacc::emit_markup`.
///
/// # Errors
///
/// Скан не удался или файл не записан; маркер называет несуществующее, замещённое или не действующее решение.
pub fn emit_markup(
    registry_dir: &Path,
    src_dirs: &[&Path],
    out_dir: &Path,
) -> Result<(), ScanError> {
    emit_markup_with(Layers::Direct, registry_dir, src_dirs, out_dir)
}

/// `emit_markup` для реестра на одном фасаде: порождённый текст называет слои через
/// `::dacc::__layers::…`. Зовёт её `dacc::emit_markup`.
#[doc(hidden)]
pub fn emit_markup_facade(
    registry_dir: &Path,
    src_dirs: &[&Path],
    out_dir: &Path,
) -> Result<(), ScanError> {
    emit_markup_with(Layers::Facade, registry_dir, src_dirs, out_dir)
}

fn emit_markup_with(
    layers: Layers,
    registry_dir: &Path,
    src_dirs: &[&Path],
    out_dir: &Path,
) -> Result<(), ScanError> {
    let markup = super::scan_markup(src_dirs)?;
    let decisions = crate::scan_decisions(&registry_dir.join("adr"))?;
    check_against(&markup.governed, &decisions)?;
    let mut out = Output::new(out_dir, layers);
    out.write(ANCHORS_FILE, &super::emit_anchor_refs(&markup.anchors))?;
    out.write(GOVERNED_FILE, &emit_table(&markup.governed, registry_dir))?;
    for dir in src_dirs {
        crate::rerun::declare_rerun(dir);
    }
    crate::rerun::declare_rerun(&registry_dir.join("adr"));
    Ok(())
}

/// Умолчание файлов разметки для `emit_registry`: пустые модули с меткой. Файл без метки
/// (`emit_markup`, `emit_anchors`, файл проекта) умолчание не трогает, а `emit_markup` после
/// `emit_registry` умолчание перезаписывает.
pub(crate) fn write_markup_defaults(
    registry_dir: &Path,
    out: &mut Output<'_>,
) -> Result<(), ScanError> {
    out.write_markup_default(ANCHORS_FILE, &super::emit_anchor_refs(&[]))?;
    out.write_markup_default(GOVERNED_FILE, &emit_table(&[], registry_dir))
}

/// Сверка маркеров с реестром решений: действующее решение — единственное,
/// которым код может управляться.
fn check_against(governed: &[ScannedGoverned], decisions: &[ScannedSlug]) -> Result<(), ScanError> {
    for mark in governed {
        let refusal = |detail: String| ScanError::Governed {
            file: mark.file.clone(),
            line: super::widen_line(mark.line),
            detail,
        };
        let Some(decision) = decisions.iter().find(|d| d.slug == mark.adr) else {
            return Err(refusal(format!(
                "decision {:?} does not exist in the registry",
                mark.adr
            )));
        };
        match decision.status {
            Status::Active => {}
            Status::SupersededBy => {
                let by = match superseded_by(&decision.file) {
                    Some(successor) => format!(" by {successor}"),
                    None => String::new(),
                };
                return Err(refusal(format!(
                    "decision {} is superseded{by}; name the current decision",
                    mark.adr
                )));
            }
            Status::Draft | Status::Deprecated => {
                return Err(refusal(format!(
                    "decision {} is {}, not active",
                    mark.adr,
                    if decision.status == Status::Draft {
                        "a draft"
                    } else {
                        "deprecated"
                    }
                )));
            }
        }
    }
    Ok(())
}

/// Слаг замены из записи `status: DocStatus::SupersededBy(crate::adr::…)`.
fn superseded_by(file: &str) -> Option<String> {
    let parsed = syn::parse_file(&fs::read_to_string(file).ok()?).ok()?;
    let mac = parsed.items.iter().find_map(|item| match item {
        syn::Item::Macro(m) => Some(&m.mac),
        _ => None,
    })?;
    let mut tokens = mac.tokens.clone().into_iter();
    while let Some(token) = tokens.next() {
        if matches!(&token, TokenTree::Ident(i) if i == "SupersededBy") {
            let Some(TokenTree::Group(group)) = tokens.next() else {
                return None;
            };
            return group
                .stream()
                .into_iter()
                .filter_map(|t| match t {
                    TokenTree::Ident(i) => Some(i.to_string()),
                    _ => None,
                })
                .last()
                .map(|ident| ident.replace('_', "-"));
        }
    }
    None
}

/// Таблица маркеров: `file:line` и типизированная ссылка на решение. Путь
/// считается от корня проекта (родителя каталога реестра), чтобы таблица не
/// несла путь машины сборки.
fn emit_table(governed: &[ScannedGoverned], registry_dir: &Path) -> String {
    use std::fmt::Write as _;
    let root = registry_dir.parent().unwrap_or(registry_dir);
    let mut out = String::from("// GENERATED by dacc-scan. Do not edit.\n\n");
    out.push_str("/// Code places that name the decision governing them.\n#[allow(unused_imports)]\npub mod governed {\n    use dacc_core::AdrRef;\n\n");
    out.push_str("    /// The place as `file:line` and the decision named there.\n");
    out.push_str("    pub const GOVERNED: &[(&str, AdrRef)] = &[\n");
    for mark in governed {
        let file = Path::new(&mark.file)
            .strip_prefix(root)
            .map_or_else(|_| mark.file.clone(), |p| p.display().to_string());
        let _ = writeln!(
            out,
            "        ({:?}, crate::adr::{}),",
            format!("{file}:{}", mark.line),
            slug_ident(&mark.adr)
        );
    }
    out.push_str("    ];\n}\n");
    out
}
