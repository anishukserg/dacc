//! Скан разметки кода: `#[doc_anchor(id = "…")]`.
//!
//! Разметка живёт в рабочем коде, а не в реестре, поэтому её собирает
//! отдельный проход по исходникам продукта. Он же вычисляет диапазон строк:
//! сам атрибут этого сделать не может — на входе proc-макроса только
//! разобранный поток токенов без исходного форматирования.
//!
//! Стабильные `Span::{start,end}` появились в 1.88 (при прежней MSRV 1.83 их
//! не было вовсе), но они нужны только внутри proc-макроса, а здесь работает
//! `proc-macro2` с включённой возможностью `span-locations`.
//!
//! Правила записи разметки общие с атрибутом (`dacc_core::anchor_rules`):
//! ошибка в разметке отвергается и при сборке продукта, и при скане, а не
//! превращается молча в отсутствующую или иначе отображаемую разметку.

use dacc_core::anchor_rules::{check_anchor_mode, check_slug_id, slug_ident, ANCHOR_MODES};
use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use std::{fs, path::Path};
use syn::{spanned::Spanned, visit::Visit};

mod governed;
pub(crate) use governed::write_markup_defaults;
pub use governed::{emit_markup, emit_markup_facade, scan_governed, ScannedGoverned};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedAnchor {
    /// Идентификатор в исходном виде: `direct-executor-plan-ir`.
    pub id: String,
    /// Он же как имя константы: `direct_executor_plan_ir`.
    pub ident: String,
    pub file: String,
    pub line_start: u32,
    pub line_end: u32,
    pub mode: AnchorMode,
    /// Дословный текст фрагмента, вырезанный по номерам строк.
    pub source_text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorMode {
    /// Только ссылка на файл и строки при рендере.
    Ref,
    /// Полный текст вставляется в рендер.
    Embed,
    /// Вставляется сигнатура без тела.
    Snippet,
}

impl AnchorMode {
    /// Вариант по индексу в [`ANCHOR_MODES`]: единственное место, где порядок
    /// вариантов связывается с порядком строк режима.
    const fn from_index(i: usize) -> Self {
        match i {
            0 => Self::Ref,
            1 => Self::Embed,
            // Всё, кроме ref/embed/snippet, уже отвергнуто `check_anchor_mode`.
            _ => Self::Snippet,
        }
    }

    fn parse(s: &str) -> Result<Self, String> {
        check_anchor_mode(s)?;
        let i = ANCHOR_MODES
            .iter()
            .position(|m| *m == s)
            .expect("check_anchor_mode accepted the mode, so it is in ANCHOR_MODES");
        Ok(Self::from_index(i))
    }

    /// Строка режима — из [`ANCHOR_MODES`], а не заново записанный литерал:
    /// форма правила живёт в одном месте, и копия не расходится.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        let [reference, embed, snippet] = ANCHOR_MODES;
        match self {
            Self::Ref => reference,
            Self::Embed => embed,
            Self::Snippet => snippet,
        }
    }
}

/// Вся разметка кода, собранная одним проходом: якоря и маркеры `governed_by`.
#[derive(Debug, Default)]
pub(crate) struct Markup {
    pub(crate) anchors: Vec<ScannedAnchor>,
    pub(crate) governed: Vec<ScannedGoverned>,
}

/// Обходит дерево исходников и собирает все якоря.
///
/// # Errors
///
/// Каталог или файл не читается, исходник не разбирается либо якорь записан неверно.
pub fn scan_anchors(roots: &[&Path]) -> Result<Vec<ScannedAnchor>, super::ScanError> {
    scan_markup(roots).map(|markup| markup.anchors)
}

/// Один проход по исходникам: якоря и маркеры `governed_by` вместе.
pub(crate) fn scan_markup(roots: &[&Path]) -> Result<Markup, super::ScanError> {
    let mut markup = Markup::default();
    for root in roots {
        walk(root, &mut markup)?;
    }
    markup
        .governed
        .sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    let found = &mut markup.anchors;
    found.sort_by(|a, b| a.id.cmp(&b.id));
    // Один идентификатор в двух местах дал бы две одноимённые константы
    // и ошибку в порождённом файле; здесь ошибка называет оба места.
    let twins = found.windows(2).find_map(|w| match w {
        [first, second] if first.id == second.id => Some((first, second)),
        _ => None,
    });
    if let Some((first, second)) = twins {
        return Err(super::ScanError::Anchor {
            file: second.file.clone(),
            line: widen_line(second.line_start),
            detail: format!(
                "identifier {:?} is already taken in {}:{}",
                second.id, first.file, first.line_start
            ),
        });
    }
    Ok(markup)
}

/// Номер строки для поля `u32`: номер строки разобранного исходника не доходит
/// до `u32::MAX`, насыщение здесь — страховка типа, а не рабочая ветка.
pub(crate) fn narrow_line(line: usize) -> u32 {
    u32::try_from(line).unwrap_or(u32::MAX)
}

/// Номер строки из поля `u32` в `usize`: на целях с указателем не уже 32 бит
/// преобразование не теряет значения.
pub(crate) fn widen_line(line: u32) -> usize {
    usize::try_from(line).unwrap_or(usize::MAX)
}

fn walk(dir: &Path, out: &mut Markup) -> Result<(), super::ScanError> {
    // Нечитаемый каталог — ошибка, а не пустой результат: скан, не увидевший
    // предмета, не должен выглядеть успешным.
    let entries =
        fs::read_dir(dir).map_err(|e| super::ScanError::Io(format!("{}: {e}", dir.display())))?;
    for entry in entries {
        let path = entry
            .map_err(|e| super::ScanError::Io(e.to_string()))?
            .path();
        if path.is_dir() {
            let skip = path
                .file_name()
                .is_some_and(|n| n == "target" || n == ".git");
            if !skip {
                walk(&path, out)?;
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = fs::read_to_string(&path)
                .map_err(|e| super::ScanError::Io(format!("{}: {e}", path.display())))?;
            // Полный разбор — только файлов, где разметка вообще упомянута:
            // на большом продукте это основная доля времени скана.
            if text.contains("doc_anchor") || text.contains("governed_by") {
                let found = markup_in_file(&text, &path.display().to_string())?;
                out.anchors.extend(found.anchors);
                out.governed.extend(found.governed);
            }
        }
    }
    Ok(())
}

/// Извлекает разметку из текста одного файла.
///
/// Обход через `syn::visit` видит все места, где компилятор допускает
/// атрибут: элементы любого уровня вложенности, в том числе внутри функций,
/// элементы `impl`, трейтов и `extern`-блоков.
///
/// # Errors
///
/// Текст не разбирается как Rust либо якорь записан неверно.
#[dacc_derive::doc_anchor(id = "markup-any-item")]
pub fn anchors_in_file(text: &str, file: &str) -> Result<Vec<ScannedAnchor>, super::ScanError> {
    markup_in_file(text, file).map(|markup| markup.anchors)
}

/// Вся разметка одного файла: якоря и маркеры `governed_by`.
fn markup_in_file(text: &str, file: &str) -> Result<Markup, super::ScanError> {
    let parsed = syn::parse_file(text).map_err(|e| super::ScanError::syntax(file, text, &e))?;

    let lines: Vec<&str> = text.lines().collect();
    let mut collector = Collector {
        file,
        lines: &lines,
        found: Markup::default(),
        error: None,
    };
    collector.visit_file(&parsed);
    match collector.error {
        Some(e) => Err(e),
        None => Ok(collector.found),
    }
}

struct Collector<'a> {
    file: &'a str,
    lines: &'a [&'a str],
    found: Markup,
    error: Option<super::ScanError>,
}

impl Collector<'_> {
    fn consider<T: ToTokens>(&mut self, attrs: &[syn::Attribute], node: &T) {
        if self.error.is_some() {
            return;
        }
        match governed::governed_attrs(attrs) {
            Ok(marks) => self
                .found
                .governed
                .extend(marks.into_iter().map(|(adr, line)| ScannedGoverned {
                    adr,
                    file: self.file.to_owned(),
                    line: narrow_line(line),
                })),
            Err((line, detail)) => {
                self.error = Some(super::ScanError::Governed {
                    file: self.file.to_owned(),
                    line,
                    detail,
                });
                return;
            }
        }
        let (id, mode) = match anchor_attr(attrs) {
            Ok(Some(found)) => found,
            Ok(None) => return,
            Err((line, detail)) => {
                self.error = Some(super::ScanError::Anchor {
                    file: self.file.to_owned(),
                    line,
                    detail,
                });
                return;
            }
        };
        let end = node.span().end().line.min(self.lines.len());
        let start = body_start_line(node.to_token_stream()).unwrap_or(end);
        self.found.anchors.push(ScannedAnchor {
            ident: slug_ident(&id),
            id,
            file: self.file.to_owned(),
            line_start: narrow_line(start),
            line_end: narrow_line(end),
            mode,
            source_text: self
                .lines
                .get(start.saturating_sub(1)..end)
                .unwrap_or_default()
                .join("\n"),
        });
    }
}

impl<'ast> Visit<'ast> for Collector<'_> {
    fn visit_item(&mut self, i: &'ast syn::Item) {
        self.consider(item_attrs(i), i);
        syn::visit::visit_item(self, i);
    }

    fn visit_impl_item(&mut self, i: &'ast syn::ImplItem) {
        self.consider(impl_item_attrs(i), i);
        syn::visit::visit_impl_item(self, i);
    }

    fn visit_trait_item(&mut self, i: &'ast syn::TraitItem) {
        self.consider(trait_item_attrs(i), i);
        syn::visit::visit_trait_item(self, i);
    }

    fn visit_foreign_item(&mut self, i: &'ast syn::ForeignItem) {
        self.consider(foreign_item_attrs(i), i);
        syn::visit::visit_foreign_item(self, i);
    }
}

/// Строка первого токена после внешних атрибутов. Doc-комментарии `syn`
/// хранит как `#[doc = …]`, поэтому они пропускаются тем же правилом.
fn body_start_line(tokens: TokenStream) -> Option<usize> {
    let mut tokens = tokens.into_iter();
    loop {
        match tokens.next()? {
            TokenTree::Punct(p) if p.as_char() == '#' => {
                tokens.next()?;
            }
            other => return Some(other.span().start().line),
        }
    }
}

fn item_attrs(node: &syn::Item) -> &[syn::Attribute] {
    use syn::Item;
    match node {
        Item::Const(i) => &i.attrs,
        Item::Enum(i) => &i.attrs,
        Item::ExternCrate(i) => &i.attrs,
        Item::Fn(i) => &i.attrs,
        Item::ForeignMod(i) => &i.attrs,
        Item::Impl(i) => &i.attrs,
        Item::Macro(i) => &i.attrs,
        Item::Mod(i) => &i.attrs,
        Item::Static(i) => &i.attrs,
        Item::Struct(i) => &i.attrs,
        Item::Trait(i) => &i.attrs,
        Item::TraitAlias(i) => &i.attrs,
        Item::Type(i) => &i.attrs,
        Item::Union(i) => &i.attrs,
        Item::Use(i) => &i.attrs,
        _ => &[],
    }
}

fn impl_item_attrs(node: &syn::ImplItem) -> &[syn::Attribute] {
    use syn::ImplItem;
    match node {
        ImplItem::Const(i) => &i.attrs,
        ImplItem::Fn(i) => &i.attrs,
        ImplItem::Type(i) => &i.attrs,
        ImplItem::Macro(i) => &i.attrs,
        _ => &[],
    }
}

fn trait_item_attrs(node: &syn::TraitItem) -> &[syn::Attribute] {
    use syn::TraitItem;
    match node {
        TraitItem::Const(i) => &i.attrs,
        TraitItem::Fn(i) => &i.attrs,
        TraitItem::Type(i) => &i.attrs,
        TraitItem::Macro(i) => &i.attrs,
        _ => &[],
    }
}

fn foreign_item_attrs(node: &syn::ForeignItem) -> &[syn::Attribute] {
    use syn::ForeignItem;
    match node {
        ForeignItem::Fn(i) => &i.attrs,
        ForeignItem::Static(i) => &i.attrs,
        ForeignItem::Type(i) => &i.attrs,
        ForeignItem::Macro(i) => &i.attrs,
        _ => &[],
    }
}

/// Разбирает `#[doc_anchor(id = "…", mode = "…")]`, в том числе записанный
/// с путём: `#[dacc::doc_anchor(...)]`. Ошибка возвращается со строкой
/// атрибута.
#[dacc_derive::doc_anchor(id = "markup-errors-rejected")]
fn anchor_attr(attrs: &[syn::Attribute]) -> Result<Option<(String, AnchorMode)>, (usize, String)> {
    let mut marks = attrs.iter().filter(|a| {
        a.path()
            .segments
            .last()
            .is_some_and(|s| s.ident == "doc_anchor")
    });
    let Some(attr) = marks.next() else {
        return Ok(None);
    };
    let line = attr.span().start().line;
    if marks.next().is_some() {
        return Err((line, "the item carries more than one anchor".to_owned()));
    }

    let mut id: Option<String> = None;
    let mut mode: Option<String> = None;
    attr.parse_nested_meta(|meta| {
        let key = meta
            .path
            .get_ident()
            .map(ToString::to_string)
            .unwrap_or_default();
        let slot = match key.as_str() {
            "id" => &mut id,
            "mode" => &mut mode,
            _ => return Err(meta.error(format!("unknown key {key:?}; allowed are id and mode"))),
        };
        let value: syn::LitStr = meta.value()?.parse()?;
        if slot.replace(value.value()).is_some() {
            return Err(meta.error(format!("key {key:?} is given twice")));
        }
        Ok(())
    })
    .map_err(|e| (line, e.to_string()))?;

    let id = id.ok_or_else(|| (line, "the anchor has no id".to_owned()))?;
    check_slug_id(&id).map_err(|e| (line, e))?;
    let mode = match mode {
        Some(m) => AnchorMode::parse(&m).map_err(|e| (line, e))?,
        None => AnchorMode::Ref,
    };
    Ok(Some((id, mode)))
}

#[cfg(test)]
#[path = "anchor_tests.rs"]
mod anchor_tests;

/// Порождает модуль констант разметки: ссылка из решения — путь сюда.
#[must_use]
pub fn emit_anchor_refs(anchors: &[ScannedAnchor]) -> String {
    use std::fmt::Write as _;
    let mut out = String::from("// GENERATED by dacc-scan. Do not edit.\n\n");
    out.push_str("/// References to code anchors: a path to a constant instead of a string.\n#[allow(non_upper_case_globals, unused_imports)]\npub mod anchor {\n    use dacc_core::AnchorId;\n");
    for a in anchors {
        let _ = writeln!(
            out,
            "    /// `{}` — {}:{}-{}",
            a.id, a.file, a.line_start, a.line_end
        );
        let _ = writeln!(
            out,
            "    pub const {}: AnchorId = AnchorId::__from_scan({:?});",
            a.ident, a.id
        );
    }
    out.push_str("}\n");
    out
}

/// Точка входа разметки кода (решение 27): скан исходников с `#[doc_anchor]` и
/// запись констант-ссылок в `anchors.rs`. Сама же объявляет Cargo перезапуск
/// build.rs по изменению каждого сканируемого каталога: без этого удалённая
/// разметка оставила бы в сборке устаревшую константу до чистой сборки.
///
/// # Errors
///
/// Скан исходников не удался либо файл с константами не записан.
#[dacc_derive::doc_anchor(id = "anchor-rerun-declared")]
pub fn emit_anchors(src_dirs: &[&Path], out_dir: &Path) -> Result<(), super::ScanError> {
    let anchors = scan_anchors(src_dirs)?;
    fs::write(
        out_dir.join(governed::ANCHORS_FILE),
        emit_anchor_refs(&anchors),
    )
    .map_err(|error| super::ScanError::Io(format!("anchors.rs: {error}")))?;
    for dir in src_dirs {
        crate::rerun::declare_rerun(dir);
    }
    Ok(())
}
